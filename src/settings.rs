use super::*;
use gpui::{Animation, AnimationExt, Div};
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
mod mic_headset;
pub(crate) use mic_headset::Comparison;
mod picker;
pub use picker::Picker;
pub const SIDEBAR_WIDTH: f32 = 174.;

#[derive(Default, Clone, Copy, PartialEq)]
pub enum Panel {
    #[default]
    Outputs,
    Roles,
    Equalizer,
    Microphone,
    Headset,
    #[cfg(windows)]
    Overlay,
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
        self.eq_drag = None;
        self.picker = None;
        self.theme_dropdown_open = false;
        #[cfg(windows)]
        {
            self.overlay_adjustment_edit = None;
            self.overlay_drag = None;
            self.overlay_preview_until = None;
        }
    }
    #[cfg(windows)]
    fn preview_overlay(&mut self, cx: &mut Context<Self>) {
        self.overlay_preview_until = Some(std::time::Instant::now() + Duration::from_secs(8));
        cx.notify();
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

    pub fn sidebar(
        &self,
        details: bool,
        can_return: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        use studio::controls::*;
        let mut rail = div()
            .id("navigation")
            .overflow_y_scroll()
            .w(px(SIDEBAR_WIDTH))
            .flex_none()
            .flex()
            .flex_col()
            .p_3()
            .gap_1()
            .border_r_1()
            .border_color(rgb(FERN).alpha(0.55));
        for (id, title, symbol, target) in [
            ("nav-overview", "Overview", OVERVIEW, None),
            ("outputs", "Outputs", OUTPUTS, Some(Panel::Outputs)),
            ("roles", "Output details", NEXT, Some(Panel::Roles)),
            ("equalizer", "Equalizer", EQUALIZER, Some(Panel::Equalizer)),
            ("microphone", "Microphone", MIC, Some(Panel::Microphone)),
            ("headset", "Headset", HEADSET, Some(Panel::Headset)),
            #[cfg(windows)]
            ("overlay-page", "Overlay", OVERLAY, Some(Panel::Overlay)),
            ("prefs", "Preferences", GEAR, Some(Panel::Preferences)),
        ] {
            if target.is_none() && !can_return {
                continue;
            }
            if target == Some(Panel::Preferences) {
                rail = rail.child(div().flex_1());
                if let Some(version) = &self.headset_info.firmware_version
                    && matches!(self.snapshot, Some(Ok((_, ConnectionState::Connected))))
                {
                    rail = rail.child(
                        caption()
                            .px_3()
                            .py_2()
                            .text_color(rgb(SAGE))
                            .child(format!("FW {version}")),
                    );
                }
            }
            let active = target == details.then_some(self.panel);
            let color = if active { SAGE } else { DUST };
            rail = rail.child(
                interactive(control_frame(id), SAGE)
                    .role(gpui::Role::Button)
                    .aria_label(title)
                    .tab_index(0)
                    .flex()
                    .items_center()
                    .gap_2()
                    .px_3()
                    .py(px(if self.appearance.compact { 6. } else { 10. }))
                    .text_color(rgb(color))
                    .when(active, |r| r.bg(rgb(SAGE).alpha(0.14)))
                    .hover(|s| s.bg(rgb(SAGE).alpha(0.2)))
                    .child(icon(symbol, 17.).text_color(rgb(color)))
                    .child(title)
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if let Some(panel) = target {
                            this.open_panel(panel)
                        } else {
                            this.open_panel(Panel::Outputs);
                            this.details = false;
                        }
                        cx.notify()
                    })),
            );
        }
        rail
    }

    pub fn settings(&self, window: &Window, cx: &mut Context<Self>) -> Div {
        let data = self.snapshot.as_ref().and_then(|r| r.as_ref().ok());
        let page = div()
            .id(("settings-page", self.panel as usize))
            .bg(self.finish().workspace())
            .flex_1()
            .min_w_0()
            .overflow_y_scroll()
            .p(px(if self.appearance.compact { 14. } else { 24. }));
        let link = data.map(|(_, l)| *l);
        let body = match self.panel {
            Panel::Equalizer => self.equalizer_page(link, cx),
            #[cfg(windows)]
            Panel::Overlay => div()
                .child(heading(
                    "Overlay",
                    "Show Game/Chat balance changes in games and keep a badge visible while muted.",
                ))
                .child(
                    preference_switch("overlay", "Game/Chat overlay", self.overlay.enabled)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_overlay(
                                OverlaySettings {
                                    enabled: !this.overlay.enabled,
                                    ..this.overlay
                                },
                                cx,
                            )
                        })),
                )
                .child(self.overlay_preferences(window, cx))
                .children(self.overlay_error.clone()),
            _ => {
                if self.panel == Panel::Preferences {
                    self.preferences(cx)
                } else if self.panel == Panel::Microphone {
                    self.microphone_page(cx)
                } else if self.panel == Panel::Headset {
                    self.headset_page(link, window, cx)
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
                }
            }
        };
        div()
            .flex()
            .flex_1()
            .min_h_0()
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
    fn commit_overlay_adjustment(&mut self, index: usize, cx: &mut Context<Self>) {
        if self.overlay_adjustment_edit.as_ref().map(|edit| edit.0) != Some(index) {
            return;
        }
        let (_, text) = self.overlay_adjustment_edit.take().unwrap();
        if let Ok(value) = text.parse::<u32>() {
            let mut settings = self.overlay;
            let (field, range) = settings.adjustment(index);
            *field = u16::try_from(value)
                .unwrap_or(u16::MAX)
                .clamp(*range.start(), *range.end());
            if settings != self.overlay {
                self.set_overlay(settings, cx);
                return;
            }
        }
        cx.notify();
    }

    #[cfg(windows)]
    fn overlay_adjustment_field(
        &self,
        index: usize,
        label: &'static str,
        unit: &'static str,
        saved_value: u16,
        cx: &mut Context<Self>,
    ) -> gpui::Stateful<Div> {
        let focus = self.overlay_adjustment_focus.as_ref().unwrap()[index].clone();
        let draft = self
            .overlay_adjustment_edit
            .as_ref()
            .filter(|edit| edit.0 == index);
        let value = draft.map_or_else(|| saved_value.to_string(), |edit| edit.1.clone());
        let spoken_unit = if unit == "px" { "pixels" } else { "percent" };
        interactive(control_frame(("overlay-adjustment", index)), DUST)
            .role(gpui::Role::TextInput)
            .aria_label(format!("{label}, {value} {spoken_unit}"))
            .track_focus(&focus)
            .cursor(gpui::CursorStyle::IBeam)
            .min_w(px(78.))
            .px_2()
            .py_2()
            .flex()
            .justify_center()
            .gap_1()
            .bg(rgb(DEEP))
            .when(draft.is_none(), |field| {
                field.in_focus(|field| field.bg(rgb(HUNTER)))
            })
            .child(
                div()
                    .when(draft.is_some(), |value| {
                        value.min_w(px(2.)).border_r_1().border_color(rgb(DUST))
                    })
                    .child(value),
            )
            .child(div().child(unit))
            .on_mouse_down_out(cx.listener(move |this, _, _, cx| {
                this.commit_overlay_adjustment(index, cx);
            }))
            .on_key_down(cx.listener(move |this, event: &gpui::KeyDownEvent, _, cx| {
                let key = &event.keystroke;
                match key.key.as_str() {
                    "enter" => this.commit_overlay_adjustment(index, cx),
                    "tab" => {
                        this.commit_overlay_adjustment(index, cx);
                        return;
                    }
                    "escape" | "a" if key.key == "escape" || key.modifiers.control => {
                        this.overlay_adjustment_edit = None;
                        cx.notify();
                    }
                    "backspace" | "delete" => {
                        let (_, draft) = this
                            .overlay_adjustment_edit
                            .get_or_insert_with(|| (index, String::new()));
                        if key.key == "backspace" {
                            draft.pop();
                        } else {
                            draft.clear();
                        }
                        cx.notify();
                    }
                    "v" if key.modifiers.control => {
                        if let Some(text) = cx.read_from_clipboard().and_then(|item| item.text()) {
                            let digits = text.trim().trim_end_matches(unit).trim_end();
                            if digits.len() <= 9 && digits.bytes().all(|byte| byte.is_ascii_digit())
                            {
                                this.overlay_adjustment_edit = Some((index, digits.into()));
                                cx.notify();
                            }
                        }
                    }
                    _ => {
                        let digit = key.key_char.as_deref().unwrap_or(&key.key);
                        if key.modifiers.control
                            || key.modifiers.alt
                            || digit.len() != 1
                            || !digit.as_bytes()[0].is_ascii_digit()
                        {
                            return;
                        }
                        let (_, draft) = this
                            .overlay_adjustment_edit
                            .get_or_insert_with(|| (index, String::new()));
                        if draft.len() < 9 {
                            draft.push_str(digit);
                            cx.notify();
                        }
                    }
                }
                cx.stop_propagation();
            }))
    }

    #[cfg(windows)]
    fn overlay_preferences(&self, window: &Window, cx: &mut Context<Self>) -> Div {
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
        let samples = [
            ("Mic on", tray::Sample::Live),
            ("Muted", tray::Sample::Muted),
            ("Mute badge", tray::Sample::Idle),
        ];
        let sample_controls = action_row()
            .flex_wrap()
            .child(caption().child("Sample"))
            .children(samples.map(|(label, sample)| {
                let active = self.overlay_sample == sample;
                let style = if active {
                    ButtonStyle::Selected
                } else {
                    ButtonStyle::Quiet
                };
                styled_button(label, label, style)
                    .py_1()
                    .aria_toggled(if active {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.overlay_sample = sample;
                        cx.notify()
                    }))
            }));
        let adjusters = [
            (
                horizontal,
                "px",
                settings.offsets[0],
                ["overlay-x-less", "overlay-x-more"],
            ),
            (
                vertical,
                "px",
                settings.offsets[1],
                ["overlay-y-less", "overlay-y-more"],
            ),
            (
                "Background opacity",
                "%",
                settings.opacity,
                ["overlay-opacity-less", "overlay-opacity-more"],
            ),
        ];
        div()
            .mt_3()
            .flex()
            .flex_col()
            .gap_2()
            .child(
                action_row()
                    .flex_wrap()
                    .children(OverlayStyle::ALL.map(|style| {
                        let selected = style == settings.style;
                        styled_button(
                            style.label(),
                            style.label(),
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
                                    style,
                                    ..this.overlay
                                },
                                cx,
                            )
                        }))
                    })),
            )
            .child(tray::inline_preview(
                settings,
                self.overlay_sample,
                self.sample_balance(),
                self.overlay_drag,
                window,
                cx,
            ))
            .child(
                sample_controls.when(self.overlay_sample != tray::Sample::Idle, |row| {
                    row.child(div().flex_1())
                        .child(
                            caption().child(format!("Game {}%", (20 - self.sample_balance()) * 5)),
                        )
                        .children([("sample-minus", "−", 1i8), ("sample-plus", "+", -1)].map(
                            |(id, label, step)| {
                                button(id, label)
                                    .px_2()
                                    .py_1()
                                    .aria_label(if step > 0 {
                                        "Decrease sample Game share"
                                    } else {
                                        "Increase sample Game share"
                                    })
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.overlay_sample_step = Some(
                                            this.sample_balance()
                                                .saturating_add_signed(step)
                                                .min(20),
                                        );
                                        cx.notify();
                                    }))
                            },
                        ))
                }),
            )
            .child(
                action_row()
                    .flex_wrap()
                    .child("Screen corner")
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
            .child(
                caption()
                    .text_color(rgb(SAGE))
                    .child("Drag the sample to position it. Shift-click to adjust by 10."),
            )
            .child(
                action_row()
                    .flex_wrap()
                    .children(adjusters.into_iter().enumerate().map(
                        |(index, (label, unit, value, ids))| {
                            let [decrease, increase] = [-1, 1].map(|direction| {
                                let (id, symbol, action) = if direction < 0 {
                                    (ids[0], "−", "Decrease")
                                } else {
                                    (ids[1], "+", "Increase")
                                };
                                button(id, symbol)
                                    .aria_label(format!("{action} {label}"))
                                    .on_click(cx.listener(
                                        move |this, event: &gpui::ClickEvent, _, cx| {
                                            let mut next = this.overlay;
                                            let (field, range) = next.adjustment(index);
                                            let step = if event.modifiers().shift { 10 } else { 1 };
                                            let value = field
                                                .saturating_add_signed(direction * step)
                                                .clamp(*range.start(), *range.end());
                                            if value != *field {
                                                *field = value;
                                                this.set_overlay(next, cx);
                                            }
                                        },
                                    ))
                            });
                            div()
                                .flex_1()
                                .min_w(px(210.))
                                .child(caption().child(label))
                                .child(
                                    action_row()
                                        .mt_1()
                                        .child(decrease)
                                        .child(self.overlay_adjustment_field(
                                            index, label, unit, value, cx,
                                        ))
                                        .child(increase),
                                )
                        },
                    )),
            )
            .child(
                action_row()
                    .flex_wrap()
                    .child(
                        styled_button("overlay-preview", "Preview overlay", ButtonStyle::Primary)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.preview_overlay(cx);
                            })),
                    )
                    .child(
                        button("overlay-reset", "Reset overlay appearance").on_click(cx.listener(
                            |this, _, _, cx| {
                                this.set_overlay(
                                    OverlaySettings {
                                        enabled: this.overlay.enabled,
                                        battery_alerts: this.overlay.battery_alerts,
                                        battery_on_connect: this.overlay.battery_on_connect,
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
        let finishes = [
            ("Opaque", Finish::Opaque),
            ("Soft frost", Finish::SoftFrost),
            ("Glass", Finish::Glass),
        ];
        let finish_controls =
            action_row()
                .mt_2()
                .flex_wrap()
                .children(finishes.map(|(name, finish)| {
                    let active = self.appearance.finish == finish;
                    styled_button(
                        name,
                        name,
                        if active {
                            ButtonStyle::Selected
                        } else {
                            ButtonStyle::Secondary
                        },
                    )
                    .aria_toggled(if active {
                        gpui::Toggled::True
                    } else {
                        gpui::Toggled::False
                    })
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.set_appearance(
                            Appearance {
                                finish,
                                ..this.appearance
                            },
                            window,
                            cx,
                        )
                    }))
                }));
        let availability = if self.transparency {
            "Window and tray backgrounds follow this choice."
        } else {
            "Transparency is unavailable. Your choice will take effect when Windows allows it."
        };
        let active = Theme::active();
        let expanded = self.theme_dropdown_open;
        let focus = self.theme_focus.as_ref().unwrap();
        let page = div()
            .child(heading(
                "Preferences",
                "Choose an appearance and manage how Segue runs in the background.",
            ))
            .child(div().text_lg().child("Window appearance"))
            .child(finish_controls)
            .child(caption().mt_2().text_color(rgb(SAGE)).child(availability))
            .children(self.appearance_error.clone())
            .child(div().mt_5().text_lg().child("Theme"))
            .child(
                action_row().mt_3().flex_wrap().children(
                    [
                        Theme::Nightfall,
                        Theme::Juniper,
                        Theme::Porcelain,
                        Theme::Carbon,
                    ]
                    .map(|theme| {
                        interactive(control_frame(("palette", theme as usize)), SAGE)
                            .role(gpui::Role::Button)
                            .aria_label(theme.label())
                            .tab_index(0)
                            .flex_1()
                            .min_w(px(112.))
                            .p_3()
                            .bg(rgb(PINE))
                            .border_color(rgb(if active == theme { SAGE } else { FERN }))
                            .hover(|s| s.bg(rgb(HUNTER)))
                            .child(div().flex().gap_1().mb_2().children(
                                theme.colors()[..4].iter().map(|c| {
                                    div().flex_1().rounded_sm().h(px(24.)).bg(gpui::rgb(*c))
                                }),
                            ))
                            .child(theme.label())
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.theme_dropdown_open = false;
                                this.set_theme(theme, cx)
                            }))
                    }),
                ),
            )
            .child(caption().mt_4().child("All themes"))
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
                                            .children(theme.colors()[..4].iter().map(|color| {
                                                div()
                                                    .size(px(15.))
                                                    .rounded_sm()
                                                    .bg(gpui::rgb(*color))
                                            }))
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
                preference_switch("compact-layout", "Compact spacing", self.appearance.compact)
                    .mt_3()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.set_appearance(
                            Appearance {
                                compact: !this.appearance.compact,
                                ..this.appearance
                            },
                            window,
                            cx,
                        )
                    })),
            )
            .child(
                preference_switch("product-art", "Product artwork", !self.appearance.hide_art)
                    .mt_3()
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.set_appearance(
                            Appearance {
                                hide_art: !this.appearance.hide_art,
                                ..this.appearance
                            },
                            window,
                            cx,
                        )
                    })),
            )
            .child(
                preference_switch("startup", "Launch at Windows sign-in", self.startup)
                    .mt_4()
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_startup(cx))),
            )
            .child(div().child("Starts quietly with automatic switching using your saved outputs."))
            .children(self.startup_error.clone())
            .child(div().mt_6().text_lg().child("Battery"))
            .child(
                preference_switch(
                    "battery-alerts",
                    "Low battery warnings",
                    self.overlay.battery_alerts,
                )
                .mt_3()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set_overlay(
                        OverlaySettings {
                            battery_alerts: !this.overlay.battery_alerts,
                            ..this.overlay
                        },
                        cx,
                    )
                })),
            )
            .child(div().child(
                "With Auto-switch on, warnings appear at 20% and 10% and stay visible below 10%.",
            ))
            .child(
                action_row()
                    .mt_2()
                    .flex_wrap()
                    .child(
                        button("battery-preview", "Preview low battery overlay")
                            .on_click(cx.listener(|this, _, _, cx| this.preview_overlay(cx))),
                    )
                    .child(div().child("8% then 5%, four seconds each.")),
            )
            .child(
                preference_switch(
                    "battery-connect",
                    "Show battery on connection",
                    self.overlay.battery_on_connect,
                )
                .mt_3()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.set_overlay(
                        OverlaySettings {
                            battery_on_connect: !this.overlay.battery_on_connect,
                            ..this.overlay
                        },
                        cx,
                    )
                })),
            )
            .children(self.overlay_error.clone());
        let tray_note = "Closing the window keeps Segue running. Double-click the tray icon to reopen it, or choose Quit to end this session.";
        page.child(
            div()
                .mt_6()
                .pt_4()
                .border_t_1()
                .border_color(rgb(FERN))
                .text_lg()
                .child("System tray"),
        )
        .child(div().mt_2().child(tray_note))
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
