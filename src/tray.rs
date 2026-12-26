use super::{Preview, settings, studio::*};
use gpui::{App, Entity};
use headset_switcher::{ConnectionState, HeadsetControlEvent, desktop::Instance};
use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
    mpsc,
};
use tray_icon::{
    Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem, PredefinedMenuItem},
};
mod overlay;
pub(crate) use overlay::{PlacementDrag, Sample, inline_preview};
mod panel;

pub(crate) async fn run_overlay_preview(cx: &mut gpui::AsyncApp, view: &Entity<Preview>) {
    let mut pulse = overlay::Pulse::default();
    loop {
        let (settings_open, task) = cx.update(|cx| {
            let settings_open = cx
                .windows()
                .iter()
                .any(|w| w.downcast::<Preview>().is_some());
            (settings_open, overlay::sync(cx, view, &mut pulse))
        });
        if let Some(task) = task
            && let Err(error) = task.await
        {
            view.update(cx, |state, cx| {
                state.overlay_preview_until = None;
                state.overlay_error = Some(format!("Could not open the overlay. {error}"));
                cx.notify();
            });
        }
        if !settings_open {
            break;
        }
        cx.background_executor()
            .timer(std::time::Duration::from_millis(100))
            .await;
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
struct Status {
    battery: Option<u8>,
    charging: bool,
    output: &'static str,
    wireless: ConnectionState,
    art: Option<&'static str>,
    link: &'static str,
    mode: &'static str,
    automatic: bool,
}
#[test]
fn battery_only_appears_for_connected_headsets() {
    let mut view = Preview::studio_preview();
    assert!(Status::read(&view).link_label().contains("78%"));
    assert!(!Status::read(&view).charging);
    view.charging = Some(true);
    assert!(Status::read(&view).link_label().contains("78% charging"));
    for link in [ConnectionState::Unknown, ConnectionState::Disconnected] {
        view.snapshot.as_mut().unwrap().as_mut().unwrap().1 = link;
        let status = Status::read(&view);
        assert_eq!(status.battery, None);
        assert!(!status.charging);
        assert!(!status.link_label().contains('%'));
    }
}

impl Status {
    fn read(view: &Preview) -> Self {
        let automatic = view.automatic();
        let (output, link, paused, art) = match &view.snapshot {
            Some(Ok((p, link))) => {
                let dest = destination(p, &view.selected);
                let output = match dest {
                    Destination::Headset => "Headset",
                    Destination::Speakers => "Speakers",
                    Destination::Mixed => "Mixed outputs",
                    Destination::Other => "Other output",
                    Destination::Unavailable => "Unavailable",
                };
                let paused = automatic
                    && matches!(
                        status_notice(p, *link, &view.selected, true),
                        Some(Notice::Paused(_))
                    );
                (
                    output,
                    *link,
                    paused,
                    match dest {
                        Destination::Headset => Some("headset"),
                        Destination::Speakers => Some("speakers"),
                        _ => None,
                    },
                )
            }
            Some(Err(_)) => ("Unavailable", ConnectionState::Unknown, true, None),
            None => ("Checking…", ConnectionState::Unknown, false, None),
        };
        let wireless = link;
        let link = match link {
            ConnectionState::Connected => "Headset connected",
            ConnectionState::Disconnected => "Headset disconnected",
            ConnectionState::Unknown => "Wireless status unknown",
        };
        let mode = if view.failure.is_some() {
            "Needs attention"
        } else if !automatic {
            "Auto-switch off"
        } else if paused {
            "Auto-switch paused"
        } else {
            "Auto-switch on"
        };
        Self {
            charging: wireless == ConnectionState::Connected
                && view.battery.is_some()
                && view.charging == Some(true),
            battery: view
                .battery
                .filter(|_| wireless == ConnectionState::Connected),
            output,
            link,
            mode,
            automatic,
            wireless,
            art,
        }
    }
    fn link_label(self) -> String {
        match (self.wireless, self.battery) {
            (ConnectionState::Connected, Some(n)) if self.charging => {
                format!("Connected | {n}% charging")
            }
            (ConnectionState::Connected, Some(n)) => format!("Connected | {n}% battery"),
            _ => self.link.into(),
        }
    }
    fn control(self) -> &'static str {
        if self.automatic {
            "Stop auto-switch"
        } else {
            "Review auto-switch…"
        }
    }
    fn playback(self) -> String {
        format!(
            "{} · {}",
            if self.automatic {
                "Playback"
            } else {
                "Last check"
            },
            self.output
        )
    }
}

pub struct Tray {
    icon: TrayIcon,
    output: MenuItem,
    link: MenuItem,
    control: MenuItem,
}
#[test]
fn embedded_segue_icon_loads() {
    Icon::from_resource(1, Some((32, 32))).unwrap();
    for theme in Theme::ALL {
        Icon::from_rgba(tray_logo(theme).to_vec(), 32, 32).unwrap();
    }
}
pub fn create() -> Result<Tray, Box<dyn std::error::Error>> {
    let menu = Menu::new();
    let output = MenuItem::new("Checking…", false, None);
    let link = MenuItem::new("Wireless status unknown", false, None);
    let control = MenuItem::with_id("control", "Review auto-switch…", true, None);
    menu.append_items(&[
        &output,
        &link,
        &PredefinedMenuItem::separator(),
        &MenuItem::with_id("open", "Open Segue", true, None),
        &control,
        &MenuItem::with_id("settings", "Settings", true, None),
        &PredefinedMenuItem::separator(),
        &MenuItem::with_id("quit", "Quit Segue", true, None),
    ])?;
    let icon = TrayIconBuilder::new()
        .with_tooltip("Segue")
        .with_icon(Icon::from_resource(1, Some((32, 32)))?)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()?;
    Ok(Tray {
        icon,
        output,
        link,
        control,
    })
}
impl Tray {
    fn sync_logo(&self, theme: Theme) {
        if let Ok(icon) = Icon::from_rgba(tray_logo(theme).to_vec(), 32, 32) {
            let _ = self.icon.set_icon(Some(icon));
        }
    }

    fn sync(&self, status: Status, preview: bool) {
        let title = if preview { "Segue preview" } else { "Segue" };
        let line = format!("{} · {}", status.playback(), status.mode);
        self.output.set_text(if preview {
            format!("Preview · {line}")
        } else {
            line.clone()
        });
        self.link.set_text(status.link_label());
        self.control.set_text(status.control());
        let _ = self
            .icon
            .set_tooltip(Some(format!("{title}\n{line}\n{}", status.link_label())));
    }
}

#[derive(Clone, Copy)]
enum Action {
    Open,
    Settings,
    Review,
    Stop,
    Quit,
    Peek(Option<(i32, i32)>),
}
impl Status {
    fn action(self) -> Action {
        if self.automatic {
            Action::Stop
        } else {
            Action::Review
        }
    }
}

pub fn run(
    cx: &mut App,
    view: Entity<Preview>,
    instance: Option<Instance>,
    tray: Tray,
    quiet: bool,
) {
    let preview = instance.is_none();
    let notifications = (!preview)
        .then(headset_switcher::notifications::Watcher::start)
        .and_then(Result::ok);
    let (control_tx, control_rx) = mpsc::channel();
    let stop_controls = Arc::new(AtomicBool::new(false));
    let control_worker = (!preview)
        .then(|| {
            let stop = stop_controls.clone();
            std::thread::Builder::new()
                .name("headset-controls".into())
                .spawn(move || headset_switcher::watch_xbox_receiver_controls(&stop, control_tx))
                .ok()
        })
        .flatten();
    let status = std::rc::Rc::new(std::cell::Cell::new(Status::read(view.read(cx))));
    tray.sync(status.get(), preview);
    let mut theme = Theme::active();
    tray.sync_logo(theme);
    let last = status.clone();
    let subscription = cx.observe(&view, move |view, cx| {
        let active = Theme::active();
        if active != theme {
            theme = active;
            tray.sync_logo(theme);
        }
        let current = Status::read(view.read(cx));
        if last.replace(current) != current {
            tray.sync(current, preview);
        }
    });
    let pending = std::rc::Rc::new(std::cell::Cell::new(None));
    cx.spawn(async move |cx| {
        let mut action = if instance.is_none() {
            Some(Action::Peek(None))
        } else {
            (!quiet).then_some(Action::Open)
        };
        let mut quitting = false;
        let mut suppress_up = false;
        let mut retry_overlay_at = std::time::Instant::now();
        let mut overlay_pulse = overlay::Pulse::default();
        loop {
            action = pending.take().or(action);
            for event in TrayIconEvent::receiver().try_iter() {
                match event {
                    TrayIconEvent::DoubleClick {
                        button: MouseButton::Left,
                        ..
                    } => {
                        action = Some(Action::Open);
                        suppress_up = true;
                    }
                    TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        position,
                        ..
                    } if !std::mem::take(&mut suppress_up) => {
                        action = Some(Action::Peek(Some((position.x as i32, position.y as i32))));
                    }
                    _ => {}
                }
            }
            for event in MenuEvent::receiver().try_iter() {
                action = Some(match event.id.as_ref() {
                    "open" => Action::Open,
                    "settings" => Action::Settings,
                    "control" => status.get().action(),
                    "quit" => Action::Quit,
                    _ => continue,
                });
            }
            quitting |= matches!(action, Some(Action::Quit));
            if instance
                .as_ref()
                .is_some_and(|instance| instance.open_requested())
            {
                action = Some(Action::Open);
            }
            if quitting {
                // Stop scheduling new device work and let an in-flight write
                // and its readback finish before tearing down notifications.
                if cx.update(|cx| !view.read(cx).busy) {
                    break;
                }
            } else if let Some(intent) = action.take() {
                if let Action::Peek(anchor) = intent {
                    let task =
                        cx.update(|cx| panel::show(cx, view.clone(), pending.clone(), anchor));
                    if let Some(task) = task
                        && task.await.is_err()
                    {
                        action = Some(Action::Open);
                    }
                } else {
                    let result = cx.update(|cx| {
                        panel::dismiss(cx);
                        view.update(cx, |state, cx| {
                            match intent {
                                Action::Stop if state.automatic() => {
                                    if state.busy {
                                        state.stop_pending = true;
                                    } else {
                                        state.toggle(cx);
                                    }
                                }
                                Action::Review => state.open_panel(settings::Panel::Outputs),
                                Action::Settings => state.open_panel(settings::Panel::Preferences),
                                _ => return,
                            }
                            cx.notify();
                        });
                        if matches!(intent, Action::Stop) {
                            return None;
                        }
                        if let Some(handle) = cx
                            .windows()
                            .into_iter()
                            .find_map(|w| w.downcast::<Preview>())
                        {
                            let _ = handle.update(cx, |_, window, _| window.activate_window());
                            None
                        } else {
                            Some(super::open_settings(cx, view.clone()))
                        }
                    });
                    if let Some(task) = result
                        && task.await.is_err()
                    {
                        quitting = true;
                    }
                }
            }

            if !preview && !quitting {
                let changes = notifications
                    .as_ref()
                    .map_or_else(Default::default, |n| n.take());
                cx.update(|cx| {
                    let windows = cx.windows();
                    let overview = !view.read(cx).details && !view.read(cx).automatic();
                    let battery_visible = windows
                        .iter()
                        .any(|w| w.downcast::<panel::Panel>().is_some())
                        || (overview
                            && windows
                                .iter()
                                .find_map(|w| w.downcast::<Preview>())
                                .is_some_and(|handle| {
                                    handle
                                        .update(cx, |_, window, _| {
                                            !headset_switcher::desktop::is_minimized(window)
                                        })
                                        .unwrap_or(false)
                                }));
                    view.update(cx, |state, cx| {
                        if !state.busy {
                            let previous = state.headset_controls;
                            let connected =
                                matches!(state.snapshot, Some(Ok((_, ConnectionState::Connected))));
                            for event in control_rx.try_iter() {
                                if connected {
                                    match event {
                                        HeadsetControlEvent::Balance(value) => {
                                            state.headset_controls.0 = Some(value);
                                        }
                                        HeadsetControlEvent::MicMuted(value) => {
                                            state.headset_controls.1 = Some(value);
                                        }
                                    }
                                }
                            }
                            if previous != state.headset_controls {
                                cx.notify();
                            }
                        }
                        state.refresh_notifications(changes, battery_visible, cx);
                    })
                });
            }
            if !quitting
                && std::time::Instant::now() >= retry_overlay_at
                && let Some(task) = cx.update(|cx| overlay::sync(cx, &view, &mut overlay_pulse))
                && let Err(error) = task.await
            {
                retry_overlay_at = std::time::Instant::now() + std::time::Duration::from_secs(5);
                cx.update(|cx| {
                    view.update(cx, |state, cx| {
                        state.overlay_error = Some(format!("Could not open the overlay. {error}"));
                        cx.notify();
                    });
                });
            }
            cx.background_executor()
                .timer(std::time::Duration::from_millis(100))
                .await;
        }
        drop(subscription);
        if let Some(worker) = control_worker {
            stop_controls.store(true, Ordering::Relaxed);
            worker.thread().unpark();
            cx.background_executor()
                .spawn(async move {
                    let _ = worker.join();
                })
                .await;
        }
        if let Some(notifications) = notifications {
            cx.background_executor()
                .spawn(async move { notifications.stop() })
                .await;
        }
        cx.update(|cx| cx.quit());
    })
    .detach();
}

#[test]
fn tray_distinguishes_link_from_playback_and_respects_review() {
    let mut view = Preview::studio_preview();
    let Some(Ok((_, link))) = &mut view.snapshot else {
        panic!()
    };
    *link = ConnectionState::Disconnected;
    let status = Status::read(&view);
    assert_eq!(status.output, "Headset");
    assert_eq!(status.link, "Headset disconnected");
    assert!(matches!(status.action(), Action::Stop));
    view.monitor = None;
    view.checking_automatically = true;
    assert!(matches!(Status::read(&view).action(), Action::Stop));
    view.checking_automatically = false;
    let status = Status::read(&view);
    assert!(matches!(status.action(), Action::Review));
    assert_eq!(status.playback(), "Last check · Headset");
}

#[test]
fn tray_handles_uncertain_and_failed_readings() {
    let mut view = Preview::studio_preview();
    let Some(Ok((p, link))) = &mut view.snapshot else {
        panic!()
    };
    p.defaults[0] = Some("2".into());
    *link = ConnectionState::Unknown;
    let status = Status::read(&view);
    assert_eq!(status.output, "Mixed outputs");
    assert_eq!(status.mode, "Auto-switch paused");
    view.snapshot = Some(Err("read error".into()));
    assert_eq!(Status::read(&view).output, "Unavailable");
}
