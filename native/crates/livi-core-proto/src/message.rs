// SPDX-FileCopyrightText: 2025-2026 Lasse Heitgres
// SPDX-License-Identifier: GPL-3.0-or-later
// Additional terms: see NOTICE

use std::fmt;

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::input::Input;
use crate::patch::PatchOp;
use crate::state::{Front, Screen, State};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum ToCore {
    Hello { protocol: u32, client: String },
    Resync,
    Input { input: Input },
    Action { id: u32, action: Action },
    Path { path: String },
    Spectrum { on: bool },
    LinkSpeed { on: bool },
    Blur(Blur),
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Blur {
    pub screen: Screen,
    pub band: Option<[f64; 4]>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum FromCore {
    Welcome {
        protocol: u32,
        version: String,
        rev: u64,
        state: Box<State>,
    },
    Refused {
        reason: String,
    },
    Patch {
        rev: u64,
        ops: Vec<PatchOp>,
    },
    Reply {
        id: u32,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        error: Option<String>,
    },
    Spectrum {
        bands: Vec<f32>,
    },
    OpenPage {
        path: String,
    },
    Key {
        name: String,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum Action {
    SetConfig {
        patch: Value,
    },
    Show {
        screen: Screen,
        front: Front,
    },
    Media {
        control: MediaControl,
    },
    PhoneMedia {
        control: MediaControl,
    },
    #[serde(rename_all = "camelCase")]
    Seek {
        position_ms: u32,
    },
    VideoPlay {
        playing: bool,
    },
    #[serde(rename_all = "camelCase")]
    VideoSeek {
        position_ms: u32,
    },
    VideoClose,
    SelectDevice {
        id: String,
    },
    ForgetDevice {
        id: String,
    },
    ConnectDevice {
        id: String,
    },
    AnswerPairing {
        id: u32,
        accept: bool,
    },
    AnswerRestart {
        accept: bool,
    },
    NextDevice,
    SelectClusterLayout {
        layout: String,
    },
    StepClusterLayout {
        by: i32,
    },
    SetDate {
        year: i32,
        month: i32,
        day: i32,
    },
    SetTime {
        hour: i32,
        minute: i32,
        second: i32,
    },
    MoveClusterLayout {
        layout: String,
        by: i32,
    },
    ShowClusterLayout {
        layout: String,
        on: bool,
    },
    ImportMfi {
        file: MfiFile,
        path: String,
    },
    RemoveMfi {
        file: MfiFile,
    },
    ImportColorProfile {
        screen: Screen,
        path: String,
    },
    RemoveColorProfile {
        screen: Screen,
    },
    CreateApiToken,
    DeleteApiToken,
    ResetService,
    ApplySettings,
    CheckUpdate,
    DownloadUpdate,
    InstallUpdate,
    AbortUpdate,
    OsUpdate {
        command: OsUpdateCommand,
    },
    DabScan,
    DabStopScan,
    DabRefreshLogos,
    WifiScan,
    WifiConnect {
        ssid: String,
        password: String,
    },
    WifiForget {
        ssid: String,
    },
    BtScan,
    BtPair {
        mac: String,
    },
    BtConnect {
        mac: String,
    },
    BtDisconnect {
        mac: String,
    },
    BtForget {
        mac: String,
    },
    BtPin {
        pin: String,
    },
    #[serde(rename_all = "camelCase")]
    DabPlay {
        service_id: u32,
    },
    DabResume,
    DabPause,
    DabStop,
    #[serde(rename_all = "camelCase")]
    DabFavorite {
        service_id: u32,
        favorite: bool,
    },
    #[serde(rename_all = "camelCase")]
    DabHide {
        service_id: u32,
        hidden: bool,
    },
    #[serde(rename_all = "camelCase")]
    DabMove {
        service_id: u32,
        by: i32,
    },
    FmScan,
    FmPlay {
        khz: u32,
    },
    FmSeek {
        up: bool,
    },
    FmResume,
    PhoneResume,
    LineResume,
    LinePause,
    CdResume,
    CdPause,
    CdTrack {
        track: u32,
    },
    CdSeek {
        ms: u32,
    },
    CdShuffle,
    CdRepeat,
    CdEject,
    FilesOpen {
        path: String,
    },
    FilesPlay {
        path: String,
    },
    FilesResume,
    FilesPause,
    FilesSeek {
        ms: u32,
    },
    FilesShuffle,
    FilesRepeat,
    FmFavorite {
        khz: u32,
        favorite: bool,
    },
    FmHide {
        khz: u32,
        hidden: bool,
    },
    FmMove {
        khz: u32,
        by: i32,
    },
    SetDongleRadio {
        radio: Radio,
        on: bool,
    },
    GamesRefresh,
    GamesImport,
    GamesLaunch {
        id: String,
    },
    GamesOpenRetroArch,
    GamesStop,
    ControllersList,
    ControllersScan,
    ControllerPair {
        mac: String,
    },
    MiniDspRefresh,
    #[serde(rename_all = "camelCase")]
    MiniDspSetVolume {
        volume_db: f64,
    },
    #[serde(rename_all = "camelCase")]
    MiniDspSetBass {
        gain_db: f64,
    },
    MiniDspSelectPreset {
        preset: u32,
    },
    /// The network page is open (`on`) or closed: its status is kept fresh while open.
    NetworkWatch {
        on: bool,
    },
    NetworkRefresh,
    NetworkScan,
    NetworkConnect {
        ssid: String,
        /// None for an open network or to reuse a saved profile.
        psk: Option<Secret>,
        hidden: bool,
        /// None lets the helper detect it from the scan.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        security: Option<WifiSecurity>,
    },
    NetworkForget {
        uuid: String,
    },
    Quit,
    Restart,
}

/// How a manually entered Wi-Fi network is secured.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WifiSecurity {
    Open,
    Wpa2,
    Wpa3,
}

/// A password. A plain string on the wire, never in `Debug` output.
#[derive(Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct Secret(pub String);

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(..)")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "camelCase")]
pub enum OsUpdateCommand {
    Status,
    Check { channel: crate::state::OsChannel },
    Stage,
    RequestReboot,
    CancelReboot,
    ConfirmReboot,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MfiFile {
    Certificate,
    Identity,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum MediaControl {
    PlayPause,
    Play,
    Pause,
    Next,
    Prev,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Radio {
    Wifi,
    Bt,
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;

    #[test]
    fn action_on_the_wire() {
        let msg = ToCore::Action {
            id: 7,
            action: Action::SetConfig {
                patch: json!({ "huVolume": 1.0 }),
            },
        };
        let wire = json!({ "type": "action", "id": 7, "action": { "kind": "setConfig", "patch": { "huVolume": 1.0 } } });
        assert_eq!(serde_json::to_value(&msg).unwrap(), wire);
        assert_eq!(serde_json::from_value::<ToCore>(wire).unwrap(), msg);
    }

    #[test]
    fn unit_variants_carry_only_their_tag() {
        assert_eq!(
            serde_json::to_value(ToCore::Resync).unwrap(),
            json!({ "type": "resync" })
        );
        assert_eq!(
            serde_json::to_value(Action::Quit).unwrap(),
            json!({ "kind": "quit" })
        );
    }

    #[test]
    fn os_update_actions_accept_only_typed_commands_and_channels() {
        let action = Action::OsUpdate {
            command: OsUpdateCommand::Check {
                channel: crate::state::OsChannel::Nightly,
            },
        };
        let wire =
            json!({ "kind": "osUpdate", "command": { "kind": "check", "channel": "nightly" } });
        assert_eq!(serde_json::to_value(&action).unwrap(), wire);
        assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), action);
        for command in [
            json!({ "kind": "install", "path": "/tmp/update.json" }),
            json!({ "kind": "check", "channel": "anything" }),
        ] {
            assert!(
                serde_json::from_value::<Action>(json!({ "kind": "osUpdate", "command": command }))
                    .is_err()
            );
        }
    }

    #[test]
    fn reply_leaves_out_a_missing_error() {
        let ok = FromCore::Reply { id: 3, error: None };
        assert_eq!(
            serde_json::to_value(&ok).unwrap(),
            json!({ "type": "reply", "id": 3 })
        );
        assert_eq!(
            serde_json::from_value::<FromCore>(json!({ "type": "reply", "id": 3 })).unwrap(),
            ok
        );
    }

    #[test]
    fn the_spectrum_goes_both_ways_in_its_own_messages() {
        let ask = ToCore::Spectrum { on: true };
        assert_eq!(
            serde_json::to_value(&ask).unwrap(),
            json!({ "type": "spectrum", "on": true })
        );
        let frame = FromCore::Spectrum {
            bands: vec![0.5, 1.0],
        };
        let wire = json!({ "type": "spectrum", "bands": [0.5, 1.0] });
        assert_eq!(serde_json::to_value(&frame).unwrap(), wire);
        assert_eq!(serde_json::from_value::<FromCore>(wire).unwrap(), frame);
    }

    #[test]
    fn a_blur_band_names_its_screen() {
        let ask = ToCore::Blur(Blur {
            screen: Screen::Cluster,
            band: Some([0.0, 0.6, 1.0, 0.4]),
        });
        let wire = json!({ "type": "blur", "screen": "cluster", "band": [0.0, 0.6, 1.0, 0.4] });
        assert_eq!(serde_json::to_value(&ask).unwrap(), wire);
        assert_eq!(serde_json::from_value::<ToCore>(wire).unwrap(), ask);
    }

    #[test]
    fn mfi_files_travel_by_name() {
        let import = Action::ImportMfi {
            file: MfiFile::Identity,
            path: "/media/usb/identity.pk8".into(),
        };
        let wire =
            json!({ "kind": "importMfi", "file": "identity", "path": "/media/usb/identity.pk8" });
        assert_eq!(serde_json::to_value(&import).unwrap(), wire);
        assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), import);
        assert_eq!(
            serde_json::to_value(Action::RemoveMfi {
                file: MfiFile::Certificate
            })
            .unwrap(),
            json!({ "kind": "removeMfi", "file": "certificate" })
        );
    }

    #[test]
    fn games_actions_travel_by_name() {
        let launch = Action::GamesLaunch { id: "abc".into() };
        let wire = json!({ "kind": "gamesLaunch", "id": "abc" });
        assert_eq!(serde_json::to_value(&launch).unwrap(), wire);
        assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), launch);
        assert_eq!(
            serde_json::to_value(Action::GamesOpenRetroArch).unwrap(),
            json!({ "kind": "gamesOpenRetroArch" })
        );
        assert_eq!(
            serde_json::to_value(Action::ControllerPair {
                mac: "AA:BB:CC:DD:EE:FF".into()
            })
            .unwrap(),
            json!({ "kind": "controllerPair", "mac": "AA:BB:CC:DD:EE:FF" })
        );
    }

    #[test]
    fn minidsp_actions_on_the_wire() {
        let volume = Action::MiniDspSetVolume { volume_db: -18.5 };
        let wire = json!({ "kind": "miniDspSetVolume", "volumeDb": -18.5 });
        assert_eq!(serde_json::to_value(&volume).unwrap(), wire);
        assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), volume);
        assert_eq!(
            serde_json::to_value(Action::MiniDspSetBass { gain_db: 3.0 }).unwrap(),
            json!({ "kind": "miniDspSetBass", "gainDb": 3.0 })
        );
        assert_eq!(
            serde_json::to_value(Action::MiniDspSelectPreset { preset: 2 }).unwrap(),
            json!({ "kind": "miniDspSelectPreset", "preset": 2 })
        );
        assert_eq!(
            serde_json::to_value(Action::MiniDspRefresh).unwrap(),
            json!({ "kind": "miniDspRefresh" })
        );
    }

    #[test]
    fn network_actions_on_the_wire() {
        let join = Action::NetworkConnect {
            ssid: "Garage".into(),
            psk: Some(Secret("hunter22".into())),
            hidden: false,
            security: None,
        };
        let wire = json!({ "kind": "networkConnect", "ssid": "Garage", "psk": "hunter22", "hidden": false });
        assert_eq!(serde_json::to_value(&join).unwrap(), wire);
        assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), join);
        let wpa3 = Action::NetworkConnect {
            ssid: "Garage".into(),
            psk: Some(Secret("hunter22".into())),
            hidden: true,
            security: Some(WifiSecurity::Wpa3),
        };
        let wire = json!({ "kind": "networkConnect", "ssid": "Garage", "psk": "hunter22", "hidden": true, "security": "wpa3" });
        assert_eq!(serde_json::to_value(&wpa3).unwrap(), wire);
        assert_eq!(serde_json::from_value::<Action>(wire).unwrap(), wpa3);
        assert!(!format!("{join:?}").contains("hunter22"));
        assert_eq!(
            serde_json::to_value(Action::NetworkForget { uuid: "u-1".into() }).unwrap(),
            json!({ "kind": "networkForget", "uuid": "u-1" })
        );
        assert_eq!(
            serde_json::to_value(Action::NetworkWatch { on: true }).unwrap(),
            json!({ "kind": "networkWatch", "on": true })
        );
        assert_eq!(
            serde_json::to_value(Action::NetworkScan).unwrap(),
            json!({ "kind": "networkScan" })
        );
    }

    #[test]
    fn unknown_message_is_rejected() {
        assert!(serde_json::from_value::<ToCore>(json!({ "type": "launchMissiles" })).is_err());
    }
}
