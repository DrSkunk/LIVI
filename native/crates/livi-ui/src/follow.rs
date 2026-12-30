// SPDX-FileCopyrightText: 2025-2026 Lasse Heitgres
// SPDX-License-Identifier: GPL-3.0-or-later
// Additional terms: see NOTICE

use std::collections::BTreeSet;

use livi_core_proto::state::{Cd, Files, Front, HostPower, Line, Protocol, State, VideoPlayback};
use livi_ui_model::shell::{Look, Tab, look_at};
use livi_ui_model::sources::{Source, sources};

use crate::PhoneState;
use crate::dashboard_ui::{DashReader, DashView};
use crate::media::{MediaReader, MediaView, Radios};
use livi_ui_model::dashboard::screens::secondary;
use livi_ui_model::mask::{Mask, Stream, mask};
use livi_ui_model::overlay;

pub enum Update {
    Media(Box<MediaView>),
    Games(crate::games_ui::GamesView),
    MiniDsp(livi_ui_model::minidsp::View),
    Radio(Box<Radios>),
    Line(Line),
    Cd(Cd),
    Files(Box<Files>),
    Sources(Vec<Source>),
    Dash(Box<DashView>),
    DashOn(livi_core_proto::state::Screen, Box<DashView>),
    Secondary(Vec<livi_ui_model::dashboard::screens::Secondary>),
    Front(Front),
    Phone(PhoneState),
    Look(Look),
    Kiosk(bool),
    Silent(bool),
    #[cfg(target_os = "macos")]
    Shape(u32, u32),
    Settings,
    Spectrum(Vec<f32>),
    Open(String),
    Key(String),
    Volume(livi_ui_model::overlay::Level),
    PhoneName(String),
    Camera(bool),
    MainMask(Option<Mask>),
    ViewArea(livi_core_proto::config::ViewArea),
    Fonts(Vec<String>),
    Video(Option<VideoPlayback>),
    Mirrored(bool),
    Projection(Option<Protocol>),
    Held(bool),
    Power(Option<HostPower>),
    ScreenMm(Option<(u32, u32)>),
    Ask(
        Option<livi_core_proto::state::Interaction>,
        Box<livi_core_proto::state::Update>,
    ),
}

#[derive(Default)]
pub struct Follow {
    media: MediaReader,
    covers: crate::games_ui::CoverReader,
    front: Option<Front>,
    phone: Option<PhoneState>,
    line: Option<Line>,
    cd: Option<Cd>,
    files: Option<Files>,
    sources: Option<Vec<Source>>,
    look: Option<Look>,
    kiosk: Option<bool>,
    silent: Option<bool>,
    #[cfg(target_os = "macos")]
    shape: Option<(u32, u32)>,
    dash: DashReader,
    others: Vec<(livi_core_proto::state::Screen, DashReader)>,
    secondary: Option<Vec<livi_ui_model::dashboard::screens::Secondary>>,
    volume: overlay::Volume,
    phones: overlay::Phone,
    started: bool,
    main_mask: Option<Option<Mask>>,
    view_area: Option<livi_core_proto::config::ViewArea>,
    fonts: Option<Vec<String>>,
    minidsp: Option<livi_ui_model::minidsp::View>,
    video: Option<Option<VideoPlayback>>,
    mirrored: Option<bool>,
    projection: Option<Option<Protocol>>,
    held: Option<bool>,
    power: Option<Option<HostPower>>,
    screen_mm: Option<Option<(u32, u32)>>,
    ask: Option<(
        Option<livi_core_proto::state::Interaction>,
        livi_core_proto::state::Update,
    )>,
}

impl Follow {
    pub fn decode(&mut self, updates: &mut [Update]) {
        for update in updates {
            match update {
                Update::Media(m) => m.decode(),
                Update::Radio(r) => self.media.decode_radios(r),
                Update::Dash(d) | Update::DashOn(_, d) => d.decode(),
                _ => {}
            }
        }
    }

    pub fn changed(&mut self, keys: Option<&BTreeSet<String>>, state: &State) -> Vec<Update> {
        let all = keys.is_none_or(|k| k.contains(""));
        let hit = |key: &str| all || keys.is_some_and(|k| k.contains(key));
        let mut out = Vec::new();
        if hit("nowPlaying") || hit("sessions") || hit("localMusic") {
            out.push(Update::Media(Box::new(self.media.read(state))));
        }
        if (hit("dab") || hit("fm"))
            && let Some(r) = self.media.read_radio(state)
        {
            out.push(Update::Radio(Box::new(r)));
        }
        if hit("games") {
            out.push(Update::Games(self.covers.read(state)));
        }
        if hit("minidsp") || hit("config") {
            let next = livi_ui_model::minidsp::view(state);
            if self.minidsp.as_ref() != Some(&next) {
                self.minidsp = Some(next.clone());
                out.push(Update::MiniDsp(next));
            }
        }

        if hit("line") && self.line.as_ref() != Some(&state.line) {
            self.line = Some(state.line.clone());
            out.push(Update::Line(state.line.clone()));
        }
        if hit("cd") && self.cd.as_ref() != Some(&state.cd) {
            self.cd = Some(state.cd.clone());
            out.push(Update::Cd(state.cd.clone()));
        }
        if hit("files") && self.files.as_ref() != Some(&state.files) {
            self.files = Some(state.files.clone());
            out.push(Update::Files(Box::new(state.files.clone())));
        }
        if hit("library") || hit("config") || hit("dab") || hit("line") {
            let now = sources(state);
            if self.sources.as_ref() != Some(&now) {
                self.sources = Some(now.clone());
                out.push(Update::Sources(now));
            }
        }
        if hit("sessions") {
            let phone = if state.sessions.active.is_none() {
                PhoneState::None
            } else if state.sessions.video {
                PhoneState::Streaming
            } else {
                PhoneState::Connected
            };
            if self.phone != Some(phone) {
                self.phone = Some(phone);
                out.push(Update::Phone(phone));
            }
            let mirrored = state.sessions.active == Some(Protocol::Airplay);
            if self.mirrored != Some(mirrored) {
                self.mirrored = Some(mirrored);
                out.push(Update::Mirrored(mirrored));
            }
            let projection = state.sessions.active;
            if self.projection != Some(projection) {
                self.projection = Some(projection);
                out.push(Update::Projection(projection));
            }
            let held = state.sessions.held;
            if self.held != Some(held) {
                self.held = Some(held);
                out.push(Update::Held(held));
            }
        }
        if hit("interaction") || hit("update") {
            let ask = (state.interaction.clone(), state.update.clone());
            if self.ask.as_ref() != Some(&ask) {
                out.push(Update::Ask(ask.0.clone(), Box::new(ask.1.clone())));
                self.ask = Some(ask);
            }
        }
        if hit("front") {
            let front = state.front.main;
            if self.front != Some(front) {
                self.front = Some(front);
                out.push(Update::Front(front));
            }
        }
        if hit("config") || hit("signals") {
            let next = look_at(&state.config, &state.signals);
            if self.look.as_ref() != Some(&next) {
                self.look = Some(next.clone());
                out.push(Update::Look(next));
            }
        }
        if hit("config") {
            let area = state.config.view_area.main;
            if self.view_area != Some(area) {
                self.view_area = Some(area);
                out.push(Update::ViewArea(area));
            }
            let kiosk = state.config.kiosk.main;
            if self.kiosk != Some(kiosk) {
                self.kiosk = Some(kiosk);
                out.push(Update::Kiosk(kiosk));
            }
            let silent = state.config.disable_audio_output;
            if self.silent != Some(silent) {
                self.silent = Some(silent);
                out.push(Update::Silent(silent));
            }
            #[cfg(target_os = "macos")]
            {
                let size = |v: u32| (v > 0).then_some(v);
                let shape =
                    size(state.config.main_screen_width).zip(size(state.config.main_screen_height));
                if let Some((w, h)) = shape
                    && self.shape != shape
                {
                    self.shape = shape;
                    out.push(Update::Shape(w, h));
                }
            }
        }
        if hit("videoPlayback") {
            let next = state.video_playback;
            if self.video != Some(next) {
                self.video = Some(next);
                out.push(Update::Video(next));
            }
        }
        if hit("sessions") || hit("config") {
            let next = mask(state, Stream::Main);
            if self.main_mask != Some(next) {
                self.main_mask = Some(next);
                out.push(Update::MainMask(next));
            }
        }
        if hit("signals") || hit("config") || hit("cluster") || hit("navigation") || hit("sessions")
        {
            let dark = self.look.as_ref().is_none_or(|l| l.dark);
            out.push(Update::Dash(Box::new(self.dash.read(
                state,
                livi_core_proto::state::Screen::Main,
                dark,
            ))));
            let wanted = secondary(state);
            if self.secondary.as_ref() != Some(&wanted) {
                self.secondary = Some(wanted.clone());
                out.push(Update::Secondary(wanted.clone()));
            }
            self.others
                .retain(|(screen, _)| wanted.iter().any(|w| w.screen == *screen));
            for w in wanted.iter().filter(|w| w.tabs.contains(&Tab::Dashboard)) {
                let reader = match self.others.iter_mut().position(|(s, _)| *s == w.screen) {
                    Some(i) => &mut self.others[i].1,
                    None => {
                        self.others.push((w.screen, DashReader::default()));
                        &mut self.others.last_mut().expect("just pushed").1
                    }
                };
                out.push(Update::DashOn(
                    w.screen,
                    Box::new(reader.read(state, w.screen, dark)),
                ));
            }
        }
        if hit("system") {
            let power = state.system.host_power;
            if self.power != Some(power) {
                self.power = Some(power);
                out.push(Update::Power(power));
            }
            crate::clock::set_offset(state.system.utc_offset_minutes);
            let fonts = state.system.fonts.clone();
            if self.fonts.as_ref() != Some(&fonts) {
                self.fonts = Some(fonts.clone());
                out.push(Update::Fonts(fonts));
            }
            let mm = state.system.screen_mm;
            if self.screen_mm != Some(mm) {
                self.screen_mm = Some(mm);
                out.push(Update::ScreenMm(mm));
            }
        }
        if hit("cameras") {
            let found = !state.cameras.is_empty();
            out.push(Update::Camera(found));
        }
        if livi_ui_model::settings::STATE_READ
            .iter()
            .any(|key| hit(key))
        {
            out.push(Update::Settings);
        }
        if (hit("config") || hit("system"))
            && let Some(level) = self.volume.update(state)
        {
            out.push(Update::Volume(level));
        }
        if (hit("config") || hit("devices"))
            && let Some(name) = self.phones.update(state)
        {
            out.push(Update::PhoneName(name));
        }
        if keys.is_none()
            && !std::mem::replace(&mut self.started, true)
            && std::env::var_os("LIVI_UI_PAGE").is_none()
        {
            let start = &state.system.start_page;
            let start = livi_ui_model::shell::start_path(&state.config, start);
            out.push(Update::Open(start.to_string()));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use livi_core_proto::config::ClockStyle;
    use serde_json::Value;

    use super::*;

    #[test]
    fn clock_style_changes_are_forwarded_without_restarting() {
        let mut follow = Follow::default();
        let keys = BTreeSet::from(["config".to_string()]);
        let mut state = State::default();
        state.config.clock_style = ClockStyle::Classic;
        let looks = |follow: &mut Follow, state: &State| {
            follow
                .changed(Some(&keys), state)
                .into_iter()
                .filter_map(|u| match u {
                    Update::Look(look) => Some(look.clock_style),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(looks(&mut follow, &state), vec![ClockStyle::Classic]);
        assert!(looks(&mut follow, &state).is_empty());
        state.config.clock_style = ClockStyle::Amber;
        assert_eq!(looks(&mut follow, &state), vec![ClockStyle::Amber]);
        state.config.clock_style = ClockStyle::Digital;
        assert_eq!(looks(&mut follow, &state), vec![ClockStyle::Digital]);
    }
    #[test]
    fn host_power_changes_are_forwarded_once() {
        let mut follow = Follow::default();
        let keys = BTreeSet::from(["system".to_string()]);
        let mut state = State::default();
        let powers = |follow: &mut Follow, state: &State| {
            follow
                .changed(Some(&keys), state)
                .into_iter()
                .filter_map(|u| match u {
                    Update::Power(power) => Some(power),
                    _ => None,
                })
                .collect::<Vec<_>>()
        };
        assert_eq!(powers(&mut follow, &state), vec![None]);
        assert!(powers(&mut follow, &state).is_empty());
        state.system.host_power = Some(HostPower::IgnitionOff {
            seconds_remaining: 9,
        });
        assert_eq!(powers(&mut follow, &state), vec![state.system.host_power]);
        state.system.host_power = Some(HostPower::Poweroff);
        assert_eq!(powers(&mut follow, &state), vec![Some(HostPower::Poweroff)]);
    }

    #[test]
    fn every_fixture_reads_into_the_typed_state() {
        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("fixtures");
        for entry in std::fs::read_dir(dir).unwrap() {
            let path = entry.unwrap().path();
            let partial: Value =
                serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
            let Value::Object(sections) = State::filled(partial) else {
                panic!("{} is not an object", path.display());
            };
            let mut state = State::default();
            for (section, value) in &sections {
                if let Err(e) = state.refresh(section, value) {
                    panic!("{} {section}: {e}", path.display());
                }
            }
        }
    }
}
