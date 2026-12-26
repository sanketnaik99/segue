use crate::studio::controls::{GEAR, NEXT, control, wireless_icon};
use crate::studio::style::*;
use gpui::{FontWeight, Pixels, Point, Size};

use super::*;
use gpui::{
    Bounds, Context, Window, WindowBounds, WindowOptions, div, img, point, prelude::*, px, size,
};
use std::{cell::Cell, rc::Rc};

pub(super) struct Panel {
    view: Entity<Preview>,
    pending: Rc<Cell<Option<Action>>>,
    focus: gpui::FocusHandle,
}

pub(super) fn dismiss(cx: &mut App) -> bool {
    if let Some(handle) = cx.windows().into_iter().find_map(|w| w.downcast::<Panel>()) {
        let _ = handle.update(cx, |_, window, _| window.remove_window());
        true
    } else {
        false
    }
}

pub(super) fn show(
    cx: &mut App,
    view: Entity<Preview>,
    pending: Rc<Cell<Option<Action>>>,
    anchor: Option<(i32, i32)>,
) -> Option<gpui::Task<gpui::Result<gpui::WindowHandle<Panel>>>> {
    if dismiss(cx) {
        return None;
    }

    crate::sync_motion(cx);
    let anchor = anchor
        .and_then(|(x, y)| headset_switcher::desktop::tray_position(x, y))
        .and_then(|(id, x, y)| {
            Some((
                cx.find_display(gpui::DisplayId::new(id))?,
                point(px(x), px(y)),
            ))
        });
    let display = anchor
        .as_ref()
        .map(|(display, _)| display.clone())
        .or_else(|| cx.primary_display());
    let dimensions = size(px(376.), px(390.));
    let bounds = if let Some(display) = &display {
        placement(display.visible_bounds(), dimensions, anchor.map(|(_, p)| p))
    } else {
        Bounds::centered(None, dimensions, cx)
    };
    view.update(cx, |state, _| {
        state.transparency = headset_switcher::desktop::transparency_enabled()
    });
    let window_background = view.read(cx).finish().background();
    Some(cx.open_window(
        WindowOptions {
            window_background,
            kind: gpui::WindowKind::PopUp,
            display_id: display.map(|d| d.id()),
            titlebar: None,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            ..Default::default()
        },
        move |window, cx| {
            let title = if view.read(cx).simulated {
                "Segue preview tray panel"
            } else {
                "Segue tray panel"
            };
            window.set_window_title(title);
            cx.new(|cx| {
                cx.observe(&view, |_, _, cx| cx.notify()).detach();
                cx.observe_window_activation(window, |_, window, _| {
                    if !window.is_window_active() {
                        window.remove_window();
                    }
                })
                .detach();
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                Panel {
                    view,
                    pending,
                    focus,
                }
            })
        },
    ))
}

fn placement(
    area: Bounds<Pixels>,
    dimensions: Size<Pixels>,
    anchor: Option<Point<Pixels>>,
) -> Bounds<Pixels> {
    let gap = px(12.);
    let right = area.right() - dimensions.width - gap;
    let bottom = area.bottom() - dimensions.height - gap;
    let p = anchor.unwrap_or(point(area.right(), area.bottom()));
    let (x, y) = if p.y <= area.top() {
        (p.x - dimensions.width / 2., area.top() + gap)
    } else if p.y >= area.bottom() {
        (p.x - dimensions.width / 2., bottom)
    } else if p.x <= area.left() {
        (area.left() + gap, p.y - dimensions.height / 2.)
    } else if p.x >= area.right() {
        (right, p.y - dimensions.height / 2.)
    } else {
        // The overflow flyout sits inside the work area. Open on the side of
        // the click with room for the panel, preferring above.
        let y = if p.y - area.top() >= dimensions.height + 2. * gap
            || p.y - area.top() >= area.bottom() - p.y
        {
            p.y - dimensions.height - gap
        } else {
            p.y + gap
        };
        (p.x - dimensions.width / 2., y)
    };
    Bounds::new(
        point(
            x.min(right).max(area.left() + gap),
            y.min(bottom).max(area.top() + gap),
        ),
        dimensions,
    )
}

impl Render for Panel {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let view = self.view.read(cx);
        let status = Status::read(view);
        let title = if view.simulated {
            "Segue preview"
        } else {
            "Segue"
        };
        let summary = if status.wireless == ConnectionState::Connected {
            view.balance_meter()
        } else if let Some(Ok((p, _))) = &view.snapshot {
            view.route_summary(p, true)
        } else {
            div().p_3().child("Open Segue to check playback devices.")
        };
        let alpha = view.finish().alpha();
        let show_art = !view.appearance.hide_art;
        let mut item = |label, action, background| {
            let pending = self.pending.clone();
            control(window, cx, label, label, background).on_click(move |_, window, _| {
                pending.set(Some(action));
                window.remove_window();
            })
        };
        let settings = item("Settings", Action::Settings, None).child(icon(GEAR, 20.));
        let switch = item(status.control(), status.action(), Some(HUNTER))
            .px_4()
            .child(if status.automatic {
                "Stop"
            } else {
                "Review…"
            });
        let open = item("Open Segue", Action::Open, None)
            .child("Open Segue")
            .child(icon(NEXT, 15.));
        let quit = item("Quit Segue", Action::Quit, None).child("Quit");
        surface(div(), DEEP)
            .bg(rgb(DEEP).alpha(alpha))
            .track_focus(&self.focus)
            .on_key_down(|event, window, cx| match event.keystroke.key.as_str() {
                "escape" => window.remove_window(),
                "tab" if event.keystroke.modifiers.shift => window.focus_prev(cx),
                "tab" => window.focus_next(cx),
                _ => {}
            })
            .size_full()
            .border_1()
            .border_color(rgb(PINE))
            .flex()
            .flex_col()
            .child(
                div()
                    .relative()
                    .overflow_hidden()
                    .h(px(168.))
                    .flex_none()
                    .child(layer("studio.png", 0.5, 0.5, 1., 1.))
                    .child(layer("glow.png", 0.79, 0.65, 0.74, 1.55))
                    .when_some(status.art.filter(|_| show_art), |card, name| {
                        if name == "speakers" {
                            card.child(layer("shadow.png", 0.69, 0.85, 0.33, 0.14))
                                .child(layer("shadow.png", 0.87, 0.85, 0.33, 0.14))
                        } else {
                            card.child(layer("shadow.png", 0.78, 0.91, 0.46, 0.16))
                        }
                        .child(
                            img(raster(name, 146., window))
                                .absolute()
                                .right_2()
                                .bottom_1()
                                .w(px(146.))
                                .h(px(126.))
                                .object_fit(gpui::ObjectFit::Contain),
                        )
                    })
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .gap_2()
                            .pl_4()
                            .pr_3()
                            .pt_2()
                            .child(logo(30., window))
                            .child(
                                div()
                                    .flex_1()
                                    .text_lg()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(title),
                            )
                            .child(settings),
                    )
                    .child(
                        div()
                            .relative()
                            .pl_5()
                            .pt_3()
                            .flex()
                            .flex_col()
                            .gap_1()
                            .child(caption().child(if status.automatic {
                                "PLAYBACK"
                            } else {
                                "LAST CHECK"
                            }))
                            .child(
                                div()
                                    .text_size(px(27.))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .child(status.output),
                            )
                            .child(
                                action_row()
                                    .child(icon(wireless_icon(status.wireless), 16.))
                                    .child(if status.charging {
                                        "Charging"
                                    } else if status.battery.is_some() {
                                        "Connected"
                                    } else {
                                        status.link
                                    })
                                    .children(
                                        status
                                            .battery
                                            .map(|n| battery_indicator(n, status.charging)),
                                    ),
                            ),
                    ),
            )
            .child(div().px_3().pt_3().child(summary))
            .child(
                div()
                    .px_5()
                    .flex_1()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(div().size(px(8.)).rounded_full().bg(rgb(match status.mode {
                        "Auto-switch on" => MODE_ON,
                        "Auto-switch off" => MODE_OFF,
                        _ => MODE_PAUSED,
                    })))
                    .child(div().flex_1().child(status.mode))
                    .child(switch),
            )
            .child(
                div()
                    .border_t_1()
                    .border_color(rgb(PINE))
                    .px_3()
                    .h(px(51.))
                    .flex()
                    .items_center()
                    .justify_between()
                    .child(open)
                    .child(quit),
            )
    }
}

#[test]
fn tray_placement_tracks_the_clicked_monitor_and_taskbar_edge() {
    let area = Bounds::new(point(px(-1920.), px(-200.)), size(px(1920.), px(1040.)));
    let panel = size(px(364.), px(284.));
    for (x, y, expected_x, expected_y) in [
        (-20., 850., -376., 544.),
        (-1000., -220., -1182., -188.),
        (-1940., 500., -1908., 358.),
        (20., 500., -376., 358.),
        (-1000., -140., -1182., -128.),
        (-1000., 710., -1182., 414.),
    ] {
        let bounds = placement(area, panel, Some(point(px(x), px(y))));
        assert_eq!(bounds.origin, point(px(expected_x), px(expected_y)));
    }
    assert_eq!(
        placement(area, panel, None).origin,
        point(px(-376.), px(544.))
    );
}
