#![cfg_attr(windows, windows_subsystem = "windows")]

mod appearance;
#[cfg(any(windows, test))]
mod refresh;
use appearance::{Appearance, Finish};
mod settings;
mod studio;
#[cfg(windows)]
mod tray;
#[cfg(not(windows))]
use gpui::TaskExt;
use gpui::{
    App, Bounds, Context, QuitMode, Window, WindowBounds, WindowOptions, div, prelude::*, px, size,
};
use headset_switcher::{ConnectionState, Playback, ROLES, Selection, TARGETS};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use studio::{style::*, *};

fn settings_path() -> io::Result<PathBuf> {
    let dir = std::env::var_os("LOCALAPPDATA")
        .ok_or_else(|| io::Error::other("LOCALAPPDATA unavailable"))?;
    Ok(PathBuf::from(dir)
        .join("Headset Switcher")
        .join("outputs.json"))
}
fn load(path: &Path) -> io::Result<Selection> {
    match fs::read(path) {
        Ok(bytes) => Ok(serde_json::from_slice(&bytes)?),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Default::default()),
        Err(e) => Err(e),
    }
}
fn save(path: &Path, selected: &Selection) -> io::Result<()> {
    fs::create_dir_all(path.parent().unwrap())?;
    fs::write(path, serde_json::to_vec(selected)?)
}

fn theme_path() -> io::Result<PathBuf> {
    Ok(settings_path()?.with_file_name("theme.txt"))
}

fn load_theme() -> io::Result<Theme> {
    match fs::read_to_string(theme_path()?) {
        Ok(value) => Ok(Theme::from_id(value.trim()).unwrap_or_default()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(Theme::default()),
        Err(e) => Err(e),
    }
}

#[cfg(windows)]
fn overlay_settings_path() -> io::Result<PathBuf> {
    Ok(settings_path()?.with_file_name("overlay.json"))
}

#[cfg(windows)]
#[derive(Clone, Copy, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum OverlayCorner {
    TopLeft,
    TopRight,
    BottomLeft,
    #[default]
    BottomRight,
}

#[cfg(windows)]
impl OverlayCorner {
    fn far_edges(self) -> [bool; 2] {
        [
            matches!(self, Self::TopRight | Self::BottomRight),
            matches!(self, Self::BottomLeft | Self::BottomRight),
        ]
    }
}

#[cfg(windows)]
#[derive(Clone, Copy, Default, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(rename_all = "snake_case")]
enum OverlayStyle {
    #[default]
    Classic,
    Compact,
    Split,
    Numeric,
    Glass,
}

#[cfg(windows)]
impl OverlayStyle {
    const ALL: [Self; 5] = [
        Self::Classic,
        Self::Compact,
        Self::Split,
        Self::Numeric,
        Self::Glass,
    ];

    fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Compact => "Compact",
            Self::Split => "Split",
            Self::Numeric => "Numeric",
            Self::Glass => "Glass",
        }
    }
}

#[cfg(windows)]
#[derive(Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(default)]
struct OverlaySettings {
    battery_alerts: bool,
    battery_on_connect: bool,
    enabled: bool,
    style: OverlayStyle,
    corner: OverlayCorner,
    offsets: [u16; 2],
    opacity: u16,
}

#[cfg(windows)]
impl Default for OverlaySettings {
    fn default() -> Self {
        Self {
            enabled: false,
            battery_alerts: true,
            battery_on_connect: false,
            style: OverlayStyle::default(),
            corner: OverlayCorner::default(),
            offsets: [12, 12],
            opacity: 48,
        }
    }
}

#[cfg(windows)]
impl OverlaySettings {
    const MAX_OFFSET: u16 = 4096;
    const MIN_OPACITY: u16 = 20;
    const MAX_OPACITY: u16 = 100;

    fn adjustment(&mut self, index: usize) -> (&mut u16, std::ops::RangeInclusive<u16>) {
        if index < 2 {
            (&mut self.offsets[index], 0..=Self::MAX_OFFSET)
        } else {
            (&mut self.opacity, Self::MIN_OPACITY..=Self::MAX_OPACITY)
        }
    }
}

#[cfg(windows)]
fn parse_overlay(bytes: &[u8]) -> io::Result<OverlaySettings> {
    #[derive(serde::Deserialize)]
    #[serde(untagged)]
    enum Saved {
        Current(OverlaySettings),
        Legacy(bool),
    }

    let mut settings = match serde_json::from_slice(bytes)? {
        Saved::Current(settings) => settings,
        Saved::Legacy(enabled) => OverlaySettings {
            enabled,
            ..OverlaySettings::default()
        },
    };
    settings.offsets = settings
        .offsets
        .map(|offset| offset.min(OverlaySettings::MAX_OFFSET));
    settings.opacity = settings
        .opacity
        .clamp(OverlaySettings::MIN_OPACITY, OverlaySettings::MAX_OPACITY);
    Ok(settings)
}

#[cfg(windows)]
fn load_overlay() -> io::Result<OverlaySettings> {
    match fs::read(overlay_settings_path()?) {
        Ok(bytes) => parse_overlay(&bytes),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(OverlaySettings::default()),
        Err(e) => Err(e),
    }
}

#[cfg(windows)]
fn sample(battery: &mut Option<u8>) -> Result<(Playback, ConnectionState), String> {
    let playback = headset_switcher::read_playback(false).map_err(|e| e.to_string())?;
    let (link, level) = headset_switcher::read_xbox_receiver_status();
    *battery = level;
    Ok((playback, link))
}
#[cfg(not(windows))]
fn sample(battery: &mut Option<u8>) -> Result<(Playback, ConnectionState), String> {
    let _ = battery;
    Err("Playback preview requires Windows.".into())
}

#[derive(Default)]
struct Preview {
    appearance: Appearance,
    appearance_error: Option<String>,
    transparency: bool,
    theme_error: Option<String>,
    theme_dropdown_open: bool,
    theme_focus: Option<gpui::FocusHandle>,
    #[cfg(windows)]
    overlay_adjustment_focus: Option<[gpui::FocusHandle; 3]>,
    #[cfg(windows)]
    overlay_adjustment_edit: Option<(usize, String)>,
    details: bool,
    panel: settings::Panel,
    picker: Option<settings::Picker>,
    picker_focus: Option<[gpui::FocusHandle; 3]>,
    draft: Option<Selection>,
    simulated: bool,
    startup: bool,
    startup_error: Option<String>,
    #[cfg(windows)]
    overlay: OverlaySettings,
    #[cfg(windows)]
    overlay_sample: tray::Sample,
    #[cfg(windows)]
    overlay_sample_step: Option<u8>,
    #[cfg(windows)]
    overlay_drag: Option<tray::PlacementDrag>,
    #[cfg(windows)]
    overlay_error: Option<String>,
    #[cfg(windows)]
    overlay_preview_until: Option<std::time::Instant>,
    monitor: Option<headset_switcher::Monitor>,
    busy: bool,
    checking_automatically: bool,
    stop_pending: bool,
    #[cfg(windows)]
    refresh_schedule: refresh::Schedule,
    failure: Option<String>,
    snapshot: Option<Result<(Playback, ConnectionState), String>>,
    battery: Option<u8>,
    charging: Option<bool>,
    headset_controls: (Option<u8>, Option<bool>),
    capture_mic: Option<headset_switcher::CaptureMicStatus>,
    capture_mic_busy: bool,
    capture_mic_error: Option<String>,
    thx_status: Option<headset_switcher::ThxStatus>,
    headset_info: headset_switcher::HeadsetInfo,
    headset_write_busy: bool,
    headset_write_error: Option<String>,
    eq_mic: bool,
    eq_comparisons: [settings::Comparison; 2],
    mic_eq_band: usize,
    mic_eq_draft: Option<[i8; headset_switcher::EQ_BAND_COUNT]>,
    speaker_eq_band: usize,
    speaker_eq_draft: Option<[i8; headset_switcher::EQ_BAND_COUNT]>,
    eq_drag: Option<(bool, usize)>,
    mic_eq_bounds: Option<gpui::Bounds<gpui::Pixels>>,
    speaker_eq_bounds: Option<gpui::Bounds<gpui::Pixels>>,
    selected: Selection,
    warning: Option<String>,
}
impl Preview {
    #[cfg(windows)]
    fn sample_balance(&self) -> u8 {
        self.overlay_sample_step.unwrap_or(8)
    }

    fn set_theme(&mut self, theme: Theme, cx: &mut Context<Self>) {
        let save = || {
            let path = theme_path()?;
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, theme.id())
        };
        match if self.simulated { Ok(()) } else { save() } {
            Ok(()) => {
                theme.apply();
                self.theme_error = None;
                cx.refresh_windows();
            }
            Err(e) => self.theme_error = Some(format!("Could not save theme. {e}")),
        }
        cx.notify();
    }

    #[cfg(windows)]
    fn set_overlay(&mut self, settings: OverlaySettings, cx: &mut Context<Self>) {
        let save = || {
            let path = overlay_settings_path()?;
            fs::create_dir_all(path.parent().unwrap())?;
            fs::write(path, serde_json::to_vec(&settings)?)
        };
        match if self.simulated { Ok(()) } else { save() } {
            Ok(()) => {
                self.overlay = settings;
                self.overlay_error = None;
            }
            Err(e) => self.overlay_error = Some(format!("Could not save overlay setting. {e}")),
        }
        cx.notify();
    }

    // During an automatic poll the worker owns the monitor. Keep displaying
    // the last snapshot until a new result is available.
    fn automatic(&self) -> bool {
        self.monitor.is_some() || self.checking_automatically
    }

    #[cfg(windows)]
    fn toggle_startup(&mut self, cx: &mut Context<Self>) {
        if self.simulated {
            self.startup = !self.startup;
            cx.notify();
            return;
        }
        match headset_switcher::desktop::set_startup(!self.startup) {
            Ok(()) => {
                self.startup = !self.startup;
                self.startup_error = None;
            }
            Err(e) => self.startup_error = Some(format!("Could not update sign-in setting. {e}")),
        }
        cx.notify();
    }

    #[cfg(windows)]
    fn adjust_capture_mic_volume(&mut self, delta: i8, cx: &mut Context<Self>) {
        let Some(mic) = self.capture_mic.clone() else {
            return;
        };
        let next = (i16::from(mic.volume) + i16::from(delta)).clamp(0, 100) as u8;
        if next == mic.volume || self.capture_mic_busy {
            return;
        }
        if self.simulated {
            self.capture_mic = Some(headset_switcher::CaptureMicStatus {
                volume: next,
                ..mic
            });
            self.capture_mic_error = None;
            cx.notify();
            return;
        }
        self.capture_mic_busy = true;
        self.capture_mic_error = None;
        cx.notify();
        let name = mic.name;
        let task = cx.background_spawn(async move {
            headset_switcher::set_capture_mic_volume(&name, next).map_err(|e| e.to_string())
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.capture_mic_busy = false;
                match result {
                    Ok(updated) => {
                        this.capture_mic = Some(updated);
                        this.capture_mic_error = None;
                    }
                    Err(e) => {
                        this.capture_mic_error = Some(format!("Could not update mic volume. {e}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    #[cfg(windows)]
    fn apply_headset_setting(
        &mut self,
        setting: headset_switcher::HeadsetSettingWrite,
        cx: &mut Context<Self>,
    ) {
        use headset_switcher::HeadsetSettingWrite;
        if self.headset_write_busy {
            return;
        }
        if self.simulated {
            match setting {
                HeadsetSettingWrite::Sidetone(level) => self.headset_info.sidetone = Some(level),
                HeadsetSettingWrite::MicPresetEq(preset) => {
                    self.eq_comparisons[1] = Default::default();
                    self.headset_info.mic_preset_eq = Some(preset);
                    self.mic_eq_draft = None;
                }
                HeadsetSettingWrite::MicCustomEq(bands) => {
                    self.headset_info.mic_custom_eq = Some(bands);
                    self.mic_eq_draft = None;
                }
                HeadsetSettingWrite::SpeakerEqSlot {
                    slot,
                    bands,
                    custom,
                } => {
                    if !custom || !slot.active {
                        self.eq_comparisons[0] = Default::default();
                    }
                    for entry in &mut self.headset_info.speaker_eq_slots {
                        entry.active = entry.index == slot.index;
                        if entry.index == slot.index {
                            entry.bands = Some(bands);
                            entry.custom = custom;
                        }
                    }
                    self.speaker_eq_draft = None;
                }
                HeadsetSettingWrite::Anc(state) => self.headset_info.anc = Some(state),
                HeadsetSettingWrite::AutoPowerOff(minutes) => {
                    self.headset_info.auto_power_off_minutes = Some(minutes);
                }
                HeadsetSettingWrite::HyperSpeed(mode) => {
                    self.headset_info.hyperspeed_mode = Some(mode);
                }
                HeadsetSettingWrite::LedStatus(status) => {
                    self.headset_info.led_status = Some(status);
                }
                HeadsetSettingWrite::RollerFunction(function) => {
                    self.headset_info.roller_function = Some(function);
                }
                HeadsetSettingWrite::BtCallAction(action) => {
                    self.headset_info.bt_call_action = Some(action);
                }
            }
            self.headset_write_error = None;
            cx.notify();
            return;
        }
        let switched_preset = match &setting {
            HeadsetSettingWrite::MicPresetEq(_) => Some(1),
            HeadsetSettingWrite::SpeakerEqSlot { custom, slot, .. } if !custom || !slot.active => {
                Some(0)
            }
            _ => None,
        };
        self.headset_write_busy = true;
        self.headset_write_error = None;
        cx.notify();
        let task =
            cx.background_spawn(
                async move { headset_switcher::write_xbox_receiver_setting(setting) },
            );
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.headset_write_busy = false;
                match result {
                    Ok(readback) => {
                        if let Some(idx) = switched_preset {
                            this.eq_comparisons[idx] = Default::default();
                        }
                        if let Some(v) = readback.sidetone {
                            this.headset_info.sidetone = Some(v);
                        }
                        if let Some(v) = readback.mic_preset_eq {
                            this.headset_info.mic_preset_eq = Some(v);
                            this.mic_eq_draft = None;
                        }
                        if let Some(v) = readback.mic_custom_eq {
                            this.headset_info.mic_custom_eq = Some(v);
                            this.mic_eq_draft = None;
                        }
                        if !readback.speaker_eq_slots.is_empty() {
                            this.headset_info.speaker_eq_slots = readback.speaker_eq_slots;
                            this.speaker_eq_draft = None;
                        }
                        if let Some(v) = readback.anc {
                            this.headset_info.anc = Some(v);
                        }
                        if let Some(v) = readback.auto_power_off_minutes {
                            this.headset_info.auto_power_off_minutes = Some(v);
                        }
                        if let Some(v) = readback.hyperspeed_mode {
                            this.headset_info.hyperspeed_mode = Some(v);
                        }
                        if let Some(v) = readback.led_status {
                            this.headset_info.led_status = Some(v);
                        }
                        if let Some(v) = readback.roller_function {
                            this.headset_info.roller_function = Some(v);
                        }
                        if let Some(v) = readback.bt_call_action {
                            this.headset_info.bt_call_action = Some(v);
                        }
                        this.headset_write_error = None;
                    }
                    Err(e) => {
                        this.headset_write_error = Some(format!("Could not write setting. {e}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    #[cfg(windows)]
    fn toggle_capture_mic_mute(&mut self, cx: &mut Context<Self>) {
        let Some(mic) = self.capture_mic.clone() else {
            return;
        };
        if self.capture_mic_busy {
            return;
        }
        let next = !mic.muted;
        if self.simulated {
            self.capture_mic = Some(headset_switcher::CaptureMicStatus { muted: next, ..mic });
            self.capture_mic_error = None;
            cx.notify();
            return;
        }
        self.capture_mic_busy = true;
        self.capture_mic_error = None;
        cx.notify();
        let name = mic.name;
        let task = cx.background_spawn(async move {
            headset_switcher::set_capture_mic_mute(&name, next).map_err(|e| e.to_string())
        });
        cx.spawn(async move |this, cx| {
            let result = task.await;
            let _ = this.update(cx, |this, cx| {
                this.capture_mic_busy = false;
                match result {
                    Ok(updated) => {
                        this.capture_mic = Some(updated);
                        this.capture_mic_error = None;
                    }
                    Err(e) => {
                        this.capture_mic_error = Some(format!("Could not update mic mute. {e}"));
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn toggle(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        if self.monitor.take().is_some() {
            cx.notify();
            return;
        }
        let ready = self
            .snapshot
            .as_ref()
            .and_then(|s| s.as_ref().ok())
            .is_some_and(|(p, _)| {
                [ConnectionState::Connected, ConnectionState::Disconnected]
                    .into_iter()
                    .all(|link| p.preview(link, &self.selected).is_ok())
            });
        if !ready {
            self.failure =
                Some("Choose three distinct active outputs before enabling switching.".into());
            cx.notify();
            return;
        }
        self.details = false;
        self.monitor = Some(Default::default());
        if self.simulated {
            self.update_simulated_playback();
        } else {
            self.refresh(cx);
        }
        cx.notify();
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        self.read_devices(None, true, cx);
    }

    #[cfg(windows)]
    fn refresh_notifications(
        &mut self,
        changes: headset_switcher::notifications::Changes,
        battery_visible: bool,
        cx: &mut Context<Self>,
    ) {
        use refresh::Refresh;
        let now = std::time::Instant::now();
        let automatic = self.automatic();
        if changes.resumed || (changes.topology && !automatic) {
            self.refresh_schedule.request(now, Refresh::Receiver);
        } else if changes.playback {
            self.refresh_schedule.request(now, Refresh::Playback);
        }
        match self
            .refresh_schedule
            .take(now, self.busy, automatic || battery_visible)
        {
            Some(Refresh::Receiver) => self.read_devices(None, false, cx),
            Some(Refresh::Playback) => {
                let link = self
                    .snapshot
                    .as_ref()
                    .and_then(|r| r.as_ref().ok())
                    .map_or(ConnectionState::Unknown, |(_, link)| *link);
                self.read_devices(Some(link), false, cx);
            }
            None => {}
        }
    }

    // A cached link is for display only. Routing runs with a fresh receiver sample.
    fn read_devices(
        &mut self,
        display_link: Option<ConnectionState>,
        refresh_controls: bool,
        cx: &mut Context<Self>,
    ) {
        if self.busy || self.simulated {
            return;
        }
        let check_receiver = display_link.is_none();
        let was_connected = self
            .snapshot
            .as_ref()
            .and_then(|result| result.as_ref().ok())
            .is_some_and(|(_, link)| *link == ConnectionState::Connected);
        let refresh_controls = refresh_controls || !was_connected;
        self.busy = true;
        let selected = self.selected.clone();
        let mut monitor = if check_receiver {
            self.monitor.take()
        } else {
            None
        };
        self.checking_automatically = monitor.is_some();
        if check_receiver && refresh_controls && !self.checking_automatically {
            cx.notify();
        }
        let task = cx.background_spawn(async move {
            let mut battery = None;
            let mut snapshot = match display_link {
                #[cfg(windows)]
                Some(link) => headset_switcher::read_playback(false)
                    .map(|playback| (playback, link))
                    .map_err(|error| error.to_string()),
                _ => sample(&mut battery),
            };
            let mut failure = None;
            #[cfg(windows)]
            if let (Some(state), Ok((p, link))) = (&mut monitor, &mut snapshot)
                && let Some(changes) = state.observe(p, *link, &selected)
            {
                match headset_switcher::apply_changes(p, &changes) {
                    Ok(actual) => *p = actual,
                    Err(e) => {
                        failure = Some(format!("Automatic switching stopped. {e}"));
                        monitor = None;
                        let current_link = *link;
                        snapshot = headset_switcher::read_playback(false)
                            .map(|actual| (actual, current_link))
                            .map_err(|e| e.to_string());
                    }
                }
            }
            // A failed charging read must never change link state or delay routing.
            #[cfg(windows)]
            let charging = battery.and_then(|_| headset_switcher::read_xbox_receiver_charging());
            #[cfg(not(windows))]
            let charging = None;
            let controls = match snapshot.as_ref() {
                #[cfg(windows)]
                Ok((_, ConnectionState::Connected)) if check_receiver && refresh_controls => {
                    Some(headset_switcher::read_xbox_receiver_controls())
                }
                Ok((_, ConnectionState::Connected)) => None,
                _ => Some((None, None)),
            };
            #[cfg(windows)]
            let extra_details = if check_receiver && refresh_controls {
                let capture_mic = headset_switcher::read_endpoint_controls()
                    .ok()
                    .and_then(|eps| {
                        headset_switcher::select_wireless_capture_mic(eps.into_iter().filter_map(
                            |ep| {
                                if !ep.capture {
                                    return None;
                                }
                                let controls = ep.controls.ok()?;
                                Some(headset_switcher::CaptureMicStatus {
                                    name: ep.name,
                                    volume: (controls.volume.clamp(0.0, 1.0) * 100.0).round() as u8,
                                    muted: controls.muted,
                                })
                            },
                        ))
                    });
                let thx = headset_switcher::read_thx_status();
                let info = match snapshot.as_ref() {
                    Ok((_, ConnectionState::Connected)) => {
                        headset_switcher::read_xbox_receiver_headset_info()
                    }
                    _ => headset_switcher::HeadsetInfo::default(),
                };
                Some((capture_mic, thx, info))
            } else {
                None
            };
            #[cfg(not(windows))]
            let extra_details: Option<(
                Option<headset_switcher::CaptureMicStatus>,
                headset_switcher::ThxStatus,
                headset_switcher::HeadsetInfo,
            )> = None;
            #[cfg(not(windows))]
            let _ = refresh_controls;
            (
                snapshot,
                monitor,
                failure,
                controls,
                extra_details,
                battery,
                charging,
            )
        });
        cx.spawn(async move |this, cx| {
            let (snapshot, monitor, failure, controls, extra_details, battery, charging) =
                task.await;
            let _ = this.update(cx, |this, cx| {
                let automatic = this.automatic();
                let mut changed = this.snapshot.as_ref() != Some(&snapshot);
                let level = if !matches!(snapshot, Ok((_, ConnectionState::Connected))) {
                    None
                } else if check_receiver {
                    battery
                } else {
                    this.battery
                };
                let charging = level.and(if check_receiver {
                    charging
                } else {
                    this.charging
                });
                changed |= this.battery != level || this.charging != charging;
                this.charging = charging;
                this.battery = level;
                if let Some(controls) = controls {
                    changed |= this.headset_controls != controls;
                    this.headset_controls = controls;
                }
                if let Some((capture_mic, thx, info)) = extra_details {
                    changed |= this.capture_mic != capture_mic
                        || this.thx_status.as_ref() != Some(&thx)
                        || this.headset_info != info;
                    this.capture_mic = capture_mic;
                    this.thx_status = Some(thx);
                    this.headset_info = info;
                } else if !matches!(snapshot.as_ref(), Ok((_, ConnectionState::Connected)))
                    && this.headset_info != headset_switcher::HeadsetInfo::default()
                {
                    this.headset_info = headset_switcher::HeadsetInfo::default();
                    changed = true;
                }
                this.busy = false;
                this.checking_automatically = false;
                if check_receiver {
                    #[cfg(windows)]
                    this.refresh_schedule
                        .receiver_finished(std::time::Instant::now());
                    this.monitor = monitor;
                    changed |= this.failure != failure || !automatic;
                    this.failure = failure;
                } else if let (Some(monitor), Ok((playback, _))) = (&mut this.monitor, &snapshot) {
                    monitor.note_missing_outputs(playback);
                }
                if std::mem::take(&mut this.stop_pending) {
                    this.monitor = None;
                }
                let previous = this
                    .snapshot
                    .as_ref()
                    .and_then(|r| r.as_ref().ok())
                    .map(|(p, _)| p);
                let current = snapshot.as_ref().ok().map(|(p, _)| p);
                if previous != current {
                    this.picker = None;
                }
                this.snapshot = Some(snapshot);
                if changed || automatic != this.automatic() {
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
impl Render for Preview {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let focus = window
            .use_state(cx, |_, cx| cx.focus_handle())
            .read(cx)
            .clone();
        if window.focused(cx).is_none() {
            window.focus(&focus, cx);
        }
        self.picker_focus
            .get_or_insert_with(|| std::array::from_fn(|_| cx.focus_handle().tab_stop(true)));
        self.theme_focus
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        #[cfg(windows)]
        self.overlay_adjustment_focus
            .get_or_insert_with(|| std::array::from_fn(|_| cx.focus_handle().tab_stop(true)));
        let data = self.snapshot.as_ref().and_then(|r| r.as_ref().ok());
        let setup = self.selected.iter().any(Option::is_none);
        let details = self.details || setup || data.is_none();
        let automatic = self.automatic();
        let actions = self.header_actions(window, details, !setup && data.is_some(), cx);
        let root = surface(div(), DEEP)
            .bg(rgb(DEEP).alpha(self.finish().alpha()))
            .track_focus(&focus)
            .capture_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                if let Some(picker) = &this.picker
                    && picker.navigate(event, window, cx)
                {
                    cx.stop_propagation();
                }
            }))
            .on_key_down(cx.listener(|this, event: &gpui::KeyDownEvent, window, cx| {
                match event.keystroke.key.as_str() {
                    "tab" if event.keystroke.modifiers.shift => window.focus_prev(cx),
                    "tab" => window.focus_next(cx),
                    "escape" if this.picker.is_some() => this.close_picker(window, cx),
                    _ => return,
                }
                cx.stop_propagation();
            }))
            .size_full()
            .flex()
            .flex_col()
            .child(title_bar(window, actions))
            .children(
                self.failure
                    .iter()
                    .chain(&self.warning)
                    .map(|w| div().px_5().py_2().child(w.clone())),
            );
        let shell = div().flex().flex_1().min_h_0().child(self.sidebar(
            details,
            !setup && data.is_some(),
            cx,
        ));
        if !details && let Some((p, link)) = data {
            return root
                .child(
                    shell.child(
                        div()
                            .bg(self.finish().workspace())
                            .flex()
                            .flex_col()
                            .flex_1()
                            .min_w_0()
                            .children(
                                status_notice(p, *link, &self.selected, automatic)
                                    .map(|notice| notice.render(cx)),
                            )
                            .child(self.studio(p, *link, window, cx)),
                    ),
                )
                .into_any_element();
        }
        root.child(shell.child(self.settings(window, cx)))
            .into_any_element()
    }
}

#[cfg(windows)]
fn sync_motion(cx: &mut App) {
    if let Ok(reduced) = headset_switcher::desktop::reduced_motion() {
        cx.set_reduce_motion(reduced);
    }
}

fn open_settings(
    cx: &mut App,
    view: gpui::Entity<Preview>,
) -> gpui::Task<gpui::Result<gpui::WindowHandle<Preview>>> {
    #[cfg(windows)]
    view.update(cx, |state, _| {
        state.transparency = headset_switcher::desktop::transparency_enabled()
    });
    let window_background = view.read(cx).finish().background();
    let bounds = Bounds::centered(None, size(px(1000.), px(690.)), cx);
    cx.open_window(
        WindowOptions {
            window_background,
            window_min_size: Some(size(px(700.), px(500.))),
            titlebar: Some(gpui::TitlebarOptions {
                title: Some("Segue".into()),
                appears_transparent: cfg!(windows),
                ..Default::default()
            }),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        move |window, cx| {
            #[cfg(windows)]
            {
                sync_motion(cx);
                view.update(cx, |_, cx| {
                    cx.observe_window_activation(window, |state, window, cx| {
                        if window.is_window_active() {
                            sync_motion(cx);
                            let enabled = headset_switcher::desktop::transparency_enabled();
                            if enabled != state.transparency {
                                state.transparency = enabled;
                                window.set_background_appearance(state.finish().background());
                                cx.notify();
                            }
                        }
                    })
                    .detach();
                });
            }
            view
        },
    )
}

fn main() {
    #[cfg(windows)]
    if std::env::args_os().any(|arg| arg == "--tray-preview") {
        gpui_platform::application()
            .with_assets(Assets)
            .with_quit_mode(QuitMode::Explicit)
            .run(|cx| {
                let Ok(tray) = tray::create() else {
                    cx.quit();
                    return;
                };
                let view = cx.new(|_| Preview::studio_preview());
                tray::run(cx, view, None, tray, false);
            });
        return;
    }
    let setup_preview = std::env::args_os().any(|arg| arg == "--setup-preview");
    let mic_preview = std::env::args_os().any(|arg| arg == "--mic-preview");
    let headset_preview = std::env::args_os().any(|arg| arg == "--headset-preview");
    let thx_absent = std::env::args_os().any(|arg| arg == "--thx-absent");
    if setup_preview
        || mic_preview
        || headset_preview
        || std::env::args_os().any(|arg| arg == "--studio-preview")
    {
        let theme = std::env::args()
            .find_map(|arg| Theme::from_id(arg.strip_prefix("--theme=")?))
            .unwrap_or_default();
        gpui_platform::application()
            .with_assets(Assets)
            .with_quit_mode(QuitMode::LastWindowClosed)
            .run(move |cx| {
                theme.apply();
                let view = cx.new(|_| {
                    let mut preview = if setup_preview {
                        Preview::setup_preview()
                    } else {
                        Preview::studio_preview()
                    };
                    if thx_absent {
                        preview.apply_synthetic_device_details(true);
                    }
                    if mic_preview {
                        preview.open_panel(settings::Panel::Microphone);
                    } else if headset_preview {
                        preview.open_panel(settings::Panel::Headset);
                    }
                    preview
                });
                cx.spawn(async move |cx| {
                    let task = cx.update(|cx| open_settings(cx, view.clone()));
                    if task.await.is_ok() {
                        #[cfg(windows)]
                        tray::run_overlay_preview(cx, &view).await;
                    } else {
                        cx.update(|cx| cx.quit());
                    }
                })
                .detach();
            });
        return;
    }
    #[cfg(windows)]
    let quiet = std::env::args_os().any(|arg| arg == "--startup");
    #[cfg(windows)]
    let Ok(Some(instance)) = headset_switcher::desktop::Instance::acquire(quiet) else {
        return;
    };
    #[cfg(windows)]
    let mode = QuitMode::Explicit;
    #[cfg(not(windows))]
    let mode = QuitMode::LastWindowClosed;
    gpui_platform::application()
        .with_assets(Assets)
        .with_quit_mode(mode)
        .run(move |cx: &mut App| {
            #[cfg(windows)]
            let Ok(tray) = tray::create() else {
                cx.quit();
                return;
            };
            let view = cx.new(|cx| {
                let mut preview = Preview::default();
                match Appearance::load() {
                    Ok(appearance) => preview.appearance = appearance,
                    Err(e) => {
                        preview.appearance_error =
                            Some(format!("Could not restore appearance. {e}"))
                    }
                }
                match load_theme() {
                    Ok(theme) => theme.apply(),
                    Err(e) => preview.theme_error = Some(format!("Could not restore theme. {e}")),
                }
                match settings_path().and_then(|path| load(&path)) {
                    Ok(selected) => preview.selected = selected,
                    Err(e) => preview.warning = Some(format!("Could not restore selections. {e}")),
                }
                #[cfg(windows)]
                {
                    match headset_switcher::desktop::startup_enabled() {
                        Ok(enabled) => preview.startup = enabled,
                        Err(e) => {
                            preview.startup_error =
                                Some(format!("Could not read sign-in setting. {e}"))
                        }
                    }
                    match load_overlay() {
                        Ok(settings) => preview.overlay = settings,
                        Err(e) => {
                            preview.overlay_error =
                                Some(format!("Could not read overlay setting. {e}"));
                        }
                    }
                    if quiet && preview.startup && preview.selected.iter().all(Option::is_some) {
                        preview.monitor = Some(Default::default());
                    }
                }
                preview.refresh(cx);
                preview
            });
            #[cfg(windows)]
            tray::run(cx, view, Some(instance), tray, quiet);
            #[cfg(not(windows))]
            open_settings(cx, view).detach_and_log_err(cx);
        });
}
#[test]
#[cfg(windows)]
fn overlay_settings_accept_legacy_flags_and_round_trip_appearance() {
    let defaults = OverlaySettings::default();
    assert!(parse_overlay(b"false").unwrap() == defaults);
    assert!(
        parse_overlay(b"true").unwrap()
            == OverlaySettings {
                enabled: true,
                ..defaults
            }
    );
    assert!(
        parse_overlay(br#"{"enabled":true,"opacity":72}"#).unwrap()
            == OverlaySettings {
                enabled: true,
                opacity: 72,
                ..defaults
            }
    );
    for style in OverlayStyle::ALL {
        let saved = OverlaySettings {
            enabled: true,
            style,
            corner: OverlayCorner::TopLeft,
            offsets: [27, 63],
            opacity: 72,
            battery_alerts: false,
            battery_on_connect: true,
        };
        assert!(parse_overlay(&serde_json::to_vec(&saved).unwrap()).unwrap() == saved);
    }
}

#[test]
fn restores_saved_choices_and_detects_missing_outputs() {
    let dir = std::env::temp_dir().join(format!("headset-switcher-test-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let path = dir.join("outputs.json");
    assert_eq!(load(&path).unwrap(), Selection::default());
    let selected = [Some("game".into()), None, Some("desk".into())];
    save(&path, &selected).unwrap();
    let restored = load(&path).unwrap();
    assert_eq!(restored, selected);
    assert!(
        Playback::default()
            .preview(ConnectionState::Disconnected, &restored)
            .is_err()
    );
    fs::remove_file(path).unwrap();
    fs::remove_dir(dir).unwrap();
}
