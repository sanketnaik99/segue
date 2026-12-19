#![cfg_attr(windows, windows_subsystem = "windows")]

#[cfg(any(windows, test))]
mod refresh;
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
}

#[cfg(windows)]
impl OverlayStyle {
    const ALL: [Self; 4] = [Self::Classic, Self::Compact, Self::Split, Self::Numeric];

    fn label(self) -> &'static str {
        match self {
            Self::Classic => "Classic",
            Self::Compact => "Compact",
            Self::Split => "Split",
            Self::Numeric => "Numeric",
        }
    }
}

#[cfg(windows)]
#[derive(Clone, Copy, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
#[serde(default)]
struct OverlaySettings {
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
fn sample() -> Result<(Playback, ConnectionState), String> {
    let playback = headset_switcher::read_playback(false).map_err(|e| e.to_string())?;
    Ok((playback, headset_switcher::read_xbox_receiver_connection()))
}
#[cfg(not(windows))]
fn sample() -> Result<(Playback, ConnectionState), String> {
    Err("Playback preview requires Windows.".into())
}

#[derive(Default)]
struct Preview {
    theme_error: Option<String>,
    theme_dropdown_open: bool,
    theme_focus: Option<gpui::FocusHandle>,
    #[cfg(windows)]
    overlay_style_open: bool,
    #[cfg(windows)]
    overlay_style_focus: Option<gpui::FocusHandle>,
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
    headset_controls: (Option<u8>, Option<bool>),
    selected: Selection,
    warning: Option<String>,
}
impl Preview {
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
        match self.refresh_schedule.take(now, self.busy, automatic) {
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
        if check_receiver && !self.checking_automatically {
            cx.notify();
        }
        let task = cx.background_spawn(async move {
            let mut snapshot = match display_link {
                #[cfg(windows)]
                Some(link) => headset_switcher::read_playback(false)
                    .map(|playback| (playback, link))
                    .map_err(|error| error.to_string()),
                _ => sample(),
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
            let controls = match snapshot.as_ref() {
                #[cfg(windows)]
                Ok((_, ConnectionState::Connected)) if check_receiver && refresh_controls => {
                    Some(headset_switcher::read_xbox_receiver_controls())
                }
                Ok((_, ConnectionState::Connected)) => None,
                _ => Some((None, None)),
            };
            #[cfg(not(windows))]
            let _ = refresh_controls;
            (snapshot, monitor, failure, controls)
        });
        cx.spawn(async move |this, cx| {
            let (snapshot, monitor, failure, controls) = task.await;
            let _ = this.update(cx, |this, cx| {
                let automatic = this.automatic();
                let mut changed = this.snapshot.as_ref() != Some(&snapshot);
                if let Some(controls) = controls {
                    changed |= this.headset_controls != controls;
                    this.headset_controls = controls;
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
        self.overlay_style_focus
            .get_or_insert_with(|| cx.focus_handle().tab_stop(true));
        #[cfg(windows)]
        self.overlay_adjustment_focus
            .get_or_insert_with(|| std::array::from_fn(|_| cx.focus_handle().tab_stop(true)));
        let data = self.snapshot.as_ref().and_then(|r| r.as_ref().ok());
        let setup = self.selected.iter().any(Option::is_none);
        let details = self.details || setup || data.is_none();
        let automatic = self.automatic();
        let actions = self.header_actions(window, details, !setup && data.is_some(), cx);
        let root = surface(div(), PINE)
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
        if !details && let Some((p, link)) = data {
            return root
                .children(
                    status_notice(p, *link, &self.selected, automatic)
                        .map(|notice| notice.render(cx)),
                )
                .child(self.studio(p, *link, window, cx))
                .into_any_element();
        }
        root.child(self.settings(window, cx)).into_any_element()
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
    let bounds = Bounds::centered(None, size(px(960.), px(640.)), cx);
    cx.open_window(
        WindowOptions {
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
                    cx.observe_window_activation(window, |_, window, cx| {
                        if window.is_window_active() {
                            sync_motion(cx);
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
    if setup_preview || std::env::args_os().any(|arg| arg == "--studio-preview") {
        let theme = std::env::args()
            .find_map(|arg| Theme::from_id(arg.strip_prefix("--theme=")?))
            .unwrap_or_default();
        gpui_platform::application()
            .with_assets(Assets)
            .with_quit_mode(QuitMode::LastWindowClosed)
            .run(move |cx| {
                theme.apply();
                let view = cx.new(|_| {
                    if setup_preview {
                        Preview::setup_preview()
                    } else {
                        Preview::studio_preview()
                    }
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
