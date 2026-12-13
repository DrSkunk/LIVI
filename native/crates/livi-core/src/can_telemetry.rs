// SPDX-FileCopyrightText: 2025-2026 Lasse Heitgres
// SPDX-License-Identifier: GPL-3.0-or-later
// Additional terms: see NOTICE

use std::sync::Arc;

use livi_core_proto::config::{CanTelemetryBackend, Config, Obd2Bitrate};
use livi_core_proto::vss::paths as p;
use serde_json::{Value, json};
use tokio::sync::{mpsc, watch};

use crate::server::Core;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Mode {
    Disabled,
    NotConfigured,
    HaltechV2,
    Obd2(Obd2Bitrate),
}

fn mode(config: &Config) -> Mode {
    if !config.haltech_can_enabled {
        Mode::Disabled
    } else {
        match config.can_telemetry_backend {
            CanTelemetryBackend::HaltechV2 => Mode::HaltechV2,
            CanTelemetryBackend::HaltechObd2 if config.obd2_bus_validated => {
                Mode::Obd2(config.obd2_bitrate)
            }
            CanTelemetryBackend::HaltechObd2 => Mode::NotConfigured,
        }
    }
}

fn signals(raw: &Value) -> Value {
    use p::Powertrain::{CombustionEngine as Engine, FuelSystem};
    let mut values = serde_json::Map::new();
    for (key, path) in [
        ("rpm", Engine::Speed),
        ("speedKph", p::Speed),
        ("coolantC", Engine::EngineCoolant::Temperature),
        ("oilPressureKpa", Engine::EngineOil::Pressure),
        ("lambda", Engine::Lambda),
        ("knock1Db", Engine::KnockLevel1),
        ("knock2Db", Engine::KnockLevel2),
        ("iatC", Engine::IntakeAirTemperature),
        ("mapKpa", Engine::MAP),
        ("throttlePct", Engine::ThrottlePosition),
        ("fuelPct", FuelSystem::RelativeLevel),
        ("oilC", Engine::EngineOil::Temperature),
    ] {
        if let Some(value) = raw.get(key) {
            let value = match (key, value.as_f64()) {
                ("mapKpa" | "fuelPct", Some(n)) if n.is_finite() && n >= 0.0 => {
                    json!(n.round() as u64)
                }
                _ => value.clone(),
            };
            values.insert(path.into(), value);
        }
    }
    if raw.get("obd2").is_none()
        && let Some(voltage) = raw.get("batteryV")
    {
        values.insert(p::LowVoltageBattery::CurrentVoltage.into(), voltage.clone());
    }
    Value::Object(values)
}

pub async fn run(core: Arc<Core>, publish: mpsc::UnboundedSender<Value>) {
    if !cfg!(target_os = "linux") {
        return;
    }
    let (telemetry, mut patches) = mpsc::unbounded_channel::<Value>();
    let hub = core.hub.clone();
    tokio::spawn(async move {
        while let Some(patch) = patches.recv().await {
            if let Some(status) = patch.get("obd2") {
                hub.update(|s| {
                    s.system.obd2 = json!({ "status": status, "values": &patch });
                });
            }
            let patch = signals(&patch);
            if patch.as_object().is_some_and(|m| !m.is_empty()) && publish.send(patch).is_err() {
                return;
            }
        }
    });
    let mut state = core.hub.watch();
    let mut current = mode(&state.borrow_and_update().config);
    loop {
        let (stop, enabled) = watch::channel(true);
        let task = match current {
            Mode::HaltechV2 => Some(tokio::spawn(crate::haltech_can::receive(
                enabled,
                telemetry.clone(),
            ))),
            Mode::Obd2(bitrate) => Some(tokio::spawn(crate::obd2::receive(
                enabled,
                telemetry.clone(),
                bitrate,
            ))),
            Mode::Disabled | Mode::NotConfigured => {
                let status = if current == Mode::Disabled {
                    "disabled"
                } else {
                    "notConfigured"
                };
                let _ = telemetry.send(json!({"obd2":{"status":status}}));
                None
            }
        };
        let next = loop {
            if state.changed().await.is_err() {
                break None;
            }
            let next = mode(&state.borrow_and_update().config);
            if next != current {
                break Some(next);
            }
        };
        // Reap the previous backend before the next one can reconfigure/transmit on can0.
        let _ = stop.send(false);
        drop(stop);
        if let Some(task) = task
            && let Err(error) = task.await
        {
            eprintln!("[can-telemetry] backend failed: {error}");
            let _ = telemetry.send(json!({"obd2":{"status":"canError","error":error.to_string()}}));
        }
        match next {
            Some(next) => current = next,
            None => break,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use livi_core_proto::config::defaults;

    #[test]
    fn translates_readings_into_validated_vss_values_and_preserves_clears() {
        use livi_core_proto::vss;
        let input = json!({"speedKph": 34.5, "rpm": null, "fuelPct": 52.3, "obd2": {}});
        let patch = signals(&input);
        let values = patch.as_object().unwrap();
        assert_eq!(values.len(), 3);
        assert_eq!(values[p::Speed], 34.5);
        assert_eq!(values[p::Powertrain::CombustionEngine::Speed], Value::Null);
        assert_eq!(values[p::Powertrain::FuelSystem::RelativeLevel], 52);
        assert!(values.iter().all(|(path, v)| vss::check(path, v).is_ok()));
        let input = json!({
            "batteryV": 14.2, "coolantC": 90.05, "oilPressureKpa": 400.0,
            "lambda": 1.0, "knock1Db": 12.34, "knock2Db": null,
        });
        let patch = signals(&input);
        assert_eq!(
            patch,
            json!({
                p::LowVoltageBattery::CurrentVoltage: 14.2,
                p::Powertrain::CombustionEngine::EngineCoolant::Temperature: 90.05,
                p::Powertrain::CombustionEngine::EngineOil::Pressure: 400.0,
                p::Powertrain::CombustionEngine::Lambda: 1.0,
                p::Powertrain::CombustionEngine::KnockLevel1: 12.34,
                p::Powertrain::CombustionEngine::KnockLevel2: null,
            })
        );
        assert!(
            patch
                .as_object()
                .unwrap()
                .iter()
                .all(|(path, v)| vss::check(path, v).is_ok())
        );
        assert_eq!(signals(&json!({"batteryV": 14.2, "obd2": {}})), json!({}));
    }

    #[test]
    fn old_settings_preserve_passive_mode_and_obd_requires_opt_in() {
        let mut config = defaults();
        assert_eq!(mode(&config), Mode::Disabled);
        config.haltech_can_enabled = true;
        assert_eq!(mode(&config), Mode::HaltechV2);
        config.can_telemetry_backend = CanTelemetryBackend::HaltechObd2;
        assert_eq!(mode(&config), Mode::NotConfigured);
        config.obd2_bus_validated = true;
        assert_eq!(mode(&config), Mode::Obd2(Obd2Bitrate::Kbit500));
        config.obd2_bitrate = Obd2Bitrate::Mbit1;
        assert_eq!(mode(&config), Mode::Obd2(Obd2Bitrate::Mbit1));
        config.haltech_can_enabled = false;
        assert_eq!(mode(&config), Mode::Disabled);
    }
}
