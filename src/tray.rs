use super::Preview;
use gpui::{App, Entity};
use headset_switcher::desktop::Instance;
use tray_icon::{
    Icon, TrayIcon, TrayIconBuilder, TrayIconEvent,
    menu::{Menu, MenuEvent, MenuItem},
};

// GPUI loads resource 1 for its window class. Share it with the tray.
fn icon() -> Result<Icon, tray_icon::BadIcon> {
    Icon::from_resource(1, Some((32, 32)))
}

#[test]
fn embedded_headset_icon_loads() {
    icon().unwrap();
}
pub fn create() -> Result<TrayIcon, Box<dyn std::error::Error>> {
    let menu = Menu::new();
    menu.append(&MenuItem::with_id("open", "Open", true, None))?;
    menu.append(&MenuItem::with_id("quit", "Quit", true, None))?;
    Ok(TrayIconBuilder::new()
        .with_tooltip("Headset Switcher")
        .with_icon(icon()?)
        .with_menu(Box::new(menu))
        .with_menu_on_left_click(false)
        .build()?)
}

// Keep the view and its monitoring timer alive independently of the window.
// All tray and window operations stay on GPUI's Windows message thread.
pub fn run(cx: &mut App, view: Entity<Preview>, instance: Instance, tray: TrayIcon, quiet: bool) {
    cx.spawn(async move |cx| {
        let mut open = !quiet;
        let mut quitting = false;
        loop {
            open |= instance.open_requested();
            for event in TrayIconEvent::receiver().try_iter() {
                open |= matches!(event, TrayIconEvent::DoubleClick { .. });
            }
            for event in MenuEvent::receiver().try_iter() {
                match event.id.as_ref() {
                    "open" => open = true,
                    "quit" => quitting = true,
                    _ => {}
                }
            }
            if quitting {
                // Let any in-flight role changes and their readback finish.
                if cx.update(|cx| {
                    view.update(cx, |state, _| {
                        state.timer = None;
                        !state.busy
                    })
                }) {
                    drop(tray);
                    cx.update(|cx| cx.quit());
                    break;
                }
            } else if open {
                open = false;
                let result = cx.update(|cx| {
                    if let Some(handle) = cx.windows().first() {
                        let _ = handle.update(cx, |_, window, _| window.activate_window());
                        None
                    } else {
                        Some(super::open_settings(cx, view.clone()))
                    }
                });
                if let Some(task) = result
                    && task.await.is_err()
                {
                    cx.update(|cx| cx.quit());
                    break;
                }
            }
            cx.background_executor()
                .timer(std::time::Duration::from_millis(200))
                .await;
        }
    })
    .detach();
}
