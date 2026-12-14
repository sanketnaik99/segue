use super::*;
use gpui::{Role, Toggled, svg};

macro_rules! line_icon {
    ($shapes:literal) => {
        concat!(r#"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="black" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round">"#, $shapes, "</svg>").as_bytes()
    };
}
pub(crate) const GEAR: &[u8] = line_icon!(
    r#"<path d="M10 2h4l.6 2.6 2.1 1.2 2.6-.7 2 3.5-1.9 1.9v3l1.9 1.9-2 3.5-2.6-.7-2.1 1.2L14 22h-4l-.6-2.6-2.1-1.2-2.6.7-2-3.5 1.9-1.9v-3L2.7 8.6l2-3.5 2.6.7 2.1-1.2Z"/><circle cx="12" cy="12" r="3.4"/>"#
);
const REFRESH: &[u8] = line_icon!(r#"<path d="M20 10a8 8 0 1 0-.9 6M20 4v6h-6"/>"#);
pub(super) const GAME: &[u8] = line_icon!(
    r#"<path d="M8 5h8q4 0 5 6l1 6q0 4-3.5 2L15 16H9l-3.5 3Q2 21 2 17l1-6q1-6 5-6Z M6 11h4 M8 9v4 M15 12h.2 M18 10h.2"/>"#
);
pub(super) const MIC: &[u8] = line_icon!(
    r#"<rect x="9" y="2" width="6" height="12" rx="3"/><path d="M5 11a7 7 0 0 0 14 0 M12 18v4 M9 22h6"/>"#
);
pub(crate) const NEXT: &[u8] = line_icon!(r#"<path d="m9 5 7 7-7 7"/>"#);
const LINK: &[u8] = line_icon!(
    r#"<path d="M2 8q10-9 20 0 M5.5 12q6.5-6 13 0 M9 16q3-3 6 0"/><circle cx="12" cy="19.5" r="1" fill="black"/>"#
);
const OFFLINE: &[u8] = line_icon!(
    r#"<path d="M2 8q7-6 15-3 M5.5 12q4-4 7-3 M17 11l1.5 1 M13.5 15l1.5 1 M3 21 21 3"/><circle cx="12" cy="19.5" r="1" fill="black"/>"#
);
const UNKNOWN: &[u8] =
    line_icon!(r#"<circle cx="12" cy="12" r="9"/><path d="M9 9a3 3 0 1 1 4 3l-1 1v1 M12 17h.1"/>"#);

pub(crate) fn wireless_icon(link: ConnectionState) -> &'static [u8] {
    match link {
        ConnectionState::Connected => LINK,
        ConnectionState::Disconnected => OFFLINE,
        ConnectionState::Unknown => UNKNOWN,
    }
}

pub(super) fn divider() -> gpui::Div {
    div().flex_none().w(px(1.)).h(px(24.)).bg(rgb(FERN))
}

pub(super) struct Hint(pub(super) String);
impl Render for Hint {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .bg(rgb(DEEP))
            .text_color(rgb(DUST))
            .text_sm()
            .rounded_md()
            .px_3()
            .py_2()
            .shadow_md()
            .child(self.0.clone())
            .max_w(px(420.))
    }
}

#[derive(Default)]
struct Hover {
    inside: bool,
    motion: Transition<125>,
}

pub(crate) fn control<T: 'static>(
    window: &mut Window,
    cx: &mut Context<T>,
    id: &'static str,
    label: &'static str,
) -> gpui::Stateful<gpui::Div> {
    let hover = window.use_keyed_state(
        gpui::SharedString::from(format!("hover-{id}")),
        cx,
        |_, _| Hover::default(),
    );
    let reduced = cx.reduce_motion();
    let (amount, moving) = hover.update(cx, |state, _| {
        let target = if state.inside { 1. } else { 0. };
        let value = state
            .motion
            .frame(Some(target), std::time::Instant::now(), reduced)
            .unwrap_or(target);
        (value, value != target)
    });
    if moving {
        window.request_animation_frame();
    }
    div()
        .id(id)
        .tab_index(0)
        .role(Role::Button)
        .aria_label(label)
        .tooltip(move |_, cx| cx.new(|_| Hint(label.into())).into())
        .cursor_pointer()
        .flex()
        .items_center()
        .justify_center()
        .gap_2()
        .h(px(38.))
        .px_2()
        .rounded_md()
        .border_1()
        .border_color(gpui::transparent_black())
        .focus_visible(|s| s.border_color(rgb(DUST)))
        .bg(gpui::rgba(0xA3B18A00 | (amount * 36.) as u32))
        .on_hover(move |inside, window, cx| {
            hover.update(cx, |state, _| state.inside = *inside);
            window.refresh();
        })
        .active(|s| s.opacity(0.75))
}

impl Preview {
    pub fn header_actions(
        &self,
        window: &mut Window,
        details: bool,
        can_return: bool,
        cx: &mut Context<Self>,
    ) -> gpui::Div {
        let automatic = self.automatic();
        let target = if automatic { 1. } else { 0. };
        let motion = window.use_state(cx, |_, _| Transition::<170>::default());
        let reduced = cx.reduce_motion();
        let t = motion
            .update(cx, |state, _| {
                state.frame(Some(target), std::time::Instant::now(), reduced)
            })
            .unwrap_or(target);
        if t != target {
            window.request_animation_frame();
        }
        let mut actions = div().flex().items_center().gap_2();
        if self.simulated {
            if details {
                actions = actions.child("Preview");
            } else {
                let connected = matches!(self.snapshot, Some(Ok((_, ConnectionState::Connected))));
                actions = actions.child(
                    button(
                        "simulate",
                        if connected {
                            "Preview · Disconnect"
                        } else {
                            "Preview · Connect"
                        },
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.simulate_link();
                        cx.notify();
                    })),
                );
            }
        } else if !automatic && !self.busy {
            actions = actions.child(
                control(window, cx, "refresh", "Refresh devices")
                    .child(svg().text_color(rgb(DUST)).data(REFRESH).size_5())
                    .on_click(cx.listener(|this, _, _, cx| this.refresh(cx))),
            );
        }
        if !details {
            let track = div()
                .relative()
                .w(px(42.))
                .h(px(23.))
                .rounded_full()
                .bg(rgb(DEEP))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .rounded_full()
                        .bg(rgb(SAGE))
                        .opacity(t),
                )
                .child(
                    div()
                        .absolute()
                        .top(px(3.))
                        .left(px(3. + 19. * t))
                        .size(px(17.))
                        .rounded_full()
                        .bg(rgb(DUST))
                        .child(div().size_full().rounded_full().bg(rgb(PINE)).opacity(t)),
                );
            actions = actions
                .child(
                    control(
                        window,
                        cx,
                        "automatic",
                        if automatic {
                            "Stop automatic switching"
                        } else {
                            "Review outputs before enabling"
                        },
                    )
                    .role(Role::Switch)
                    .aria_label("Auto-switch")
                    .aria_toggled(if automatic {
                        Toggled::True
                    } else {
                        Toggled::False
                    })
                    .child("Auto-switch")
                    .child(track)
                    .on_click(cx.listener(|this, _, _, cx| {
                        if this.automatic() {
                            this.toggle(cx)
                        } else {
                            this.open_panel(settings::Panel::Outputs);
                            cx.notify()
                        }
                    })),
                )
                .child(divider())
                .child(
                    control(window, cx, "settings", "Settings")
                        .child(svg().text_color(rgb(DUST)).data(GEAR).size(px(22.)))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.open_panel(settings::Panel::Outputs);
                            cx.notify()
                        })),
                );
        } else if can_return {
            actions = actions.child(
                button(
                    "overview",
                    if self.draft.is_some() {
                        "Discard changes"
                    } else {
                        "Overview"
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.details = false;
                    this.draft = None;
                    this.picker = None;
                    cx.notify()
                })),
            );
        }
        actions
    }
}
