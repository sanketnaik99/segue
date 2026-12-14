use gpui::{Div, ElementId, Role, Stateful, Svg, div, prelude::*, px, rgb, svg};

pub(crate) const DEEP: u32 = 0x203c34;
pub(crate) const PINE: u32 = 0x344e41;
pub(crate) const SAGE: u32 = 0xa3b18a;
pub(crate) const DUST: u32 = 0xdad7cd;
pub(crate) const HUNTER: u32 = 0x3a5a40;
pub(crate) const FERN: u32 = 0x588157;
#[cfg(windows)]
pub(crate) const MODE_ON: u32 = 0xb5d69b;
#[cfg(windows)]
pub(crate) const MODE_OFF: u32 = 0x91a39a;
#[cfg(windows)]
pub(crate) const MODE_PAUSED: u32 = 0xe9c38b;
pub(super) const HUNTER_HOVER: u32 = 0x406449;

pub(crate) fn surface<T: Styled>(element: T, background: u32) -> T {
    element.bg(rgb(background)).text_color(rgb(DUST)).text_sm()
}

pub(crate) fn caption() -> Div {
    div().text_xs()
}

pub(crate) fn icon(data: &'static [u8], size: f32) -> Svg {
    svg()
        .data(data)
        .size(px(size))
        .text_color(rgb(DUST))
        .flex_none()
}

pub(crate) fn action_row() -> Div {
    div().flex().items_center().gap_2()
}

pub(crate) fn control_frame(id: impl Into<ElementId>) -> Stateful<Div> {
    div()
        .id(id)
        .rounded_md()
        .border_1()
        .border_color(gpui::transparent_black())
}

pub(crate) fn interactive(element: Stateful<Div>, focus: u32) -> Stateful<Div> {
    element
        .cursor_pointer()
        .focus_visible(move |s| s.border_color(rgb(focus)))
        .active(|s| s.opacity(0.84))
}

#[derive(Clone, Copy)]
pub(crate) enum ButtonStyle {
    Secondary,
    Primary,
    Quiet,
    Selected,
}

pub(crate) fn button(id: &'static str, label: &'static str) -> Stateful<Div> {
    styled_button(id, label, ButtonStyle::Secondary)
}

pub(crate) fn styled_button(
    id: &'static str,
    label: &'static str,
    style: ButtonStyle,
) -> Stateful<Div> {
    use ButtonStyle::*;
    let (base, hover, text, focus) = match style {
        Secondary => (rgb(HUNTER), rgb(HUNTER_HOVER), DUST, DUST),
        Primary => (
            rgb(DUST),
            rgb(DUST).blend(rgb(SAGE).alpha(0.25)),
            PINE,
            DEEP,
        ),
        Quiet => (gpui::rgba(0), rgb(SAGE).alpha(0.14), DUST, DUST),
        Selected => (
            rgb(SAGE),
            rgb(SAGE).blend(rgb(DUST).alpha(0.25)),
            DEEP,
            DEEP,
        ),
    };
    interactive(control_frame(id), focus)
        .role(Role::Button)
        .aria_label(label)
        .tab_index(0)
        .px_4()
        .py_2()
        .bg(base)
        .text_color(rgb(text))
        .hover(move |s| s.bg(hover))
        .child(label)
}

pub(crate) fn device_field(id: impl Into<ElementId>, expanded: bool) -> Stateful<Div> {
    interactive(control_frame(id), DUST)
        .role(Role::Button)
        .flex()
        .items_center()
        .gap_2()
        .p_3()
        .border_color(rgb(if expanded { DUST } else { FERN }))
        .bg(rgb(HUNTER))
        .hover(|s| s.bg(rgb(HUNTER_HOVER)))
}

pub(crate) fn device_option(
    id: impl Into<ElementId>,
    selected: bool,
    enabled: bool,
) -> Stateful<Div> {
    let row = control_frame(id)
        .flex()
        .items_center()
        .gap_3()
        .p_3()
        .when(selected && enabled, |s| s.bg(rgb(HUNTER)));
    if enabled {
        interactive(row, DUST)
            .role(Role::ListBoxOption)
            .aria_selected(selected)
            .hover(|s| s.bg(rgb(PINE)))
    } else {
        // GPUI 0.3 has no disabled state for a list box option.
        row.role(Role::Label).text_color(rgb(SAGE))
    }
}
