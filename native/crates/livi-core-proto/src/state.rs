// SPDX-FileCopyrightText: 2025-2026 Lasse Heitgres
// SPDX-License-Identifier: GPL-3.0-or-later
// Additional terms: see NOTICE

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};

use crate::config::{Config, WifiBand};
use crate::picture::Picture;
use crate::theme::Cluster;

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct State {
    pub front: PerScreen<Front>,
    pub sessions: Sessions,
    pub now_playing: NowPlaying,
    #[serde(default)]
    pub audio: Option<AudioStream>,
    #[serde(default)]
    pub video_playback: Option<VideoPlayback>,
    pub navigation: Navigation,
    pub system: System,
    pub devices: Vec<DeviceView>,
    pub cameras: Vec<CameraView>,
    pub mfi: Mfi,
    #[serde(default)]
    pub api_token: Option<String>,
    pub signals: Map<String, Value>,
    #[serde(default)]
    pub gnss: Value,
    pub update: Update,
    pub cluster: Cluster,
    pub dab: Dab,
    #[serde(default)]
    pub games: Games,
    #[serde(default)]
    pub minidsp: MiniDsp,
    #[serde(default)]
    pub network: Network,
    #[serde(default)]
    pub fm: Fm,
    #[serde(default)]
    pub cd: Cd,
    #[serde(default)]
    pub files: Files,
    #[serde(default)]
    pub line: Line,
    #[serde(default)]
    pub library: Library,
    #[serde(default)]
    pub interaction: Option<Interaction>,
    pub config: Config,
}

/// Wired and wireless networking under LIVI OS, as `/usr/libexec/livi-network` reports it.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Network {
    /// The image ships the helper, so there is something to show.
    pub available: bool,
    pub status: Option<NetworkStatus>,
    /// The last scan, strongest first.
    pub networks: Vec<OsWifiNetwork>,
    pub scanned: bool,
    pub scanning: bool,
    /// The SSID being joined.
    pub connecting: Option<String>,
    /// The UUID of the profile being forgotten.
    pub forgetting: Option<String>,
    pub error: Option<NetworkError>,
    /// Counts the joins the core started; the latest one is `joins`.
    pub joins: u64,
    /// How the latest finished join ended. Stays until the next one ends, so
    /// a join over before anyone saw `connecting` is not missed.
    pub joined: Option<JoinOutcome>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct JoinOutcome {
    /// The `joins` count of this join.
    pub id: u64,
    pub ssid: String,
    pub connected: bool,
    pub error: Option<NetworkError>,
}

/// `livi-network status`. The aliases take the helper's snake_case names.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NetworkStatus {
    pub state: String,
    pub connectivity: String,
    pub devices: Vec<NetDevice>,
    #[serde(alias = "projection_ap")]
    pub projection_ap: bool,
    #[serde(alias = "wifi_profiles")]
    pub wifi_profiles: Vec<WifiProfile>,
    pub clock: NetClock,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NetDevice {
    pub device: String,
    /// `ethernet` or `wifi`.
    #[serde(rename = "type")]
    pub kind: String,
    pub state: String,
    pub connection: Option<String>,
    pub ipv4: Vec<String>,
    pub gateway: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct WifiProfile {
    pub uuid: String,
    pub name: String,
    pub ssid: String,
    pub autoconnect: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NetClock {
    pub synchronized: bool,
    pub rtc: bool,
    pub utc: Option<String>,
    pub server: Option<String>,
    /// `utc` in the local time zone, filled in by the core.
    pub local: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct OsWifiNetwork {
    pub ssid: String,
    /// 0-100.
    pub signal: u8,
    /// Empty for an open network.
    pub security: String,
    #[serde(alias = "in_use")]
    pub in_use: bool,
    pub saved: bool,
}

/// One of the helper's codes (`invalid`, `not-found`, `projection-ap`, `no-wifi`, `timeout`,
/// `unavailable`, `nmcli`, `activation-failed`) and its text.
#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct NetworkError {
    pub code: String,
    pub message: String,
}

/// What the MiniDSP daemon last reported for the configured device.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MiniDsp {
    /// A status answer came back at least once, so the page leaves "connecting".
    pub checked: bool,
    pub busy: bool,
    pub connected: bool,
    pub preset: u32,
    pub source: String,
    pub volume_db: f64,
    pub muted: bool,
    pub product_name: Option<String>,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Games {
    pub library: Vec<GameView>,
    pub scanned: bool,
    pub importing: bool,
    pub last_import: Option<GameImport>,
    pub run: GameRun,
    pub game_id: Option<String>,
    pub error: Option<String>,
    pub controllers: Vec<ControllerView>,
    pub scanning: bool,
    pub pairing: Option<String>,
    pub controller_error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameView {
    pub id: String,
    pub title: String,
    pub system: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub thumbnail: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct GameImport {
    pub games: u32,
    pub playlists: u32,
    pub thumbnails_downloaded: u32,
    pub thumbnails_missing: u32,
    pub missing_cores: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GameRun {
    #[default]
    Idle,
    Launching,
    Running,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ControllerView {
    pub mac: String,
    pub name: String,
    pub paired: bool,
    pub connected: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(
    tag = "kind",
    rename_all = "camelCase",
    rename_all_fields = "camelCase"
)]
pub enum Interaction {
    Pairing {
        id: u32,
        name: String,
        mac: String,
        passkey: Option<u32>,
    },
    Restart {
        host: bool,
        seconds: u32,
    },
}

impl State {
    pub fn refresh(&mut self, section: &str, value: &Value) -> Result<(), String> {
        fn read<'a, T: Deserialize<'a>>(value: &'a Value) -> Result<T, String> {
            T::deserialize(value).map_err(|e| e.to_string())
        }
        match section {
            "front" => self.front = read(value)?,
            "sessions" => self.sessions = read(value)?,
            "nowPlaying" => self.now_playing = read(value)?,
            "audio" => self.audio = read(value)?,
            "videoPlayback" => self.video_playback = read(value)?,
            "navigation" => self.navigation = read(value)?,
            "system" => self.system = read(value)?,
            "devices" => self.devices = read(value)?,
            "cameras" => self.cameras = read(value)?,
            "mfi" => self.mfi = read(value)?,
            "apiToken" => self.api_token = read(value)?,
            "signals" => self.signals = read(value)?,
            "gnss" => self.gnss = read(value)?,
            "update" => self.update = read(value)?,
            "cluster" => self.cluster = read(value)?,
            "dab" => self.dab = read(value)?,
            "games" => self.games = read(value)?,
            "minidsp" => self.minidsp = read(value)?,
            "network" => self.network = read(value)?,
            "fm" => self.fm = read(value)?,
            "cd" => self.cd = read(value)?,
            "files" => self.files = read(value)?,
            "line" => self.line = read(value)?,
            "library" => self.library = read(value)?,
            "interaction" => self.interaction = read(value)?,
            "config" => self.config = read(value)?,
            _ => return Err(format!("unknown section {section}")),
        }
        Ok(())
    }

    pub fn filled(partial: Value) -> Value {
        let mut full = serde_json::to_value(State::default()).unwrap_or(Value::Null);
        overlay(&mut full, partial);
        full
    }
}

fn overlay(base: &mut Value, top: Value) {
    match (base, top) {
        (Value::Object(base), Value::Object(top)) => {
            for (key, value) in top {
                match base.get_mut(&key) {
                    Some(slot) => overlay(slot, value),
                    None => {
                        base.insert(key, value);
                    }
                }
            }
        }
        (base, top) => *base = top,
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Dab {
    pub receiver: Option<String>,
    pub last_station: Option<u32>,
    pub scan: Option<DabScan>,
    pub active: bool,
    pub station: Option<u32>,
    pub playing: bool,
    pub text: Option<String>,
    pub signal: DabSignal,
    pub error: Option<String>,
    pub gains_db: Vec<f64>,
    pub slide: Option<Picture>,
    #[serde(default)]
    pub logo_load: LogoLoad,
    /// Last, so comparing two states stops at a changed small field before the logos.
    pub stations: Vec<DabStation>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum LogoLoad {
    #[default]
    Idle,
    Loading,
    Offline,
    ScanNeeded,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DabStation {
    pub service_id: u32,
    pub label: String,
    pub short_label: String,
    pub ensemble: String,
    pub channel: String,
    pub frequency_hz: u32,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub radio_dns: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<Picture>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Repeat {
    #[default]
    Off,
    One,
    All,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Cd {
    pub active: bool,
    pub playing: bool,
    pub track: u32,
    #[serde(default)]
    pub disc: String,
    pub title: String,
    #[serde(default)]
    pub artist: String,
    pub album: String,
    pub tracks: u32,
    pub elapsed_ms: u32,
    pub duration_ms: u32,
    pub shuffle: bool,
    pub repeat: Repeat,
    #[serde(skip)]
    pub artwork: Option<Picture>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Line {
    pub available: bool,
    pub active: bool,
    pub playing: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Files {
    pub active: bool,
    pub playing: bool,
    pub file: Option<String>,
    pub track: u32,
    pub tracks: u32,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub elapsed_ms: u32,
    pub duration_ms: u32,
    pub shuffle: bool,
    pub repeat: Repeat,
    pub removable: bool,
    pub folder: Option<Folder>,
    pub video: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Folder {
    pub path: String,
    pub name: String,
    pub parent: Option<String>,
    pub entries: Vec<Entry>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    pub name: String,
    pub path: String,
    pub folder: bool,
    #[serde(default)]
    pub video: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct Library {
    pub volumes: Vec<Volume>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Volume {
    pub kind: VolumeKind,
    pub name: String,
    pub path: String,
    #[serde(default)]
    pub tracks: u32,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub waking: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum VolumeKind {
    Local,
    Removable,
    Cd,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Fm {
    #[serde(default)]
    pub receiver: Option<String>,
    pub last_station: Option<u32>,
    pub scan: Option<DabScan>,
    pub active: bool,
    pub station: Option<u32>,
    pub playing: bool,
    pub name: Option<String>,
    pub text: Option<String>,
    #[serde(default)]
    pub pi: Option<u16>,
    pub signal: FmSignal,
    pub error: Option<String>,
    /// Last, so comparing two states stops at a changed small field before the logos.
    pub stations: Vec<FmStation>,
}

impl Fm {
    pub fn logo(&self, khz: u32) -> Option<&Picture> {
        let listed = self.stations.iter().find(|st| st.khz == khz)?;
        let heard = self.pi.is_none() || self.pi == listed.pi;
        listed.logo.as_ref().filter(|_| heard)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FmStation {
    pub khz: u32,
    pub name: String,
    #[serde(default)]
    pub pi: Option<u16>,
    #[serde(default)]
    pub favorite: bool,
    #[serde(default)]
    pub hidden: bool,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ecc: Option<u8>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logo: Option<Picture>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct FmSignal {
    pub quality: u32,
    pub stereo: bool,
    pub rds: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DabScan {
    pub channel: String,
    pub done: u32,
    pub total: u32,
    pub found: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DabSignal {
    pub locked: bool,
    pub quality: u32,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Update {
    pub latest: Option<Release>,
    pub checking: bool,
    pub checked: bool,
    pub phase: UpdatePhase,
    pub received: f64,
    pub total: f64,
    pub error: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Release {
    pub version: String,
    pub commit: String,
    pub run: String,
    pub url: Option<String>,
}

pub const UPDATE_ABORTED: &str = "Aborted";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum UpdatePhase {
    #[default]
    Idle,
    Download,
    Ready,
    Installing,
    Relaunching,
    Error,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OsChannel {
    #[default]
    Stable,
    Nightly,
}

impl OsChannel {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Stable => "stable",
            Self::Nightly => "nightly",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OsUpdatePhase {
    #[default]
    Idle,
    Checking,
    Downloading,
    Staging,
    Rebooting,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OsUpdate {
    pub enabled: bool,
    pub channel: OsChannel,
    pub status: Option<OsStatus>,
    pub release: Option<OsRelease>,
    pub phase: OsUpdatePhase,
    pub message: String,
    pub received: u64,
    pub total: u64,
    pub error: Option<String>,
    pub confirm_reboot: bool,
}

/// JSON returned by the image's signed updater, not the application release feed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsStatus {
    pub board: String,
    pub version: String,
    pub serial: u64,
    pub slot: String,
    pub trial: bool,
    pub pending: bool,
    pub staged: Option<OsStaged>,
    pub update_key: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsStaged {
    pub version: String,
    pub serial: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OsRelease {
    pub channel: OsChannel,
    pub installed: String,
    pub available: String,
    pub update: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CameraView {
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Mfi {
    pub certificate: bool,
    pub identity: bool,
    pub generation: Option<u8>,
    pub error: Option<String>,
    #[serde(default)]
    pub probed: bool,
    #[serde(default)]
    pub chip: Option<MfiChip>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MfiChip {
    pub bus: u32,
    pub address: u16,
    pub generation: Option<u8>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DeviceView {
    pub id: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub protocol: Option<Protocol>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub last_transport: Option<String>,
    pub status: DeviceStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battery_level: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub battery_charging: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub signal_strength: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier_name: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub session: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum DeviceStatus {
    Active,
    Available,
    #[default]
    Offline,
}

/// A pending host power change; absent while the host keeps running.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "kebab-case")]
pub enum HostPower {
    #[serde(rename_all = "camelCase")]
    IgnitionOff {
        seconds_remaining: u32,
    },
    Poweroff,
    Reboot,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct System {
    #[serde(default)]
    pub power_busy: bool,
    #[serde(default)]
    pub power_error: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub host_power: Option<HostPower>,
    #[serde(default)]
    pub os_update: OsUpdate,
    #[serde(default)]
    pub obd2: Value,
    pub wifi_interfaces: Vec<String>,
    pub bt_adapters: Vec<String>,
    pub interface_models: BTreeMap<String, String>,
    pub dongle: Option<DongleRadios>,
    pub link_speed: Option<LinkSpeed>,
    pub wifi_bands: Vec<WifiBand>,
    pub wifi_channels: Vec<u32>,
    pub wifi_countries: Vec<String>,
    pub displays: Vec<Display>,
    pub displays_settable: bool,
    #[serde(default)]
    pub color_profiles: bool,
    #[serde(default)]
    pub color_profile_error: PerScreen<Option<String>>,
    pub mfi_on_board: bool,
    pub audio_sinks: Vec<AudioDevice>,
    pub audio_sources: Vec<AudioDevice>,
    pub start_page: String,
    pub fonts: Vec<String>,
    pub utc_offset_minutes: Option<i32>,
    #[serde(default)]
    pub muted: bool,
    #[serde(default)]
    pub hushed: bool,
    #[serde(default)]
    pub sounding: bool,
    #[serde(default)]
    pub display_off: bool,
    #[serde(default)]
    pub blurs: bool,
    #[serde(default)]
    pub screen_mm: Option<(u32, u32)>,
    #[serde(default)]
    pub apply_pending: bool,
    #[serde(default)]
    pub wifi_client: WifiClient,
    #[serde(default)]
    pub bluetooth: Bluetooth,
    #[serde(default)]
    pub ap_peers: Vec<WifiPeer>,
    #[serde(default)]
    pub interfaces: Vec<NetInterface>,
    #[serde(default)]
    pub ap_ssid: Option<String>,
    #[serde(default)]
    pub clock_confirmed: bool,
    #[serde(default)]
    pub service_days: Option<u32>,
    #[serde(default)]
    pub service_odometer_m: Option<f64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioDevice {
    pub id: String,
    pub name: String,
    pub is_default: bool,
    pub offline: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct DongleRadios {
    pub wifi: bool,
    pub bt: bool,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct WifiClient {
    pub scanning: bool,
    pub joining: bool,
    pub error: Option<String>,
    pub failed: Option<String>,
    pub networks: Vec<WifiNetwork>,
    pub link: Option<ClientLink>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Bluetooth {
    pub scanning: bool,
    pub busy: Option<String>,
    pub pin: Option<String>,
    pub code: Option<String>,
    pub failed: Option<String>,
    pub error: Option<String>,
    pub devices: Vec<BtDevice>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BtDevice {
    pub mac: String,
    pub name: String,
    pub paired: bool,
    pub connected: bool,
    pub class: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WifiNetwork {
    pub ssid: String,
    pub security: String,
    pub signal: u32,
    pub freq_mhz: u32,
    pub in_use: bool,
    #[serde(default)]
    pub saved: bool,
    #[serde(default)]
    pub away: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClientSecurity {
    Open,
    Owe,
    Psk,
    Sae,
}

impl ClientSecurity {
    pub fn of_scan(security: &str) -> Option<Self> {
        let has = |word: &str| security.split_whitespace().any(|w| w == word);
        if has("802.1X") || has("WEP") {
            None
        } else if has("WPA1") || has("WPA2") {
            Some(Self::Psk)
        } else if has("WPA3") {
            Some(Self::Sae)
        } else if has("OWE") {
            Some(Self::Owe)
        } else if security.trim().is_empty() || security.trim() == "--" {
            Some(Self::Open)
        } else {
            None
        }
    }

    pub fn of_key_mgmt(name: &str) -> Option<Self> {
        [Self::Open, Self::Owe, Self::Psk, Self::Sae]
            .into_iter()
            .find(|s| s.key_mgmt() == name)
    }

    pub fn key_mgmt(self) -> &'static str {
        match self {
            Self::Open => "none",
            Self::Owe => "owe",
            Self::Psk => "wpa-psk",
            Self::Sae => "sae",
        }
    }

    pub fn needs_password(self) -> bool {
        matches!(self, Self::Psk | Self::Sae)
    }
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct ClientLink {
    pub ssid: String,
    pub bssid: String,
    pub signal_dbm: Option<i32>,
    pub freq_mhz: u32,
    pub width_mhz: u32,
    pub down_rate: u32,
    pub up_rate: u32,
    pub ip: Option<String>,
    pub dhcp: bool,
    pub gateway: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct NetInterface {
    pub name: String,
    pub up: bool,
    pub mac: String,
    pub speed_mbps: Option<u32>,
    pub ipv4: Vec<String>,
    pub dhcp: bool,
    pub gateway: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WifiPeer {
    pub mac: String,
    pub signal_dbm: Option<i32>,
    pub down_rate: u32,
    pub up_rate: u32,
    pub connected_secs: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LinkSpeed {
    pub down_mbps: f64,
    pub up_mbps: f64,
    pub down_rate: f64,
    pub up_rate: f64,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Navigation {
    pub active: Option<bool>,
    pub order_type: Option<u32>,
    pub road_name: Option<String>,
    pub after_road_name: Option<String>,
    pub destination_name: Option<String>,
    pub time_to_destination: Option<f64>,
    pub distance_to_destination: Option<f64>,
    pub remain_distance: Option<f64>,
    pub maneuver_type: Option<u32>,
    pub turn_side: Option<u32>,
    pub junction_type: Option<u32>,
    pub turn_angle: Option<i32>,
    pub eta: Option<f64>,
    pub eta_text: Option<String>,
    pub app_name: Option<String>,
    pub image: Option<String>,
    pub maneuver_text: Option<String>,
    pub maneuver_distance_text: Option<String>,
    pub destination_distance_text: Option<String>,
    pub time_left_text: Option<String>,
    pub distance_to_destination_display: Option<String>,
    pub distance_to_destination_units: Option<u32>,
    pub remain_distance_display: Option<String>,
    pub remain_distance_units: Option<u32>,
    pub maneuver_count: Option<u32>,
    pub visible_in_app: Option<bool>,
    pub lane_guidance_index: Option<u32>,
    pub lane_guidance_count: Option<u32>,
    pub lane_guidance_shown: Option<bool>,
    pub source_supports_route_guidance: Option<bool>,
    pub destination_time_zone_offset_minutes: Option<i32>,
    #[serde(default)]
    pub maneuvers: Vec<Maneuver>,
    #[serde(default)]
    pub current_maneuvers: Vec<u32>,
    #[serde(default)]
    pub lane_guidance: Vec<LaneGuidance>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Maneuver {
    pub index: u32,
    pub maneuver_type: Option<u32>,
    pub turn_side: Option<u32>,
    pub junction_type: Option<u32>,
    pub turn_angle: Option<i32>,
    pub after_road_name: Option<String>,
    pub description: Option<String>,
    pub distance_between: Option<u32>,
    pub distance_between_display: Option<String>,
    pub distance_between_units: Option<u32>,
    pub junction_angles: Vec<i32>,
    pub linked_lane_guidance: Option<u32>,
    pub exit_info: Option<String>,
    pub maneuver_text: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct LaneGuidance {
    pub index: u32,
    pub description: Option<String>,
    pub lanes: Vec<Lane>,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Lane {
    pub index: u32,
    pub status: Option<u32>,
    pub angles: Vec<i32>,
    pub highlight_angle: Option<i32>,
}

#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NowPlaying {
    pub title: Option<String>,
    pub artist: Option<String>,
    pub album: Option<String>,
    pub app: Option<String>,
    pub duration_ms: Option<f64>,
    pub elapsed_ms: Option<f64>,
    pub playing: Option<bool>,
    pub artwork: Option<Picture>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub player: Option<Player>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shuffle: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub repeat: Option<Repeat>,
    #[serde(default, skip_serializing_if = "MediaCaps::is_none")]
    pub can: MediaCaps,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub item: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<u32>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub app_bundle: Option<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Player {
    Phone,
    Cd,
    Files,
    Line,
    Dab,
    Fm,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaCaps {
    pub pause: bool,
    pub next: bool,
    pub previous: bool,
    pub seek: bool,
    pub shuffle: bool,
    pub repeat: bool,
}

impl MediaCaps {
    pub const ALL: Self = Self {
        pause: true,
        next: true,
        previous: true,
        seek: true,
        shuffle: true,
        repeat: true,
    };

    pub fn is_none(&self) -> bool {
        *self == Self::default()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AudioStream {
    pub codec: String,
    pub rate: u32,
    pub bits: u8,
    pub channels: u8,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub buffered: Option<bool>,
    pub buffer_ms: u32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_ms: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VideoPlayback {
    pub playing: bool,
    pub position_ms: f64,
    pub duration_ms: Option<f64>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Sessions {
    pub active: Option<Protocol>,
    pub video: bool,
    pub held: bool,
    pub position: u32,
    pub total: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Carplay,
    Androidauto,
    Airplay,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Screen {
    Main,
    Cluster,
    Aux,
}

impl Screen {
    pub const ALL: [Screen; 3] = [Screen::Main, Screen::Cluster, Screen::Aux];
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Front {
    #[default]
    Livi,
    Projection,
    Cluster,
    Camera,
}

#[derive(Debug, Clone, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Display {
    pub connector: String,
    pub id: String,
    pub panel: String,
    pub screen: Option<Screen>,
    pub current: Option<String>,
    #[serde(default)]
    pub panel_default: Option<String>,
    pub modes: Vec<String>,
    pub touch: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct PerScreen<T> {
    pub main: T,
    pub cluster: T,
    pub aux: T,
}

impl<T: Clone> PerScreen<T> {
    pub fn all(value: T) -> Self {
        Self {
            main: value.clone(),
            cluster: value.clone(),
            aux: value,
        }
    }
}

impl<T> PerScreen<T> {
    pub fn get(&self, screen: Screen) -> &T {
        match screen {
            Screen::Main => &self.main,
            Screen::Cluster => &self.cluster,
            Screen::Aux => &self.aux,
        }
    }

    pub fn get_mut(&mut self, screen: Screen) -> &mut T {
        match screen {
            Screen::Main => &mut self.main,
            Screen::Cluster => &mut self.cluster,
            Screen::Aux => &mut self.aux,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn older_system_snapshots_default_to_os_updates_disabled() {
        let mut value = serde_json::to_value(System::default()).unwrap();
        value.as_object_mut().unwrap().remove("osUpdate");
        let system: System = serde_json::from_value(value).unwrap();
        assert_eq!(system.os_update, OsUpdate::default());
        assert!(!system.os_update.enabled);
    }

    #[test]
    fn every_section_reads_back_what_the_core_wrote() {
        let mut written = State::default();
        written.sessions.total = 2;
        written.config.language = "de".into();
        written.video_playback = Some(VideoPlayback::default());
        let Value::Object(sections) = serde_json::to_value(&written).unwrap() else {
            panic!("a state is an object");
        };
        let mut read = State::default();
        for (section, value) in &sections {
            read.refresh(section, value).unwrap();
        }
        assert_eq!(read, written);
    }

    #[test]
    fn a_broken_section_is_refused_and_the_rest_kept() {
        let mut state = State::default();
        assert!(
            state
                .refresh("sessions", &serde_json::json!({ "total": "two" }))
                .is_err()
        );
        assert!(state.refresh("weather", &Value::Null).is_err());
        assert_eq!(state, State::default());
    }

    #[test]
    fn a_partial_state_is_filled_with_the_defaults() {
        let filled = State::filled(serde_json::json!({
            "config": { "language": "de" },
            "sessions": { "active": "carplay" }
        }));
        let state: State = serde_json::from_value(filled).unwrap();
        assert_eq!(state.config.language, "de");
        assert_eq!(
            state.config.projection_width,
            crate::config::defaults().projection_width
        );
        assert_eq!(state.sessions.active, Some(Protocol::Carplay));
    }

    #[test]
    fn per_screen_addresses_each_screen() {
        let mut fronts = PerScreen {
            main: Front::Livi,
            cluster: Front::Livi,
            aux: Front::Livi,
        };
        *fronts.get_mut(Screen::Cluster) = Front::Cluster;
        assert_eq!(*fronts.get(Screen::Main), Front::Livi);
        assert_eq!(*fronts.get(Screen::Cluster), Front::Cluster);
        assert_eq!(*fronts.get(Screen::Aux), Front::Livi);
    }

    #[test]
    fn fronts_are_lower_case_on_the_wire() {
        let fronts = PerScreen {
            main: Front::Projection,
            cluster: Front::Cluster,
            aux: Front::Camera,
        };
        assert_eq!(
            serde_json::to_string(&fronts).unwrap(),
            r#"{"main":"projection","cluster":"cluster","aux":"camera"}"#
        );
    }

    #[test]
    fn now_playing_says_null_for_what_the_phone_did_not_tell() {
        let np = NowPlaying {
            title: Some("Song".into()),
            playing: Some(true),
            ..Default::default()
        };
        assert_eq!(
            serde_json::to_value(&np).unwrap(),
            serde_json::json!({
                "title": "Song", "artist": null, "album": null, "app": null,
                "durationMs": null, "elapsedMs": null, "playing": true, "artwork": null
            })
        );
    }

    #[test]
    fn sessions_name_the_protocol_as_the_ui_does() {
        let sessions = Sessions {
            active: Some(Protocol::Androidauto),
            video: true,
            held: false,
            position: 1,
            total: 2,
        };
        assert_eq!(
            serde_json::to_string(&sessions).unwrap(),
            r#"{"active":"androidauto","video":true,"held":false,"position":1,"total":2}"#
        );
        assert_eq!(
            serde_json::to_string(&Sessions::default()).unwrap(),
            r#"{"active":null,"video":false,"held":false,"position":0,"total":0}"#
        );
    }
}
