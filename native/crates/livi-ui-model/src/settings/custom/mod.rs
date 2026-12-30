// SPDX-FileCopyrightText: 2025-2026 Lasse Heitgres
// SPDX-License-Identifier: GPL-3.0-or-later
// Additional terms: see NOTICE

mod api;
mod bindings;
pub mod bluetooth;
mod car;
pub mod clock;
mod color_profile;
mod devices;
pub mod eq;
pub mod files;
mod gps;
pub mod icon;
mod mfi;
pub mod network;
mod os_update;
mod radio;
mod system;
pub mod touch;
pub mod wifi;

use livi_core_proto::message::Action;
use serde_json::Value;

use crate::i18n::Strings;
use crate::icons::settings_icon;
use crate::settings::node::CustomPage;
use crate::settings::view::{Dialog, Facts, Row, RowKind};

pub use bindings::{binding_row, key_label, set_binding};
pub use devices::devices;

pub(crate) const FAVORITE_TINT: [u8; 3] = [0xff, 0xa7, 0x26];
pub(crate) const DASH: &str = "—";

#[derive(Debug, Clone, PartialEq)]
pub enum Watch {
    LinkSpeed,
    /// Keeps `state.network` fresh while shown.
    Network,
    Clock,
    Act(Action),
}

pub fn rows(page: CustomPage, state: &Value, t: &Strings, facts: &Facts) -> Option<Vec<Row>> {
    Some(match page {
        CustomPage::DabReceiver => radio::receiver(&radio::dab(state), t),
        CustomPage::DabStations => radio::stations(&radio::dab(state), t),
        CustomPage::FmReceiver => {
            radio::fm_receiver(&radio::fm(state), radio::dab(state).logo_load, t)
        }
        CustomPage::FmStations => radio::fm_stations(&radio::fm(state), t),
        CustomPage::ApiToken => api::rows(state, t),
        CustomPage::About => system::about(t, facts),
        CustomPage::AudioInfo => system::audio(state, t),
        CustomPage::BtDevices => bluetooth::devices(state, t),
        CustomPage::SoftwareUpdate => system::update(state, t, facts),
        CustomPage::Restart => system::power(state, t, true),
        CustomPage::PowerOff => system::power(state, t, false),
        CustomPage::WifiLinkInfo => system::link_speed(state, t),
        CustomPage::WifiApPeers => wifi::peers(state, t),
        CustomPage::WifiClientInfo => wifi::client_info(state, t),
        CustomPage::WifiNetworks => wifi::networks(state, t),
        CustomPage::Ethernet => wifi::ethernet(state, t),
        CustomPage::CarReadings => car::readings(state, t),
        CustomPage::Obd2Info => car::obd2(state, t),
        CustomPage::CarService => car::service(state, t),
        CustomPage::DashboardLayouts => car::layouts(state, t),
        CustomPage::GpsInfo => gps::data(state, t),
        CustomPage::GpsHwInfo => gps::hardware(state, t),
        CustomPage::IconUploader => icon::rows(state, t),
        CustomPage::MfiCertificate => mfi::rows(state, t),
        CustomPage::Network => network::rows(state, t),
        CustomPage::ColorProfile(screen) => color_profile::rows(screen, state, t),
        CustomPage::Touch(screen) => touch::rows(screen, state, t),
        CustomPage::EqCurve => eq::curve(state, false),
        CustomPage::EqFilterCurve => eq::curve(state, true),
        CustomPage::EqFilter => eq::filter(state, t),
        CustomPage::EqFilters => eq::filters(state, t),
        CustomPage::EqProfile => eq::profile(state, t),
        CustomPage::EqProfiles => eq::profiles(state, t),
        _ => return None,
    })
}

pub fn dialog(page: CustomPage, state: &Value, t: &Strings) -> Option<Dialog> {
    match page {
        CustomPage::SoftwareUpdate => os_update::dialog(state, t),
        _ => None,
    }
}

pub fn watch(page: CustomPage) -> Option<Watch> {
    match page {
        CustomPage::Network => Some(Watch::Network),
        CustomPage::WifiLinkInfo
        | CustomPage::WifiApPeers
        | CustomPage::BtDevices
        | CustomPage::WifiClientInfo
        | CustomPage::Ethernet => Some(Watch::LinkSpeed),
        CustomPage::SoftwareUpdate => Some(Watch::Act(Action::CheckUpdate)),
        _ => None,
    }
}

pub(crate) fn info(label: String, icon: Option<&'static str>, value: String) -> Row {
    Row {
        kind: RowKind::Info,
        label,
        icon: icon.and_then(settings_icon),
        value,
        enabled: true,
        ..Row::default()
    }
}

pub(crate) fn mono(label: String, value: String) -> Row {
    Row {
        mono: true,
        ..info(label, None, value)
    }
}
