#![cfg_attr(windows, windows_subsystem = "windows")]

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
    startup: bool,
    startup_error: Option<String>,
    monitor: Option<headset_switcher::Monitor>,
    busy: bool,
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
        self.monitor = Some(Default::default());
        self.refresh(cx);
        cx.notify();
    }
    fn refresh(&mut self, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.timer = None;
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
            let (snapshot, monitor, failure) = task.await;
            let _ = this.update(cx, |this, cx| {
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
    fn choose(&mut self, index: usize, id: String, cx: &mut Context<Self>) {
        if self.busy || self.monitor.is_some() {
            return;
        }
        self.failure = None;
        let slot = &mut self.selected[index];
        *slot = if slot.as_ref() == Some(&id) {
            None
        } else {
            Some(id)
        };
        self.warning = settings_path()
            .and_then(|path| save(&path, &self.selected))
            .err()
            .map(|e| format!("Could not save selections. {e}"));
        cx.notify();
    }
}

fn cell(text: impl Into<String>) -> gpui::Div {
    div().flex_1().min_w_0().child(text.into())
}
impl Render for Preview {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (action, description) = if self.busy && !self.automatic() {
            ("Checking...", "Reading devices and wireless status...")
        } else if self.automatic() {
            (
                "Stop automatic switching",
                "Checking every 3 seconds. Stop automatic switching to edit assignments.",
            )
        } else {
            (
                "Enable automatic switching",
                "Preview only. Enabling automatic switching will change Windows playback defaults.",
            )
        };
        let button = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .cursor_pointer()
                .rounded_md()
                .px_4()
                .py_2()
                .bg(rgb(0x254363))
                .hover(|s| s.bg(rgb(0x31577e)))
                .child(label)
        };
        let header = div()
            .flex()
            .items_center()
            .gap_3()
            .child(div().flex_1().text_2xl().child("Headset Switcher"))
            .child(
                button("automatic", action).on_click(cx.listener(|this, _, _, cx| this.toggle(cx))),
            )
            .when(self.monitor.is_none() && !self.busy, |header| {
                header.child(
                    button("refresh", "Refresh")
                        .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
                )
            });
        let page = div()
            .id("page")
            .size_full()
            .overflow_y_scroll()
            .bg(rgb(0x10151d))
            .text_color(rgb(0xe5edf7))
            .text_sm()
            .p_6()
            .child(header)
            .child(div().mt_2().text_color(rgb(0xaab9ce)).child(description))
            .children(
                self.failure
                    .iter()
                    .chain(&self.warning)
                    .map(|w| div().text_color(rgb(0xffbf77)).child(w.clone())),
            );

        #[cfg(windows)]
        let page = page
            .child(
                div()
                    .mt_3()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(
                        button(
                            "startup",
                            if self.startup {
                                "Disable at sign-in"
                            } else {
                                "Enable at sign-in"
                            },
                        )
                        .on_click(cx.listener(|this, _, _, cx| this.toggle_startup(cx))),
                    )
                    .child(if self.startup {
                        "Starts quietly with automatic switching. Close to tray, use Quit to exit."
                    } else {
                        "Sign-in launch is off. Close to tray, use Quit to exit."
                    }),
            )
            .children(
                self.startup_error
                    .clone()
                    .map(|e| div().text_color(rgb(0xffbf77)).child(e)),
            );
        let (p, link) = match &self.snapshot {
            None => {
                return page.child(
                    div()
                        .mt_6()
                        .child("Reading playback devices and wireless status..."),
                );
            }
            Some(Err(e)) => return page.child(div().mt_6().child(format!("Preview paused. {e}"))),
            Some(Ok(pair)) => pair,
        };
        let result = p.preview(*link, &self.selected);
        let status = match &result {
            Err(reason) => format!("Paused: {reason}"),
            Ok(changes) if changes.iter().all(Option::is_none) => "Defaults already match".into(),
            Ok(_) if self.automatic() => "Waiting for a routing change".into(),
            Ok(_) => "Proposed changes only".into(),
        };
        let mut table = div().mt_5().rounded_lg().p_4().bg(rgb(0x1a2431)).child(
            div()
                .flex()
                .gap_4()
                .child(
                    div()
                        .text_color(rgb(0x70dfce))
                        .child(format!("Wireless: {link:?}")),
                )
                .child(status),
        );
        for i in 0..=3 {
            let (role, current, next) = if i == 0 {
                ("Role", "Windows default", "Proposed output")
            } else {
                let j = i - 1;
                (
                    ROLES[j],
                    p.label(&p.defaults[j]),
                    match &result {
                        Err(_) => "Paused",
                        Ok(changes) if changes[j].is_none() => "No change",
                        Ok(changes) => p.label(&changes[j]),
                    },
                )
            };
            table = table.child(
                div()
                    .mt_3()
                    .pt_2()
                    .border_t_1()
                    .border_color(rgb(0x314052))
                    .flex()
                    .gap_3()
                    .when(i == 0, |s| s.text_color(rgb(0xaab9ce)))
                    .child(div().w(px(144.)).child(role))
                    .child(cell(current))
                    .child(cell(next)),
            );
        }
        let page = page.child(table);
        if self.monitor.is_some() || self.busy {
            return page;
        }
        let mut page=page.child(div().mt_6().text_lg().child("Output assignments")).child(div().mt_1().text_color(rgb(0xaab9ce)).child("Choose one device per column. Click a selection again to clear it. Choices save automatically."));
        let mut header = div()
            .flex()
            .gap_2()
            .mt_4()
            .child(cell("Active playback device"));
        for (i, target) in TARGETS.iter().enumerate() {
            let missing = self.selected[i].as_ref().is_some_and(|id| !p.available(id));
            header = header.child(
                div()
                    .w(px(110.))
                    .text_center()
                    .child(*target)
                    .when(missing, |s| {
                        s.text_color(rgb(0xffbf77)).child(" (Reselect)")
                    }),
            );
        }
        page = page.child(header);
        for (row, device) in p.devices.iter().enumerate() {
            let mut line = div()
                .flex()
                .items_center()
                .mt_3()
                .gap_2()
                .child(cell(device.name.clone()));
            for (i, selection) in self.selected.iter().enumerate() {
                let id = device.id.clone();
                let chosen = selection.as_ref() == Some(&id);
                line = line.child(
                    div()
                        .id(("pick", row * 3 + i))
                        .cursor_pointer()
                        .w(px(110.))
                        .text_center()
                        .rounded_md()
                        .py_2()
                        .bg(rgb(if chosen { 0x70dfce } else { 0x253345 }))
                        .when(chosen, |s| s.text_color(rgb(0x10242a)))
                        .hover(|s| s.opacity(0.8))
                        .child(if chosen { "Selected" } else { "Choose" })
                        .on_click(
                            cx.listener(move |this, _, _, cx| this.choose(i, id.clone(), cx)),
                        ),
                );
            }
            page = page.child(line);
        }
        page
    }
}

fn open_settings(
    cx: &mut App,
    view: gpui::Entity<Preview>,
) -> gpui::Task<gpui::Result<gpui::WindowHandle<Preview>>> {
    let bounds = Bounds::centered(None, size(px(940.), px(750.)), cx);
    cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        move |_, _| view,
    )
}

fn main() {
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
            tray::run(cx, view, instance, tray, quiet);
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
