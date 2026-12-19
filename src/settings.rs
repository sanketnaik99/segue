use super::*;
use gpui::{Animation, AnimationExt, Div, img};
use std::time::Duration;

fn reveal(
    body: Div,
    key: (&'static str, usize),
    milliseconds: u64,
    reduced_motion: bool,
) -> gpui::AnyElement {
    if reduced_motion {
        return body.into_any_element();
    }
    body.with_animation(
        key,
        Animation::new(Duration::from_millis(milliseconds)).with_easing(gpui::ease_out_quint()),
        |view, t| view.relative().left(px(8. * (1. - t))).opacity(t),
    )
    .into_any_element()
}
use headset_switcher::Device;
mod picker;
pub use picker::Picker;

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Panel {
    #[default]
    Outputs,
    Roles,
    Preferences,
}

fn suggestions(p: &Playback, saved: &Selection) -> Selection {
    let mut result = saved.clone();
    for i in 0..2 {
        if result[i].is_some() {
            continue;
        }
        let expected = format!("Speakers (BlackShark V3 Pro XBOX - {})", TARGETS[i]);
        let mut candidates = p
            .devices
            .iter()
            .filter(|d| d.state == "active" && d.name.eq_ignore_ascii_case(&expected));
        if let Some(d) = candidates.next()
            && candidates.next().is_none()
            && p.available(&d.id)
            && !result.iter().flatten().any(|id| id == &d.id)
        {
            result[i] = Some(d.id.clone());
        }
    }
    result
}

fn label(p: &Playback, id: &Option<String>) -> String {
    let Some(id) = id else {
        return "Choose a device".into();
    };
    if !p.available(id) {
        return "Unavailable · Reconnect or choose again".into();
    }
    let device = p
        .devices
        .iter()
        .find(|d| d.id == *id && d.state == "active")
        .unwrap();
    if p.devices.iter().filter(|d| d.name == device.name).count() > 1 {
        let mut ids: Vec<_> = p
            .devices
            .iter()
            .filter(|d| d.name == device.name)
            .map(|d| &d.id)
            .collect();
        ids.sort();
        let index = ids.iter().position(|key| *key == id).unwrap() + 1;
        format!("{} · Device {index}", device.name)
    } else {
        device.name.clone()
    }
}

fn heading(title: &'static str, description: impl Into<String>) -> Div {
    div()
        .mb_4()
        .child(
            div()
                .id("settings-heading")
                .role(gpui::Role::Heading)
                .aria_level(1)
                .aria_label(title)
                .text_3xl()
                .child(title),
        )
        .child(div().mt_1().child(description.into()))
}

impl Preview {
    pub fn setup_preview() -> Self {
        let devices = [
            "Speakers (BlackShark V3 Pro XBOX - Game)",
            "Speakers (BlackShark V3 Pro XBOX - Chat)",
            "PreSonus Eris 3.5",
            "Display audio (High Definition Audio Device connected through the USB-C docking station)",
            "Display audio (High Definition Audio Device connected through the USB-C docking station)",
        ]
        .into_iter()
        .enumerate()
        .map(|(i, name)| Device {
            id: i.to_string(),
            name: name.into(),
            state: "active",
        })
        .collect();
        Self {
            simulated: true,
            snapshot: Some(Ok((
                Playback {
                    devices,
                    defaults: std::array::from_fn(|_| Some("2".into())),
                },
                ConnectionState::Connected,
            ))),
            ..Default::default()
        }
    }
    fn edit_choices(&mut self, next: Selection) {
        // Preserve explicit clears on first run, even when both suggested roles
        // have been cleared. Saved setups can return to a clean state.
        let configured = self.selected.iter().all(Option::is_some);
        self.draft = (!configured || next != self.selected).then_some(next);
    }

    pub fn close_picker(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(picker) = self.picker.take()
            && let Some(handles) = &self.picker_focus
        {
            window.focus(&handles[picker.slot], cx);
        }
        cx.notify();
    }

    pub fn open_panel(&mut self, panel: Panel) {
        self.details = true;
        self.panel = panel;
        self.picker = None;
        self.theme_dropdown_open = false;
        #[cfg(windows)]
        {
            self.overlay_preview_until = None;
        }
    }
    fn confirm(&mut self, enable: bool, cx: &mut Context<Self>) {
        if self.busy || self.automatic() {
            return;
        }
        let Some(Ok((p, _))) = &self.snapshot else {
            return;
        };
        let choices = self
            .draft
            .clone()
            .unwrap_or_else(|| suggestions(p, &self.selected));
        if !ready(p, &choices) {
            return;
        }
        if !self.simulated
            && let Err(e) = settings_path().and_then(|path| save(&path, &choices))
        {
            self.warning = Some(format!("Could not save outputs. {e}"));
            cx.notify();
            return;
        }
        self.warning = None;
        self.failure = None;
        self.selected = choices;
        self.draft = None;
        self.picker = None;
        self.details = false;
        if enable {
            self.toggle(cx);
        } else {
            self.refresh(cx);
        }
        cx.notify()
    }

    pub fn settings(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let mut rail = div()
            .w(px(190.))
            .flex_none()
            .flex()
            .flex_col()
            .p_4()
            .gap_2()
            .bg(rgb(DEEP))
            .child(
                caption()
                    .mt_2()
                    .mb_2()
                    .text_color(rgb(SAGE))
                    .child("S E T T I N G S"),
            );
        for (id, title, panel) in [
            ("outputs", "Audio outputs", Panel::Outputs),
            ("roles", "Output details", Panel::Roles),
            ("prefs", "Preferences", Panel::Preferences),
        ] {
            rail = rail.child(
                styled_button(
                    id,
                    title,
                    if self.panel == panel {
                        ButtonStyle::Selected
                    } else {
                        ButtonStyle::Quiet
                    },
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.open_panel(panel);
                    cx.notify()
                })),
            );
        }
        let data = self.snapshot.as_ref().and_then(|r| r.as_ref().ok());
        let status = match data.map(|(_, l)| l) {
            Some(ConnectionState::Connected) => "Headset connected",
            Some(ConnectionState::Disconnected) => "Headset disconnected",
            Some(ConnectionState::Unknown) => "Link unknown",
            None => "Checking devices",
        };
        rail = rail
            .child(div().flex_1())
            .child(img(raster("headset", 144., window)).w_full().h(px(144.)))
            .child(div().text_center().text_sm().child(status));
        let page = div()
            .id(("settings-page", self.panel as usize))
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .p_6();
        let body = if self.panel == Panel::Preferences {
            self.preferences(cx)
        } else if let Some((p, link)) = data {
            let choices = self
                .draft
                .clone()
                .unwrap_or_else(|| suggestions(p, &self.selected));
            if self.panel == Panel::Roles {
                roles(p, *link, &choices)
            } else {
                self.outputs(p, *link, &choices, cx)
            }
        } else {
            let error = self.snapshot.as_ref().and_then(|s| s.as_ref().err());
            heading(
                "Audio outputs",
                error.map_or("Reading playback devices…".into(), |e| {
                    format!("Playback unavailable. {e}")
                }),
            )
        };
        div()
            .flex()
            .flex_1()
            .min_h_0()
            .child(rail)
            .relative()
            .child(page.child(reveal(
                body,
                ("panel", self.panel as usize),
                180,
                cx.reduce_motion(),
            )))
            .children(self.picker.as_ref().map(|picker| picker.render(window, cx)))
    }

    fn outputs(
        &self,
        p: &Playback,
        link: ConnectionState,
        choices: &Selection,
        cx: &mut Context<Self>,
    ) -> Div {
        let automatic = self.automatic();
        let setup = self.selected.iter().any(Option::is_none);
        let valid = ready(p, choices);
        let mut body = div().child(heading(
            if setup {
                "Set up your audio"
            } else {
                "Audio outputs"
            },
            if automatic {
                "Stop auto-switch to edit devices. Windows keeps the current defaults."
            } else {
                "Choose where games and calls play when your headset connects or disconnects."
            },
        ));
        for (i, description) in ["Games & media", "Voice calls", "Headset off"]
            .iter()
            .enumerate()
        {
            let expanded = self.picker.as_ref().is_some_and(|picker| picker.slot == i);
            let mut row = div()
                .flex()
                .items_center()
                .gap_3()
                .py_3()
                .border_t_1()
                .border_color(rgb(FERN))
                .child(
                    div()
                        .w(px(116.))
                        .flex_none()
                        .child(div().text_lg().child(TARGETS[i]))
                        .child(caption().child(*description)),
                );
            let suggestion =
                self.draft.is_none() && self.selected[i].is_none() && choices[i].is_some();
            let value = div()
                .flex_1()
                .min_w_0()
                .child(label(p, &choices[i]))
                .when(suggestion, |s| s.child(caption().child("Suggested")));
            if automatic {
                row = row.child(value)
            } else {
                row = row.child(
                    device_field(("choose", i), expanded)
                        .aria_expanded(expanded)
                        .aria_label(format!("{} · {}", TARGETS[i], label(p, &choices[i])))
                        .track_focus(&self.picker_focus.as_ref().unwrap()[i])
                        .flex_1()
                        .min_w_0()
                        .child(value)
                        .child(div().text_lg().child("›"))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if let Some(Ok((p, _))) = &this.snapshot {
                                let choices = this
                                    .draft
                                    .clone()
                                    .unwrap_or_else(|| suggestions(p, &this.selected));
                                this.picker = Some(Picker::new(i, p, choices, window, cx));
                            }
                            cx.notify()
                        })),
                );
            }
            body = body.child(row);
        }
        let message = match p.preview(link, choices) {
            Err(e) => format!("Switching paused · {e}"),
            Ok(_) if !valid && !automatic => {
                "Choose three distinct active devices to continue.".into()
            }
            Ok(_) if automatic => {
                "Auto-switch is on. Segue checks the headset every three seconds.".into()
            }
            Ok(changes) if changes.iter().all(Option::is_none) => {
                "Windows defaults already match. Auto-switch follows future headset changes.".into()
            }
            Ok(_) if link == ConnectionState::Connected => {
                "Enabling now sends games and media to Game and calls to Chat.".into()
            }
            Ok(_) => "Enabling now sends games, media and calls to Speakers.".into(),
        };
        body = body.child(
            div()
                .mt_2()
                .py_3()
                .border_t_1()
                .border_color(rgb(FERN))
                .child(message),
        );
        let mut actions = action_row().flex_wrap().mt_2();
        if automatic {
            actions = actions.child(
                button("stop", "Stop auto-switch")
                    .on_click(cx.listener(|this, _, _, cx| this.toggle(cx))),
            )
        } else if valid {
            actions = actions
                .child(
                    styled_button("enable", "Save & enable auto-switch", ButtonStyle::Primary)
                        .on_click(cx.listener(|this, _, _, cx| this.confirm(true, cx))),
                )
                .child(
                    button("save", "Save only")
                        .on_click(cx.listener(|this, _, _, cx| this.confirm(false, cx))),
                );
        }
        if self.draft.is_some() && !automatic {
            actions = actions.child(
                button(
                    "reset",
                    if setup {
                        "Reset suggestions"
                    } else {
                        "Undo edits"
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.draft = None;
                    this.picker = None;
                    cx.notify();
                })),
            );
        }
        body.child(actions)
    }

    #[cfg(windows)]
    fn overlay_preferences(&self, cx: &mut Context<Self>) -> Div {
        let settings = self.overlay;
        let corners = [
            (OverlayCorner::TopLeft, "overlay-top-left", "Top left"),
            (OverlayCorner::TopRight, "overlay-top-right", "Top right"),
            (
                OverlayCorner::BottomLeft,
                "overlay-bottom-left",
                "Bottom left",
            ),
            (
                OverlayCorner::BottomRight,
                "overlay-bottom-right",
                "Bottom right",
            ),
        ];
        let [right, bottom] = settings.corner.far_edges();
        let horizontal = if right { "Right offset" } else { "Left offset" };
        let vertical = if bottom {
            "Bottom offset"
        } else {
            "Top offset"
        };
        let adjusters = [
            (
                horizontal,
                "px",
                settings.offsets[0],
                0..=OverlaySettings::MAX_OFFSET,
                ["overlay-x-less", "overlay-x-more"],
            ),
            (
                vertical,
                "px",
                settings.offsets[1],
                0..=OverlaySettings::MAX_OFFSET,
                ["overlay-y-less", "overlay-y-more"],
            ),
            (
                "Background opacity",
                "%",
                settings.opacity,
                OverlaySettings::MIN_OPACITY..=OverlaySettings::MAX_OPACITY,
                ["overlay-opacity-less", "overlay-opacity-more"],
            ),
        ];
        div()
            .mt_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(div().child("Screen corner"))
            .child(
                div()
                    .flex()
                    .flex_wrap()
                    .gap_2()
                    .children(corners.map(|(corner, id, label)| {
                        let selected = corner == settings.corner;
                        styled_button(
                            id,
                            label,
                            if selected {
                                ButtonStyle::Selected
                            } else {
                                ButtonStyle::Secondary
                            },
                        )
                        .aria_toggled(if selected {
                            gpui::Toggled::True
                        } else {
                            gpui::Toggled::False
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.set_overlay(
                                OverlaySettings {
                                    corner,
                                    ..this.overlay
                                },
                                cx,
                            );
                        }))
                    })),
            )
            .child(div().child("Shift-click to adjust by 10."))
            .children(adjusters.into_iter().enumerate().map(
                |(index, (label, unit, value, range, ids))| {
                    let [decrease, increase] = [-1, 1].map(|direction| {
                        let (id, symbol, action) = if direction < 0 {
                            (ids[0], "−", "Decrease")
                        } else {
                            (ids[1], "+", "Increase")
                        };
                        let range = range.clone();
                        button(id, symbol)
                            .aria_label(format!("{action} {label}"))
                            .on_click(cx.listener(move |this, event: &gpui::ClickEvent, _, cx| {
                                let mut next = this.overlay;
                                let field = if index < 2 {
                                    &mut next.offsets[index]
                                } else {
                                    &mut next.opacity
                                };
                                let step = if event.modifiers().shift { 10 } else { 1 };
                                let value = field
                                    .saturating_add_signed(direction * step)
                                    .clamp(*range.start(), *range.end());
                                if value != *field {
                                    *field = value;
                                    this.set_overlay(next, cx);
                                }
                            }))
                    });
                    div()
                        .flex()
                        .items_center()
                        .gap_2()
                        .child(div().flex_1().child(format!("{label} · {value} {unit}")))
                        .child(decrease)
                        .child(increase)
                },
            ))
            .child(
                action_row()
                    .flex_wrap()
                    .child(
                        button("overlay-preview", "Preview overlay").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.overlay_preview_until =
                                    Some(std::time::Instant::now() + Duration::from_secs(8));
                                cx.notify();
                            },
                        )),
                    )
                    .child(
                        button("overlay-reset", "Reset overlay appearance").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.set_overlay(
                                    OverlaySettings {
                                        enabled: this.overlay.enabled,
                                        ..OverlaySettings::default()
                                    },
                                    cx,
                                );
                            },
                        )),
                    ),
            )
    }

    fn preferences(&self, cx: &mut Context<Self>) -> Div {
        let active = Theme::active();
        let expanded = self.theme_dropdown_open;
        let focus = self.theme_focus.as_ref().unwrap();
        let page = div()
            .child(heading(
                "Preferences",
                "Manage how Segue runs in the background.",
            ))
            .child(div().text_lg().child("Theme"))
            .child(
                div()
                    .id("theme-dropdown")
                    .mt_2()
                    .mb_4()
                    .max_w(px(360.))
                    .child(
                        device_field("theme-trigger", expanded)
                            .track_focus(focus)
                            .aria_label(format!("Theme, {}", active.label()))
                            .aria_expanded(expanded)
                            .child(div().flex_1().child(active.label()))
                            .child(if expanded { "▴" } else { "▾" })
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.theme_dropdown_open = !this.theme_dropdown_open;
                                cx.notify();
                            })),
                    )
                    .when(expanded, |dropdown| {
                        dropdown
                            .on_mouse_down_out(cx.listener(|this, _, _, cx| {
                                this.theme_dropdown_open = false;
                                cx.notify();
                            }))
                            .on_key_down(cx.listener(
                                |this, event: &gpui::KeyDownEvent, window, cx| {
                                    if event.keystroke.key == "escape" {
                                        this.theme_dropdown_open = false;
                                        window.focus(this.theme_focus.as_ref().unwrap(), cx);
                                        cx.stop_propagation();
                                        cx.notify();
                                    }
                                },
                            ))
                            .child(
                                div()
                                    .id("theme-options")
                                    .role(gpui::Role::ListBox)
                                    .aria_label("Themes")
                                    .mt_1()
                                    .p_1()
                                    .rounded_lg()
                                    .border_1()
                                    .border_color(rgb(FERN))
                                    .bg(rgb(DEEP))
                                    .children(Theme::ALL.map(|theme| {
                                        device_option(theme.id(), theme == active, true)
                                            .aria_label(theme.label())
                                            .tab_index(0)
                                            .child(theme.label())
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.theme_dropdown_open = false;
                                                window
                                                    .focus(this.theme_focus.as_ref().unwrap(), cx);
                                                this.set_theme(theme, cx);
                                            }))
                                    })),
                            )
                    }),
            )
            .children(self.theme_error.clone());
        #[cfg(windows)]
        let page = page
            .child(
                preference_switch("startup", "Launch at Windows sign-in", self.startup)
                    .mt_4()
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_startup(cx))),
            )
            .child(div().child("Starts quietly with automatic switching using your saved outputs."))
            .children(self.startup_error.clone())
            .child(
                div()
                    .mt_6()
                    .pt_4()
                    .border_t_1()
                    .border_color(rgb(FERN))
                    .child(
                        preference_switch("overlay", "Game/Chat overlay", self.overlay.enabled)
                            .on_click(cx.listener(|this, _, _, cx| this.set_overlay(OverlaySettings { enabled: !this.overlay.enabled, ..this.overlay }, cx))),
                    ),
            )
            .child(div().child(
                "Briefly shows balance changes and keeps the mute badge visible while the mic is muted.",
            ))
            .child(self.overlay_preferences(cx))
            .children(self.overlay_error.clone());
        page
    .child(div().mt_6().pt_4().border_t_1().border_color(rgb(FERN)).text_lg().child("System tray"))
    .child(div().mt_2().child("Closing the window keeps Segue running. Double-click the tray icon to reopen it, or choose Quit to end this session."))
    }
}

pub fn ready(p: &Playback, choices: &Selection) -> bool {
    [ConnectionState::Connected, ConnectionState::Disconnected]
        .into_iter()
        .all(|link| p.preview(link, choices).is_ok())
}

fn roles(p: &Playback, link: ConnectionState, choices: &Selection) -> Div {
    let result = p.preview(link, choices);
    let mut body = div().child(heading(
        "Output details",
        "Compare Windows defaults with the proposed outputs for this headset state.",
    ));
    if let Err(reason) = &result {
        body = body.child(format!("Paused · {reason}"))
    }
    for (i, role) in ROLES.iter().enumerate() {
        let next = match &result {
            Err(_) => "Paused".into(),
            Ok(changes) if changes[i].is_none() => "No change".into(),
            Ok(changes) => label(p, &changes[i]),
        };
        let current = if p.defaults[i].is_none() {
            "No default".into()
        } else {
            label(p, &p.defaults[i])
        };
        body = body.child(
            div()
                .mt_3()
                .pt_3()
                .border_t_1()
                .border_color(rgb(FERN))
                .child(div().text_lg().child(*role))
                .child(format!("Current · {current}"))
                .child(format!("Proposed · {next}")),
        );
    }
    body
}

#[cfg(test)]
mod tests {
    use super::*;
    fn fixture() -> Playback {
        Preview::setup_preview().snapshot.unwrap().unwrap().0
    }
    #[test]
    fn only_unique_headset_outputs_are_suggested() {
        let mut p = fixture();
        let empty = Selection::default();
        let mut choices = suggestions(&p, &empty);
        assert_eq!(choices, [Some("0".into()), Some("1".into()), None]);
        assert!(!ready(&p, &choices));
        choices[2] = Some("2".into());
        assert!(ready(&p, &choices));
        p.devices[3].name = p.devices[0].name.clone();
        assert_eq!(suggestions(&p, &empty)[0], None);
        assert_eq!(suggestions(&p, &choices), choices);
        p.devices.remove(2);
        assert!(!ready(&p, &choices));
        assert_eq!(suggestions(&p, &choices), choices);
    }

    #[test]
    fn reversing_an_edit_restores_saved_state() {
        let mut view = Preview::setup_preview();
        view.selected = ["0", "1", "2"].map(|id| Some(id.into()));
        let mut changed = view.selected.clone();
        changed[2] = None;
        view.edit_choices(changed);
        assert!(view.draft.is_some());
        view.open_panel(Panel::Roles);
        assert!(view.draft.is_some());
        view.edit_choices(view.selected.clone());
        assert!(view.draft.is_none());
    }

    #[test]
    fn explicit_clears_suppress_first_run_suggestions() {
        let mut view = Preview::setup_preview();
        view.edit_choices(Selection::default());
        assert_eq!(view.draft, Some(Selection::default()));
    }

    #[test]
    fn labels_distinguish_duplicates_across_reordering() {
        let mut p = fixture();
        let id = Some("3".to_string());
        let first = label(&p, &id);
        assert_ne!(first, label(&p, &Some("4".into())));
        p.devices.reverse();
        assert_eq!(first, label(&p, &id));
    }
}
