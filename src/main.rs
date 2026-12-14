#![cfg_attr(windows, windows_subsystem = "windows")]

mod settings;
mod studio;
#[cfg(windows)]
mod tray;
#[cfg(not(windows))]
use gpui::TaskExt;
use gpui::{
    App, Bounds, Context, QuitMode, Window, WindowBounds, WindowOptions, div, prelude::*, px, rgb,
    size,
};
use headset_switcher::{ConnectionState, Playback, ROLES, Selection, TARGETS};
use std::{
    fs, io,
    path::{Path, PathBuf},
};
use studio::*;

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
    details: bool,
    panel: settings::Panel,
    picker: Option<settings::Picker>,
    picker_focus: Option<[gpui::FocusHandle; 3]>,
    draft: Option<Selection>,
    simulated: bool,
    startup: bool,
    startup_error: Option<String>,
    monitor: Option<headset_switcher::Monitor>,
    busy: bool,
    stop_pending: bool,
    timer: Option<gpui::Task<()>>,
    failure: Option<String>,
    snapshot: Option<Result<(Playback, ConnectionState), String>>,
    selected: Selection,
    warning: Option<String>,
}
impl Preview {
    // During an automatic poll the worker owns the monitor. Keep displaying
    // the last snapshot until a new result is available.
    fn automatic(&self) -> bool {
        self.monitor.is_some() || (self.busy && self.snapshot.is_some())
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
            self.timer = None;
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
        if !self.simulated {
            self.refresh(cx);
        }
        cx.notify();
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.busy || self.simulated {
            return;
        }
        self.timer = None;
        self.picker = None;
        self.busy = true;
        let selected = self.selected.clone();
        let mut monitor = self.monitor.take();
        let automatic = monitor.is_some();
        if !automatic {
            self.snapshot = None;
            cx.notify();
        }
        let task = cx.background_spawn(async move {
            let mut snapshot = sample();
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
            (snapshot, monitor, failure)
        });
        cx.spawn(async move |this, cx| {
            let (snapshot, mut monitor, failure) = task.await;
            let _ = this.update(cx, |this, cx| {
                if std::mem::take(&mut this.stop_pending) {
                    monitor = None;
                }
                let changed = this.snapshot.as_ref() != Some(&snapshot)
                    || this.failure != failure
                    || this.automatic() != monitor.is_some();
                this.busy = false;
                this.monitor = monitor;
                this.failure = failure;
                this.snapshot = Some(snapshot);
                if this.monitor.is_some() {
                    this.timer = Some(cx.spawn(async move |view, cx| {
                        cx.background_executor()
                            .timer(std::time::Duration::from_secs(3))
                            .await;
                        let _ = view.update(cx, |view, cx| view.refresh(cx));
                    }));
                }
                if changed {
                    cx.notify();
                }
            });
        })
        .detach();
    }
}
fn button(id: &'static str, label: &'static str) -> gpui::Stateful<gpui::Div> {
    div()
        .id(id)
        .role(gpui::Role::Button)
        .aria_label(label)
        .tab_index(0)
        .border_1()
        .border_color(gpui::transparent_black())
        .focus_visible(|s| s.border_color(rgb(DUST)))
        .cursor_pointer()
        .rounded_md()
        .px_4()
        .py_2()
        .bg(rgb(HUNTER))
        .hover(|s| s.border_color(rgb(SAGE)).opacity(0.92))
        .active(|s| s.opacity(0.76))
        .child(label)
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
        let data = self.snapshot.as_ref().and_then(|r| r.as_ref().ok());
        let setup = self.selected.iter().any(Option::is_none);
        let details = self.details || setup || data.is_none();
        let automatic = self.automatic();
        let actions = self.header_actions(window, details, !setup && data.is_some(), cx);
        let root = div()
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
            .bg(rgb(PINE))
            .text_color(rgb(DUST))
            .text_sm()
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
        gpui_platform::application()
            .with_assets(Assets)
            .with_quit_mode(QuitMode::LastWindowClosed)
            .run(move |cx| {
                let view = cx.new(|_| {
                    if setup_preview {
                        Preview::setup_preview()
                    } else {
                        Preview::studio_preview()
                    }
                });
                cx.spawn(async move |cx| {
                    let task = cx.update(|cx| open_settings(cx, view));
                    if task.await.is_err() {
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
