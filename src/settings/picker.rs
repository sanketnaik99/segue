use super::*;
use gpui::{FocusHandle, ScrollHandle, rgba};

// Hold a stable list while open. Refresh dismisses it before replacing the snapshot.
pub struct Picker {
    pub(super) slot: usize,
    choices: Selection,
    rows: Vec<OptionRow>,
    focus: Vec<FocusHandle>,
    scroll: ScrollHandle,
}

struct OptionRow {
    id: String,
    name: String,
    hint: String,
    enabled: bool,
}

fn options(p: &Playback, choices: &Selection, slot: usize) -> Vec<OptionRow> {
    let mut rows: Vec<_> = p
        .devices
        .iter()
        .filter(|d| d.state == "active")
        .map(|d| {
            let id = Some(d.id.clone());
            let used = choices
                .iter()
                .enumerate()
                .find(|(i, other)| *i != slot && **other == id);
            let available = p.available(&d.id);
            let hint = if !available {
                "Ambiguous".into()
            } else if let Some((other, _)) = used {
                format!("Used for {}", TARGETS[other])
            } else if id == choices[slot] {
                "Selected".into()
            } else if p.defaults.contains(&id) {
                "Windows default".into()
            } else {
                String::new()
            };
            OptionRow {
                id: d.id.clone(),
                name: if available {
                    label(p, &id)
                } else {
                    d.name.clone()
                },
                hint,
                enabled: available && used.is_none(),
            }
        })
        .collect();
    rows.sort_by_key(|row| (!row.enabled, choices[slot].as_ref() != Some(&row.id)));
    rows
}

impl Picker {
    pub(super) fn new(
        slot: usize,
        p: &Playback,
        choices: Selection,
        window: &mut Window,
        cx: &mut Context<Preview>,
    ) -> Self {
        let rows = options(p, &choices, slot);
        let count = rows.iter().filter(|row| row.enabled).count()
            + usize::from(choices[slot].is_some())
            + 1;
        let focus: Vec<_> = (0..count).map(|_| cx.focus_handle()).collect();
        window.focus(&focus[0], cx);
        Self {
            slot,
            choices,
            rows,
            focus,
            scroll: ScrollHandle::new(),
        }
    }

    pub fn navigate(
        &self,
        event: &gpui::KeyDownEvent,
        window: &mut Window,
        cx: &mut Context<Preview>,
    ) -> bool {
        let count = self.focus.len();
        let current = self
            .focus
            .iter()
            .position(|handle| handle.is_focused(window))
            .unwrap_or(0);
        let next = match event.keystroke.key.as_str() {
            "tab" if event.keystroke.modifiers.shift => (current + count - 1) % count,
            "tab" => (current + 1) % count,
            "up" | "down" | "home" | "end" => {
                let n = self.rows.iter().take_while(|row| row.enabled).count();
                if n == 0 {
                    return true;
                }
                match event.keystroke.key.as_str() {
                    "home" => 0,
                    "end" => n - 1,
                    "up" if current == 0 || current >= n => n - 1,
                    "up" => current - 1,
                    _ if current >= n => 0,
                    _ => (current + 1) % n,
                }
            }
            _ => return false,
        };
        if next < self.rows.len() && self.rows[next].enabled {
            self.scroll.scroll_to_item(next);
        }
        window.focus(&self.focus[next], cx);
        cx.notify();
        true
    }

    pub(super) fn render(&self, window: &Window, cx: &mut Context<Preview>) -> Div {
        let i = self.slot;
        let title = ["Games & media", "Voice calls", "Speakers"][i];
        let help = [
            "Choose the headset’s Game output.",
            "Choose the headset’s Chat output.",
            "Choose where audio plays when your headset is off.",
        ][i];
        let mut list = div()
            .id("device-list")
            .role(gpui::Role::ListBox)
            .aria_label(title)
            .track_scroll(&self.scroll)
            .overflow_y_scroll()
            .max_h(px(
                (f32::from(window.viewport_size().height) - 275.).clamp(120., 340.)
            ))
            .min_h_0();
        let mut handles = self.focus.iter();
        for (index, row) in self.rows.iter().enumerate() {
            let selected = self.choices[i].as_ref() == Some(&row.id);
            let mut item = div()
                .id(("device", index))
                .role(gpui::Role::ListBoxOption)
                .aria_selected(selected)
                .aria_label(format!("{} {}", row.name, row.hint))
                .flex()
                .items_center()
                .gap_3()
                .rounded_md()
                .border_1()
                .border_color(gpui::transparent_black())
                .px_3()
                .py_3()
                .when(selected, |s| s.bg(rgb(HUNTER)))
                .child(div().w(px(16.)).text_color(rgb(DUST)).child(if selected {
                    "✓"
                } else {
                    ""
                }))
                .child(div().flex_1().min_w_0().child(row.name.clone()))
                .child(div().text_xs().child(row.hint.clone()));
            if row.enabled {
                let mut next = self.choices.clone();
                next[i] = Some(row.id.clone());
                item = item
                    .track_focus(handles.next().unwrap())
                    .cursor_pointer()
                    .hover(|s| s.bg(rgb(PINE)))
                    .focus_visible(|s| s.border_color(rgb(DUST)))
                    .active(|s| s.opacity(0.8))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        if !selected {
                            this.edit_choices(next.clone());
                        }
                        this.close_picker(window, cx);
                    }));
            } else {
                item = item.text_color(rgb(SAGE));
            }
            list = list.child(item);
        }
        if !self.rows.iter().any(|row| row.enabled) {
            list = list.child(div().p_3().child(
                "No available outputs. Free an assignment or connect a device and refresh.",
            ));
        }
        let mut footer = div()
            .flex()
            .items_center()
            .pt_3()
            .mt_2()
            .border_t_1()
            .border_color(rgb(FERN));
        if self.choices[i].is_some() {
            let mut cleared = self.choices.clone();
            cleared[i] = None;
            footer = footer.child(
                button("clear", "Clear selection")
                    .track_focus(handles.next().unwrap())
                    .bg(gpui::transparent_black())
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.edit_choices(cleared.clone());
                        this.close_picker(window, cx);
                    })),
            );
        }
        footer = footer.child(div().flex_1()).child(
            button("cancel", "Cancel")
                .track_focus(handles.next().unwrap())
                .on_click(cx.listener(|this, _, window, cx| this.close_picker(window, cx))),
        );
        let card = div()
            .id("chooser")
            .role(gpui::Role::Dialog)
            .aria_label(title)
            .occlude()
            .w(px(520.))
            .p_4()
            .rounded_xl()
            .shadow_lg()
            .border_1()
            .border_color(rgb(FERN))
            .bg(rgb(DEEP))
            .child(
                div()
                    .px_3()
                    .pb_3()
                    .child(div().text_xl().child(title))
                    .child(div().mt_1().child(help)),
            )
            .child(list)
            .child(footer);
        div()
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .child(
                div()
                    .id("scrim")
                    .absolute()
                    .inset_0()
                    .occlude()
                    .bg(rgba(0x07171199))
                    .on_click(cx.listener(|this, _, window, cx| this.close_picker(window, cx))),
            )
            .child(reveal(div().child(card), ("picker", i), 145))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn available_devices_lead_and_reserved_devices_are_disabled() {
        let (p, _) = Preview::setup_preview().snapshot.unwrap().unwrap();
        let choices = suggestions(&p, &Selection::default());
        let rows = options(&p, &choices, 2);
        assert_eq!(rows[0].hint, "Windows default");
        assert_ne!(rows[1].name, rows[2].name);
        assert!(rows[..3].iter().all(|r| r.enabled));
        assert!(rows[3..].iter().all(|r| !r.enabled));
        assert_eq!(rows[3].hint, "Used for Game");
        assert_eq!(rows[4].hint, "Used for Chat");
    }

    #[test]
    fn selected_device_leads_unless_ambiguous() {
        let (mut p, _) = Preview::setup_preview().snapshot.unwrap().unwrap();
        let choices = ["0", "1", "4"].map(|s| Some(s.to_owned()));
        let rows = options(&p, &choices, 2);
        assert_eq!(rows[0].id, "4");
        assert_eq!(rows[0].hint, "Selected");
        p.devices[3].id = "4".into();
        p.devices[2].state = "disabled";
        let rows = options(&p, &choices, 2);
        assert!(rows.iter().all(|r| !r.enabled && r.id != "2"));
    }
}
