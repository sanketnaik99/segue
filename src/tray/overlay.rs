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
    battery_mute: bool,
    placement: (crate::OverlayCorner, [u16; 2]),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Content {
    Battery(u8, bool),
    Charging(u8),
    BalanceAndMic,
    MutedMic,
    Preview,
    PreviewBadge,
}

#[derive(Default)]
pub(super) struct Pulse {
    battery: BatteryPulse,
    previous: (Option<u8>, Option<bool>),
    until: Option<Instant>,
}

#[derive(Default)]
struct BatteryPulse {
    linked: bool,
    warned: [bool; 2],
    notice: Option<(Instant, bool)>,
}

impl BatteryPulse {
    fn update(
        &mut self,
        level: Option<u8>,
        settings: OverlaySettings,
        now: Instant,
    ) -> Option<Content> {
        let Some(n) = level else {
            self.linked = false;
            self.notice = None;
            return None;
        };
        let mut seconds = 0;
        // Keep warnings across reconnects. Rearm only after a three-point recovery.
        for (warned, (threshold, duration)) in self.warned.iter_mut().zip([(20, 4), (10, 6)]) {
            if n >= threshold + 3 {
                *warned = false;
            }
            if n <= threshold && !*warned {
                *warned = true;
                seconds = duration;
            }
        }
        if seconds > 0 && settings.battery_alerts {
            self.notice = Some((now + Duration::from_secs(seconds), true));
        } else if !self.linked && settings.battery_on_connect {
            self.notice = Some((now + Duration::from_secs(3), false));
        }
        self.linked = true;
        if n < 10 && settings.battery_alerts {
            // Discard any timed notice so recovery clears the warning immediately.
            self.notice = None;
            return Some(Content::Battery(n, true));
        }
        let (until, warning) = self.notice?;
        if now >= until
            || (warning && (!settings.battery_alerts || n > 20))
            || (!warning && !settings.battery_on_connect)
        {
            self.notice = None;
            return None;
        }
        Some(Content::Battery(n, warning))
    }
}

#[test]
fn battery_notices_expire_and_rearm_after_recovery() {
    let mut pulse = BatteryPulse::default();
    let mut now = Instant::now();
    let settings = OverlaySettings::default();
    assert_eq!(pulse.update(Some(21), settings, now), None);
    assert_eq!(
        pulse.update(Some(20), settings, now),
        Some(Content::Battery(20, true))
    );
    now += Duration::from_secs(4);
    for level in [Some(20), None, Some(21), Some(20)] {
        assert_eq!(pulse.update(level, settings, now), None);
    }
    for n in [10, 5] {
        assert_eq!(
            pulse.update(Some(n), settings, now),
            Some(Content::Battery(n, true))
        );
    }
    assert_eq!(pulse.update(Some(55), settings, now), None);
    assert_eq!(
        pulse.update(Some(19), settings, now),
        Some(Content::Battery(19, true))
    );
}

#[test]
fn persistent_warning_tracks_live_levels_below_ten() {
    let mut pulse = BatteryPulse::default();
    let mut settings = OverlaySettings::default();
    let mut now = Instant::now();
    assert_eq!(
        pulse.update(Some(10), settings, now),
        Some(Content::Battery(10, true))
    );
    now += Duration::from_secs(6);
    assert_eq!(pulse.update(Some(10), settings, now), None);
    for n in [9, 9, 5, 0] {
        now += Duration::from_secs(60);
        assert_eq!(
            pulse.update(Some(n), settings, now),
            Some(Content::Battery(n, true))
        );
    }
    assert_eq!(pulse.update(Some(10), settings, now), None);
    assert_eq!(
        pulse.update(Some(9), settings, now),
        Some(Content::Battery(9, true))
    );
    assert_eq!(pulse.update(None, settings, now), None);
    assert_eq!(
        pulse.update(Some(9), settings, now),
        Some(Content::Battery(9, true))
    );
    settings.battery_alerts = false;
    assert_eq!(pulse.update(Some(9), settings, now), None);
}

#[test]
fn connection_notice_is_independent_of_warnings() {
    let mut pulse = BatteryPulse::default();
    let now = Instant::now();
    let settings = OverlaySettings {
        battery_alerts: false,
        battery_on_connect: true,
        ..Default::default()
    };
    assert_eq!(
        pulse.update(Some(5), settings, now),
        Some(Content::Battery(5, false))
    );
    assert_eq!(pulse.update(None, settings, now), None);
    assert_eq!(
        pulse.update(Some(60), settings, now),
        Some(Content::Battery(60, false))
    );
    assert_eq!(
        pulse.update(Some(59), settings, now + Duration::from_secs(3)),
        None
    );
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

fn preview_content(state: &Preview, now: Instant) -> Option<Content> {
    use crate::settings::Panel;
    let until = state.overlay_preview_until?;
    if !state.details || now >= until {
        return None;
    }
    match state.panel {
        Panel::Preferences => {
            let level = if until - now > Duration::from_secs(4) {
                8
            } else {
                5
            };
            Some(Content::Battery(level, true))
        }
        Panel::Overlay if state.overlay_sample == Sample::Idle => Some(Content::PreviewBadge),
        Panel::Overlay => Some(Content::Preview),
        _ => None,
    }
}

#[test]
fn battery_preview_works_offline_and_expires() {
    use crate::settings::Panel;
    let mut state = Preview::default();
    state.open_panel(Panel::Preferences);
    state.overlay.battery_alerts = false;
    let now = Instant::now();
    state.overlay_preview_until = Some(now + Duration::from_secs(8));
    assert_eq!(
        preview_content(&state, now),
        Some(Content::Battery(8, true))
    );
    assert_eq!(
        preview_content(&state, now + Duration::from_secs(4)),
        Some(Content::Battery(5, true))
    );
    assert_eq!(preview_content(&state, now + Duration::from_secs(8)), None);
    state.open_panel(Panel::Overlay);
    assert_eq!(preview_content(&state, now), None);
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
    let preview = preview_content(state, now);
    let settings_window = windows.iter().find_map(|w| w.downcast::<Preview>());
    let preview_display = settings_window
        .filter(|_| preview.is_some())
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
    let state = view.read(cx);
    let level = if connected && state.automatic() && !state.simulated {
        state.battery
    } else {
        None
    };
    let battery = match (pulse.battery.update(level, settings, now), state.charging) {
        (Some(Content::Battery(n, _)), Some(true)) => Some(Content::Charging(n)),
        (other, _) => other,
    };
    let content = if preview_display.is_some() {
        preview
    } else {
        match live_content {
            // Let dial and mute changes show briefly, then restore the warning.
            Some(Content::BalanceAndMic) => live_content,
            _ => battery.or(live_content),
        }
    };
    let battery_mute = matches!(content, Some(Content::Battery(..) | Content::Charging(_)))
        && settings.enabled
        && controls.1 == Some(true);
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
                || battery_mute != overlay.battery_mute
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
    let (width, height) = dimensions_for(content, settings.style, battery_mute);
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
            window_background: if settings.style == OverlayStyle::Glass
                && headset_switcher::desktop::transparency_enabled()
            {
                WindowBackgroundAppearance::Blurred
            } else {
                WindowBackgroundAppearance::Transparent
            },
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
                    battery_mute,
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

#[test]
fn compact_battery_reserves_space_for_mute() {
    for style in OverlayStyle::ALL {
        for badge in [Content::Battery(8, true), Content::Charging(8)] {
            assert_eq!(dimensions_for(badge, style, false), (80., 36.));
            assert_eq!(dimensions_for(badge, style, true), (114., 36.));
        }
    }
}

fn dimensions_for(content: Content, style: OverlayStyle, battery_mute: bool) -> (f32, f32) {
    match (content, style) {
        (Content::Battery(..) | Content::Charging(_), _) => {
            (if battery_mute { 114. } else { 80. }, 36.)
        }
        (Content::MutedMic | Content::PreviewBadge, _) => (44., 38.),
        (_, OverlayStyle::Classic) => (248., 38.),
        (_, OverlayStyle::Compact) => (180., 32.),
        (_, OverlayStyle::Split) => (198., 38.),
        (_, OverlayStyle::Numeric) => (184., 48.),
        (_, OverlayStyle::Glass) => (240., 58.),
    }
}

#[derive(Default, Clone, Copy, PartialEq)]
pub(crate) enum Sample {
    Live,
    #[default]
    Muted,
    Idle,
}

#[derive(Clone, Copy)]
pub(crate) struct PlacementDrag {
    start: gpui::Point<gpui::Pixels>,
    initial: [f32; 2],
    current: [f32; 2],
}

fn placement(fraction: [f32; 2], travel: [f32; 2]) -> (crate::OverlayCorner, [u16; 2]) {
    use crate::OverlayCorner::*;
    let corner = match fraction.map(|n| n > 0.5) {
        [false, false] => TopLeft,
        [true, false] => TopRight,
        [false, true] => BottomLeft,
        [true, true] => BottomRight,
    };
    let offsets = std::array::from_fn(|i| {
        let edge = fraction[i].min(1. - fraction[i]);
        (edge * travel[i])
            .round()
            .clamp(0., f32::from(OverlaySettings::MAX_OFFSET)) as u16
    });
    (corner, offsets)
}

pub(crate) fn inline_preview(
    settings: OverlaySettings,
    sample: Sample,
    sample_balance: u8,
    drag: Option<PlacementDrag>,
    window: &Window,
    cx: &mut Context<Preview>,
) -> impl IntoElement {
    let content = if sample == Sample::Idle {
        Content::MutedMic
    } else {
        Content::BalanceAndMic
    };
    let (w, h) = dimensions_for(content, settings.style, false);
    let screen = window
        .display(cx)
        .map_or(window.viewport_size(), |d| d.visible_bounds().size);
    let travel = [
        (f32::from(screen.width) - w).max(1.),
        (f32::from(screen.height) - h).max(1.),
    ];
    let edges = settings.corner.far_edges();
    let fraction = drag.map(PlacementDrag::fraction).unwrap_or_else(|| {
        std::array::from_fn(|i| {
            let gap = (f32::from(settings.offsets[i]) / travel[i]).min(1.);
            if edges[i] { 1. - gap } else { gap }
        })
    });
    let finish = move |this: &mut Preview,
                       _: &gpui::MouseUpEvent,
                       _: &mut Window,
                       cx: &mut Context<Preview>| {
        if let Some(drag) = this.overlay_drag.take()
            && drag.initial != drag.current
        {
            let (corner, offsets) = placement(drag.current, travel);
            this.set_overlay(
                OverlaySettings {
                    corner,
                    offsets,
                    ..this.overlay
                },
                cx,
            );
            cx.notify();
        }
    };
    let size = std::rc::Rc::new(std::cell::Cell::new([1., 1.]));
    let measured = size.clone();
    let sample_box = div()
        .id("drag-overlay")
        .absolute()
        .w(px(w))
        .h(px(h))
        .cursor_pointer()
        .left(gpui::relative(fraction[0]))
        .top(gpui::relative(fraction[1]))
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, _| {
                this.overlay_drag = Some(PlacementDrag {
                    start: event.position,
                    initial: fraction,
                    current: fraction,
                });
            }),
        )
        .child(overlay_body(
            settings,
            content,
            (Some(sample_balance), Some(sample != Sample::Live)),
        ));
    div()
        .id("overlay-landscape")
        .relative()
        .overflow_hidden()
        .rounded_lg()
        .h(px(128.))
        .flex_none()
        .child(crate::studio::layer("landscape.png", 0.5, 0.5, 1., 1.))
        .child(
            div()
                .absolute()
                .left_1()
                .top_1()
                .right(px(w + 4.))
                .bottom(px(h + 4.))
                .child(
                    gpui::canvas(
                        move |bounds, _, _| {
                            measured.set([
                                f32::from(bounds.size.width).max(1.),
                                f32::from(bounds.size.height).max(1.),
                            ])
                        },
                        |_, _, _, _| {},
                    )
                    .absolute()
                    .inset_0(),
                )
                .child(sample_box),
        )
        .on_mouse_move(
            cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                let Some(drag) = &mut this.overlay_drag else {
                    return;
                };
                if event.pressed_button != Some(gpui::MouseButton::Left) {
                    this.overlay_drag = None;
                    cx.notify();
                    return;
                }
                let delta = event.position - drag.start;
                let shifts = [f32::from(delta.x), f32::from(delta.y)];
                drag.current = std::array::from_fn(|i| {
                    (drag.initial[i] + shifts[i] / size.get()[i]).clamp(0., 1.)
                });
                cx.notify();
            }),
        )
        .on_mouse_up(gpui::MouseButton::Left, cx.listener(finish))
        .on_mouse_up_out(gpui::MouseButton::Left, cx.listener(finish))
}

impl PlacementDrag {
    fn fraction(self) -> [f32; 2] {
        self.current
    }
}

#[test]
fn overlay_drag_uses_nearest_corner_and_clamps_large_displays() {
    use crate::OverlayCorner::*;
    assert!(matches!(
        placement([0.75, 0.1], [800., 500.]),
        (TopRight, [200, 50])
    ));
    assert!(matches!(
        placement([0., 1.], [800., 500.]),
        (BottomLeft, [0, 0])
    ));
    assert_eq!(placement([0.5, 0.5], [10000., 10000.]).1, [4096, 4096]);
}

impl Render for Overlay {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let state = self.view.read(cx);
        overlay_body(
            OverlaySettings {
                style: self.style,
                ..state.overlay
            },
            self.content,
            if matches!(self.content, Content::Preview | Content::PreviewBadge) {
                (
                    Some(state.sample_balance()),
                    Some(state.overlay_sample != Sample::Live),
                )
            } else {
                state.headset_controls
            },
        )
    }
}

fn overlay_body(
    settings: OverlaySettings,
    content: Content,
    controls: (Option<u8>, Option<bool>),
) -> gpui::Div {
    let (balance, muted) = controls;
    let opacity = f32::from(settings.opacity) / f32::from(OverlaySettings::MAX_OPACITY);
    let translucent = settings.opacity < OverlaySettings::default().opacity;
    let amber = rgb(MODE_PAUSED);
    let glass = settings.style == OverlayStyle::Glass;
    let panel = |panel: gpui::Div| {
        panel
            .rounded_lg()
            .border_1()
            .border_color(if glass {
                rgb(SAGE).alpha(0.55)
            } else {
                rgb(DUST).alpha(0.24)
            })
            .bg(rgb(DEEP).alpha(opacity))
            .when(glass, |d| d.rounded_xl())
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
    let row = div()
        .size_full()
        .flex()
        .items_center()
        .gap_2()
        .text_color(rgb(DUST));
    if let Content::Battery(level, _) | Content::Charging(level) = content {
        let charging = matches!(content, Content::Charging(_));
        let label = match (matches!(content, Content::Battery(_, true)), level) {
            _ if charging => "Charging",
            (true, 0..=5) => "Battery critical",
            (true, _) => "Low battery",
            _ => "Headset battery",
        };
        let color = gpui::rgb(match level {
            0..=5 => 0xff8585,
            6..=20 => 0xffca73,
            _ => 0xffffff,
        });
        return panel(row.justify_center())
            .bg(gpui::rgb(0x0c131d).alpha(opacity))
            .border_color(gpui::rgb(0xffffff).alpha(0.19))
            .text_color(gpui::rgb(0xffffff))
            .child(crate::studio::battery_symbol(level, color, charging))
            .child(
                div()
                    .id("overlay-battery")
                    .role(Role::Status)
                    .aria_label(format!("{label} {level}%"))
                    .text_size(px(15.))
                    .font_weight(gpui::FontWeight::SEMIBOLD)
                    .child(format!("{level}%")),
            )
            .when(settings.enabled && muted == Some(true), |row| {
                row.child(mic)
            });
    }
    if matches!(content, Content::MutedMic | Content::PreviewBadge) {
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
    let meter = match settings.style {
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
        OverlayStyle::Glass => {
            let value = |game: bool| {
                balance.map_or_else(
                    || "—".to_owned(),
                    |step| {
                        let chat = step.min(20) * 5;
                        format!("{}%", if game { 100 - chat } else { chat })
                    },
                )
            };
            meter
                .flex_col()
                .justify_center()
                .gap_1()
                .child(
                    div()
                        .flex()
                        .w_full()
                        .justify_between()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child(format!("Game {}", value(true)))
                        .child(format!("{} Chat", value(false))),
                )
                .child(
                    div()
                        .flex()
                        .w_full()
                        .items_center()
                        .gap(px(2.))
                        .children((0..=20).map(|i| {
                            let marker = balance == Some(20 - i);
                            div()
                                .flex_1()
                                .rounded_sm()
                                .h(px(if marker { 14. } else { 6. }))
                                .bg(if marker {
                                    rgb(DUST)
                                } else if balance.is_some_and(|v| v < 20 - i) {
                                    rgb(SAGE)
                                } else {
                                    rgb(DUST).alpha(0.25)
                                })
                        })),
                )
        }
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
                        .child(
                            div()
                                .text_base()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(SAGE))
                                .child(
                                    value.map_or_else(|| "—".into(), |value| format!("{value}%")),
                                ),
                        )
                        .child(div().text_xs().child(label))
                }))
        }
    };
    if settings.style == OverlayStyle::Split {
        row.child(panel(div().h_full().flex().flex_1().items_center().px_2()).child(meter))
            .child(panel(div().h_full().flex().items_center().px_2()).child(mic))
    } else {
        panel(row.px_2()).child(meter).child(mic)
    }
}
