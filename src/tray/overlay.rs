use super::{App, ConnectionState, Entity, Preview, panel};
use crate::studio::{
    balance_blocks, balance_status,
    controls::{CHAT, GAME, MIC, MIC_MUTED},
    style::{DEEP, DUST, MODE_PAUSED, SAGE, icon, rgb},
};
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
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Content {
    BalanceAndMic,
    MutedMic,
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
    state.overlay_enabled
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
    let controls = state.headset_controls;
    let connected = matches!(state.snapshot, Some(Ok((_, ConnectionState::Connected))));
    let available = has_status(state)
        && !windows
            .iter()
            .any(|w| w.downcast::<panel::Panel>().is_some())
        && windows
            .iter()
            .find_map(|w| w.downcast::<Preview>())
            .is_none_or(|handle| {
                handle
                    .update(cx, |_, window, _| is_minimized(window))
                    .unwrap_or(false)
            });
    let content = pulse.update(controls, connected, available, Instant::now());
    let visible = content.is_some();
    let primary = visible.then(|| cx.primary_display()).flatten();
    let display = visible
        .then(|| foreground_display().and_then(|id| cx.find_display(DisplayId::new(id))))
        .flatten()
        .or_else(|| primary.clone());
    if let Some(handle) = windows.into_iter().find_map(|w| w.downcast::<Overlay>()) {
        let _ = handle.update(cx, |overlay, window, _| {
            if content != Some(overlay.content)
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
    let width = match content {
        Content::BalanceAndMic => 248.,
        Content::MutedMic => 44.,
    };
    let dimensions = size(px(width), px(38.));
    let gap = px(12.);
    let bounds = Bounds::new(
        point(
            (area.right() - dimensions.width - gap).max(area.left()),
            (area.bottom() - dimensions.height - gap).max(area.top()),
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
            position_overlay(window, display_id.into(), on_primary);
            window.set_window_title("Segue Game/Chat overlay");
            cx.new(|cx| {
                cx.observe(&view, |_, _, cx| cx.notify()).detach();
                Overlay {
                    view,
                    display: display_id,
                    content,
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
    view.overlay_enabled = true;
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
        let (balance, muted) = self.view.read(cx).headset_controls;
        let amber = rgb(MODE_PAUSED);
        div()
            .size_full()
            .flex()
            .items_center()
            .gap_2()
            .px_2()
            .rounded_lg()
            .border_1()
            .border_color(rgb(SAGE).alpha(0.35))
            .bg(rgb(DEEP).alpha(0.48))
            .when(self.content == Content::MutedMic, |row| {
                row.justify_center().px_0()
            })
            .when(self.content == Content::BalanceAndMic, |row| {
                row.child(
                    balance_status(balance)
                        .flex()
                        .flex_1()
                        .items_center()
                        .gap_2()
                        .child(icon(GAME, 16.))
                        .child(balance_blocks(balance, px(2.)))
                        .child(icon(CHAT, 16.)),
                )
            })
            .child(
                div()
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
                    .when(muted == Some(true), |chip| chip.bg(amber.alpha(0.23)))
                    .child(
                        icon(if muted == Some(true) { MIC_MUTED } else { MIC }, 16.)
                            .text_color(if muted == Some(true) {
                                amber
                            } else {
                                rgb(DUST)
                            })
                            .opacity(if muted.is_none() { 0.35 } else { 1. }),
                    ),
            )
    }
}
