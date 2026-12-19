use super::{App, ConnectionState, Entity, Preview, panel};
use crate::studio::{
    balance_blocks, balance_status,
    controls::{CHAT, GAME, MIC, MIC_MUTED},
    style::{DEEP, DUST, MODE_PAUSED, SAGE, icon, rgb},
};
use crate::{OverlaySettings, OverlayStyle};
use gpui::{
    Bounds, Context, DisplayId, Role, Window, WindowBackgroundAppearance, WindowBounds, WindowKind,
    WindowOptions, div, point, prelude::*, px, size,
};
use headset_switcher::desktop::{foreground_display, is_minimized, position_overlay};
use std::time::{Duration, Instant};

pub(super) struct Overlay {
    view: Entity<Preview>,
    display: DisplayId,
    content: Content,
    style: OverlayStyle,
    placement: (crate::OverlayCorner, [u16; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Content {
    BalanceAndMic,
    MutedMic,
    Preview,
}

#[derive(Default)]
pub(super) struct Pulse {
    previous: (Option<u8>, Option<bool>),
    until: Option<Instant>,
}

impl Pulse {
    fn update(
        &mut self,
        controls: (Option<u8>, Option<bool>),
        connected: bool,
        available: bool,
        now: Instant,
    ) -> Option<Content> {
        let previous = std::mem::replace(
            &mut self.previous,
            if connected { controls } else { (None, None) },
        );
        if !available {
            self.until = None;
            return None;
        } else if changed(previous.0, controls.0) || changed(previous.1, controls.1) {
            self.until = Some(now + Duration::from_secs(2));
        }
        if self.until.is_some_and(|until| now < until) {
            Some(Content::BalanceAndMic)
        } else {
            (controls.1 == Some(true)).then_some(Content::MutedMic)
        }
    }
}

fn changed<T: PartialEq>(previous: Option<T>, current: Option<T>) -> bool {
    previous
        .zip(current)
        .is_some_and(|(previous, current)| previous != current)
}

fn has_status(state: &Preview) -> bool {
    state.overlay.enabled
        && matches!(state.snapshot, Some(Ok((_, ConnectionState::Connected))))
        && state.headset_controls != (None, None)
}

pub(super) fn sync(
    cx: &mut App,
    view: &Entity<Preview>,
    pulse: &mut Pulse,
) -> Option<gpui::Task<gpui::Result<gpui::WindowHandle<Overlay>>>> {
    let windows = cx.windows();
    let state = view.read(cx);
    let settings = state.overlay;
    let placement = (settings.corner, settings.offsets);
    let controls = state.headset_controls;
    let connected = matches!(state.snapshot, Some(Ok((_, ConnectionState::Connected))));
    let now = Instant::now();
    let preview_requested = state.details
        && state.panel == crate::settings::Panel::Preferences
        && state.overlay_preview_until.is_some_and(|until| now < until);
    let settings_window = windows.iter().find_map(|w| w.downcast::<Preview>());
    let preview_display = settings_window
        .filter(|_| preview_requested)
        .and_then(|handle| {
            handle
                .update(cx, |_, window, cx| {
                    if is_minimized(window) {
                        return None;
                    }
                    window.display(cx).or_else(|| cx.primary_display())
                })
                .ok()
                .flatten()
        });
    let state = view.read(cx);
    let available = has_status(state)
        && !windows
            .iter()
            .any(|w| w.downcast::<panel::Panel>().is_some())
        && settings_window.is_none_or(|handle| {
            handle
                .update(cx, |_, window, _| is_minimized(window))
                .unwrap_or(false)
        });
    let live_content = pulse.update(controls, connected, available, now);
    let content = if preview_display.is_some() {
        Some(Content::Preview)
    } else {
        live_content
    };
    let visible = content.is_some();
    let primary = visible.then(|| cx.primary_display()).flatten();
    let display = preview_display
        .or_else(|| {
            visible
                .then(|| foreground_display().and_then(|id| cx.find_display(DisplayId::new(id))))
                .flatten()
        })
        .or_else(|| primary.clone());
    if let Some(handle) = windows.into_iter().find_map(|w| w.downcast::<Overlay>()) {
        let _ = handle.update(cx, |overlay, window, _| {
            if content != Some(overlay.content)
                || placement != overlay.placement
                || (overlay.content != Content::MutedMic && settings.style != overlay.style)
                || display
                    .as_ref()
                    .is_none_or(|display| display.id() != overlay.display)
            {
                window.remove_window();
            }
        });
        return None;
    }
    let content = content?;
    let display = display?;
    let area = display.visible_bounds();
    let (width, height) = match (content, settings.style) {
        (Content::MutedMic, _) => (44., 38.),
        (_, OverlayStyle::Classic) => (248., 38.),
        (_, OverlayStyle::Compact) => (180., 32.),
        (_, OverlayStyle::Split) => (198., 38.),
        (_, OverlayStyle::Numeric) => (184., 48.),
    };
    let dimensions = size(px(width), px(height));
    let far_edges = settings.corner.far_edges();
    let [x, y] = settings.offsets.map(|offset| px(f32::from(offset)));
    let axis = |start: gpui::Pixels, end: gpui::Pixels, extent, far, gap| {
        let last = (end - extent).max(start);
        (if far { last - gap } else { start + gap }).clamp(start, last)
    };
    let bounds = Bounds::new(
        point(
            axis(area.left(), area.right(), dimensions.width, far_edges[0], x),
            axis(
                area.top(),
                area.bottom(),
                dimensions.height,
                far_edges[1],
                y,
            ),
        ),
        dimensions,
    );
    let view = view.clone();
    let display_id = display.id();
    let on_primary = primary.is_some_and(|primary| primary.id() == display_id);
    Some(cx.open_window(
        WindowOptions {
            // On Windows GPUI creates these with WS_EX_TOPMOST | WS_EX_TOOLWINDOW.
            kind: WindowKind::PopUp,
            focus: false,
            titlebar: None,
            is_movable: false,
            is_resizable: false,
            is_minimizable: false,
            window_background: WindowBackgroundAppearance::Transparent,
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            display_id: Some(display_id),
            ..Default::default()
        },
        move |window, cx| {
            position_overlay(
                window,
                display_id.into(),
                on_primary,
                far_edges,
                settings.offsets,
            );
            window.set_window_title("Segue Game/Chat overlay");
            cx.new(|cx| {
                cx.observe(&view, |_, _, cx| cx.notify()).detach();
                Overlay {
                    view,
                    display: display_id,
                    content,
                    style: settings.style,
                    placement,
                }
            })
        },
    ))
}

#[test]
fn overlay_pulse_expires_and_only_restarts_on_control_changes() {
    let mut pulse = Pulse::default();
    let start = Instant::now();
    let after = |seconds| start + Duration::from_secs(seconds);
    use Content::{BalanceAndMic, MutedMic};
    assert_eq!(
        pulse.update((Some(10), Some(false)), true, true, start),
        None
    );
    assert_eq!(
        pulse.update((Some(9), Some(false)), true, true, after(1)),
        Some(BalanceAndMic)
    );
    assert_eq!(
        pulse.update((Some(9), Some(true)), true, true, after(2)),
        Some(BalanceAndMic)
    );
    assert_eq!(
        pulse.update((Some(9), Some(true)), true, true, after(4)),
        Some(MutedMic)
    );
    assert_eq!(
        pulse.update((Some(9), Some(true)), true, false, after(5)),
        None
    );
    assert_eq!(
        pulse.update((Some(9), Some(true)), true, true, after(6)),
        Some(MutedMic)
    );
    assert_eq!(
        pulse.update((Some(9), Some(false)), true, true, after(7)),
        Some(BalanceAndMic)
    );
    assert_eq!(
        pulse.update((Some(9), Some(false)), true, true, after(9)),
        None
    );
    assert_eq!(pulse.update((None, None), false, false, after(10)), None);
    assert_eq!(
        pulse.update((Some(10), Some(true)), true, true, after(11)),
        Some(MutedMic)
    );
}

#[test]
fn overlay_requires_opt_in_and_current_headset_status() {
    let mut view = Preview::studio_preview();
    let Some(Ok((_, link))) = &mut view.snapshot else {
        panic!("studio preview should have a snapshot");
    };
    *link = ConnectionState::Connected;
    assert!(!has_status(&view));
    view.overlay.enabled = true;
    assert!(has_status(&view));
    view.headset_controls = (None, Some(false));
    assert!(has_status(&view));
    view.headset_controls = (None, None);
    assert!(!has_status(&view));
    view.headset_controls = (Some(10), None);
    assert!(has_status(&view));
    for link in [ConnectionState::Disconnected, ConnectionState::Unknown] {
        let Some(Ok((_, current))) = &mut view.snapshot else {
            unreachable!();
        };
        *current = link;
        assert!(!has_status(&view));
    }
}

impl Render for Overlay {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.view.read(cx);
        let (balance, muted) = if self.content == Content::Preview {
            (Some(7), Some(true))
        } else {
            state.headset_controls
        };
        let opacity = f32::from(state.overlay.opacity) / f32::from(OverlaySettings::MAX_OPACITY);
        let translucent = state.overlay.opacity < OverlaySettings::default().opacity;
        let amber = rgb(MODE_PAUSED);
        let panel = |panel: gpui::Div| {
            panel
                .rounded_lg()
                .border_1()
                .border_color(rgb(SAGE).alpha(0.35))
                .bg(rgb(DEEP).alpha(opacity))
        };
        let mic = div()
            .id("overlay-mic")
            .role(Role::Status)
            .aria_label(match muted {
                Some(true) => "Mic muted",
                Some(false) => "Mic on",
                None => "Mic status unknown",
            })
            .flex_none()
            .size(px(26.))
            .rounded_md()
            .flex()
            .items_center()
            .justify_center()
            .when(translucent || muted == Some(true), |chip| {
                let backdrop = if translucent {
                    let dark = rgb(DEEP).alpha(0.85);
                    if muted == Some(true) {
                        dark.blend(amber.alpha(0.23))
                    } else {
                        dark
                    }
                } else {
                    amber.alpha(0.23)
                };
                chip.bg(backdrop)
            })
            .child(
                icon(if muted == Some(true) { MIC_MUTED } else { MIC }, 16.)
                    .text_color(if muted == Some(true) {
                        amber
                    } else {
                        rgb(DUST)
                    })
                    .opacity(if muted.is_none() { 0.35 } else { 1. }),
            );
        let row = div().size_full().flex().items_center().gap_2();
        if self.content == Content::MutedMic {
            return panel(row.justify_center()).child(mic);
        }

        let meter = balance_status(balance)
            .flex()
            .flex_1()
            .items_center()
            .gap_2()
            .when(translucent, |meter| {
                meter.rounded_md().px_1().py_1().bg(rgb(DEEP).alpha(0.85))
            });
        let meter = match self.style {
            OverlayStyle::Classic => meter
                .child(icon(GAME, 16.))
                .child(balance_blocks(balance, px(2.)))
                .child(icon(CHAT, 16.)),
            OverlayStyle::Compact | OverlayStyle::Split => meter
                .justify_center()
                .child(icon(GAME, 14.))
                .child(
                    div()
                        .relative()
                        .w(px(72.))
                        .h(px(4.))
                        .rounded_md()
                        .bg(rgb(DUST).alpha(0.25))
                        .children(balance.map(|step| {
                            div()
                                .absolute()
                                .left(px(f32::from(step.min(20)) * 3.4))
                                .top(px(-1.))
                                .w(px(4.))
                                .h(px(6.))
                                .rounded_sm()
                                .bg(rgb(SAGE))
                        })),
                )
                .child(icon(CHAT, 14.)),
            OverlayStyle::Numeric => {
                // Each dial step is 5% of its range, increasing toward Chat.
                let chat = balance.map(|step| step.min(20) * 5);
                let game = chat.map(|value| 100 - value);
                meter
                    .justify_around()
                    .children([("Game", game), ("Chat", chat)].map(|(label, value)| {
                        div()
                            .flex()
                            .flex_col()
                            .items_center()
                            .text_color(rgb(DUST))
                            .child(div().text_base().child(
                                value.map_or_else(|| "—".into(), |value| format!("{value}%")),
                            ))
                            .child(div().text_xs().child(label))
                    }))
            }
        };
        if self.style == OverlayStyle::Split {
            row.child(panel(div().h_full().flex().flex_1().items_center().px_2()).child(meter))
                .child(panel(div().h_full().flex().items_center().px_2()).child(mic))
        } else {
            panel(row.px_2()).child(meter).child(mic)
        }
    }
}
