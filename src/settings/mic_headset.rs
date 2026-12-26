use super::*;
use gpui::relative;
use headset_switcher::{AncMode, EQ_BAND_COUNT, EQ_FREQUENCIES, MicPresetEq};

#[derive(Clone, Copy)]
enum BadgeTone {
    Neutral,
    Active,
    Warn,
    Firmware,
}

fn layer_badge(label: &'static str, tone: BadgeTone) -> Div {
    let (bg, fg, border) = match tone {
        BadgeTone::Neutral => (PINE, SAGE, FERN),
        BadgeTone::Active => (HUNTER, 0xb5d69b, FERN),
        BadgeTone::Warn => (0x453520, 0xe9c38b, 0x9b7a46),
        BadgeTone::Firmware => (DEEP, DUST, FERN),
    };
    div()
        .px_2()
        .py_0p5()
        .rounded_full()
        .border_1()
        .border_color(rgb(border))
        .bg(rgb(bg))
        .text_size(px(10.5))
        .text_color(rgb(fg))
        .font_weight(gpui::FontWeight::MEDIUM)
        .child(label)
}

fn section_header(title: &'static str, badge: (&'static str, BadgeTone)) -> Div {
    div()
        .flex()
        .items_center()
        .flex_wrap()
        .gap_2()
        .child(
            div()
                .text_lg()
                .font_weight(gpui::FontWeight::MEDIUM)
                .child(title),
        )
        .child(layer_badge(badge.0, badge.1))
}

fn level_bar(percent: u8, enabled: bool) -> Div {
    let ratio = (f32::from(percent.min(100)) / 100.0).clamp(0.0, 1.0);
    div()
        .flex()
        .items_center()
        .gap_2()
        .child(
            div()
                .relative()
                .w(px(136.))
                .h(px(7.))
                .rounded_full()
                .bg(rgb(DEEP))
                .border_1()
                .border_color(rgb(FERN))
                .overflow_hidden()
                .child(
                    div()
                        .absolute()
                        .left_0()
                        .top_0()
                        .bottom_0()
                        .w(relative(ratio))
                        .rounded_full()
                        .bg(rgb(if enabled { SAGE } else { FERN })),
                ),
        )
        .child(
            div()
                .w(px(46.))
                .px_2()
                .py_0p5()
                .rounded_md()
                .bg(rgb(HUNTER))
                .border_1()
                .border_color(rgb(FERN))
                .text_center()
                .text_xs()
                .child(format!("{percent}%")),
        )
}

#[cfg(windows)]
fn chip_button(id: &'static str, label: &'static str, selected: bool) -> gpui::Stateful<Div> {
    styled_button(
        id,
        label,
        if selected {
            ButtonStyle::Selected
        } else {
            ButtonStyle::Secondary
        },
    )
    .px_2p5()
    .py_1()
    .text_xs()
}

fn chip(label: impl Into<String>, selected: bool) -> Div {
    div()
        .px_2p5()
        .py_1()
        .rounded_md()
        .border_1()
        .border_color(rgb(if selected { SAGE } else { FERN }))
        .bg(rgb(if selected { SAGE } else { HUNTER }))
        .text_xs()
        .font_weight(if selected {
            gpui::FontWeight::SEMIBOLD
        } else {
            gpui::FontWeight::NORMAL
        })
        .text_color(rgb(if selected { DEEP } else { DUST }))
        .child(label.into())
}

fn enhancement_status(title: &'static str, meta: String, enabled: bool) -> Div {
    div()
        .flex_1()
        .min_w(px(140.))
        .flex()
        .items_center()
        .justify_between()
        .gap_2()
        .p_2p5()
        .rounded_md()
        .bg(rgb(DEEP))
        .border_1()
        .border_color(rgb(FERN))
        .child(
            div()
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::MEDIUM)
                        .child(title),
                )
                .child(div().text_size(px(10.5)).text_color(rgb(SAGE)).child(meta)),
        )
        .child(caption().child(if enabled { "On" } else { "Off" }))
}

fn set_eq_band_draft(view: &mut Preview, is_mic: bool, band: usize, gain: i8) {
    let clamped = gain.clamp(-12, 12);
    if is_mic {
        let Some(mut next) = view.mic_eq_draft.or(view.headset_info.mic_custom_eq) else {
            return;
        };
        if next[band] == clamped {
            return;
        }
        next[band] = clamped;
        view.mic_eq_band = band;
        view.mic_eq_draft = if Some(next) == view.headset_info.mic_custom_eq {
            None
        } else {
            Some(next)
        };
    } else {
        let original = view
            .headset_info
            .active_speaker_eq()
            .and_then(|slot| slot.bands);
        let Some(mut next) = view.speaker_eq_draft.or(original) else {
            return;
        };
        if next[band] == clamped {
            return;
        }
        next[band] = clamped;
        view.speaker_eq_band = band;
        view.speaker_eq_draft = if Some(next) == original {
            None
        } else {
            Some(next)
        };
    }
}

fn adjust_eq_draft(view: &mut Preview, is_mic: bool, band: usize, delta: i8) {
    let current = if is_mic {
        view.mic_eq_draft
            .or(view.headset_info.mic_custom_eq)
            .map(|b| b[band])
    } else {
        view.speaker_eq_draft
            .or_else(|| {
                view.headset_info
                    .active_speaker_eq()
                    .and_then(|slot| slot.bands)
            })
            .map(|b| b[band])
    };
    if let Some(val) = current {
        set_eq_band_draft(view, is_mic, band, val + delta);
    }
}

/// Maps a local pointer position inside the EQ deck to `(band_index, gain_db)`.
fn eq_band_and_gain(x: f32, y: f32, width: f32, height: f32, pad: f32) -> Option<(usize, i8)> {
    if width <= 0.0 || height <= pad * 2.0 {
        return None;
    }
    let band = ((x / width) * EQ_BAND_COUNT as f32)
        .floor()
        .clamp(0.0, (EQ_BAND_COUNT - 1) as f32) as usize;
    let gain = eq_gain_from_y(y, height, pad);
    Some((band, gain))
}

fn eq_gain_from_y(y: f32, height: f32, pad: f32) -> i8 {
    let usable = (height - pad * 2.0).max(1.0);
    let ratio = ((y - pad) / usable).clamp(0.0, 1.0);
    (12.0 - ratio * 24.0).round().clamp(-12.0, 12.0) as i8
}

type Bands = [i8; EQ_BAND_COUNT];

#[derive(Default)]
pub(crate) struct Comparison {
    b_active: bool,
    other: Option<Bands>,
}

impl Comparison {
    fn swap(&mut self, current: Bands, original: Bands) -> Option<Bands> {
        let next = self.other.replace(current).unwrap_or(original);
        self.b_active = !self.b_active;
        (next != original).then_some(next)
    }
}

fn eq_link(mic: bool, cx: &mut Context<Preview>) -> Div {
    action_row()
        .py_3()
        .child(icon(studio::controls::EQUALIZER, 19.).text_color(rgb(SAGE)))
        .child(
            button(
                "edit-curve",
                if mic {
                    "Mic equalizer"
                } else {
                    "Speaker equalizer"
                },
            )
            .on_click(cx.listener(move |this, _, _, cx| {
                this.eq_mic = mic;
                this.open_panel(Panel::Equalizer);
                cx.notify();
            })),
        )
}

fn curve(values: Bands, pad: f32, mini: bool, ink: u32) -> impl IntoElement + gpui::Styled {
    use gpui::{PathBuilder, linear_color_stop, linear_gradient, point};
    gpui::canvas(
        |_, _, _| {},
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let height = f32::from(bounds.size.height);
            let step = width / EQ_BAND_COUNT as f32;
            let pos = |i: usize| {
                point(
                    bounds.left() + px((i as f32 + 0.5) * step),
                    bounds.top()
                        + px(height / 2.
                            - f32::from(values[i].clamp(-12, 12)) * (height / 2. - pad) / 12.),
                )
            };
            for fill in [true, false] {
                if fill && mini {
                    continue;
                }
                let mut path = if fill {
                    PathBuilder::fill()
                } else {
                    PathBuilder::stroke(px(if mini { 1.5 } else { 2.5 }))
                };
                path.move_to(pos(0));
                for i in 1..EQ_BAND_COUNT {
                    let a = pos(i - 1);
                    let b = pos(i);
                    let mid = (a.x + b.x) * 0.5;
                    path.cubic_bezier_to(b, point(mid, a.y), point(mid, b.y));
                }
                if fill {
                    path.line_to(point(pos(EQ_BAND_COUNT - 1).x, bounds.bottom()));
                    path.line_to(point(pos(0).x, bounds.bottom()));
                    path.close();
                }
                if let Ok(path) = path.build() {
                    if fill {
                        window.paint_path(
                            path,
                            linear_gradient(
                                180.,
                                linear_color_stop(rgb(ink).alpha(0.30), 0.),
                                linear_color_stop(rgb(ink).alpha(0.), 1.),
                            ),
                        );
                    } else {
                        window.paint_path(path, rgb(ink));
                    }
                }
            }
        },
    )
}

fn eq_chart(
    id_prefix: &'static str,
    bands: Option<&[i8; EQ_BAND_COUNT]>,
    selected_band: usize,
    dirty: bool,
    active: bool,
    empty_message: &'static str,
    cx: &mut Context<Preview>,
) -> Div {
    let container = div()
        .mt_2p5()
        .p_3()
        .rounded_lg()
        .bg(rgb(PINE))
        .border_1()
        .border_color(rgb(FERN));
    let Some(bands) = bands else {
        return container.child(
            div()
                .py_6()
                .text_center()
                .text_xs()
                .text_color(rgb(SAGE))
                .child(empty_message),
        );
    };

    let selected = selected_band.min(EQ_BAND_COUNT - 1);
    let is_mic = id_prefix == "mic";
    let rail_height = 200.0_f32;
    let pad = 14.0_f32;
    let usable_half = (rail_height - pad * 2.0) / 2.0;
    let center_y = rail_height / 2.0;

    let scale_col = div()
        .w(px(30.))
        .flex_none()
        .flex()
        .flex_col()
        .justify_between()
        .h(px(rail_height))
        .pr_2()
        .py(px(pad - 6.0))
        .text_size(px(10.))
        .text_color(rgb(SAGE))
        .items_end()
        .child("+12")
        .child("+6")
        .child("0")
        .child("−6")
        .child("−12");

    let entity_for_bounds = cx.entity().clone();
    let bounds_tracker = gpui::canvas(
        move |bounds, _window, cx| {
            entity_for_bounds.update(cx, |view, _| {
                if is_mic {
                    view.mic_eq_bounds = Some(bounds);
                } else {
                    view.speaker_eq_bounds = Some(bounds);
                }
            });
        },
        |_, _, _, _| {},
    )
    .absolute()
    .inset_0();

    let mut deck = div()
        .id((id_prefix, 999usize))
        .relative()
        .flex_1()
        .min_w_0()
        .flex()
        .items_stretch()
        .gap_1()
        .h(px(rail_height))
        .cursor_ns_resize()
        .child(bounds_tracker)
        .on_mouse_down(
            gpui::MouseButton::Left,
            cx.listener(move |this, event: &gpui::MouseDownEvent, _, cx| {
                let bounds = if is_mic {
                    this.mic_eq_bounds
                } else {
                    this.speaker_eq_bounds
                };
                let Some(bounds) = bounds else {
                    return;
                };
                let local_x = f32::from(event.position.x - bounds.origin.x);
                let local_y = f32::from(event.position.y - bounds.origin.y);
                if let Some((band, gain)) = eq_band_and_gain(
                    local_x,
                    local_y,
                    f32::from(bounds.size.width),
                    f32::from(bounds.size.height),
                    pad,
                ) {
                    this.eq_drag = Some((is_mic, band));
                    set_eq_band_draft(this, is_mic, band, gain);
                    cx.notify();
                }
            }),
        )
        .on_mouse_move(
            cx.listener(move |this, event: &gpui::MouseMoveEvent, _, cx| {
                let Some((drag_mic, band)) = this.eq_drag else {
                    return;
                };
                if drag_mic != is_mic {
                    return;
                }
                if event.pressed_button != Some(gpui::MouseButton::Left) {
                    this.eq_drag = None;
                    return;
                }
                let bounds = if is_mic {
                    this.mic_eq_bounds
                } else {
                    this.speaker_eq_bounds
                };
                let Some(bounds) = bounds else {
                    return;
                };
                let local_y = f32::from(event.position.y - bounds.origin.y);
                let gain = eq_gain_from_y(local_y, f32::from(bounds.size.height), pad);
                set_eq_band_draft(this, is_mic, band, gain);
                cx.notify();
            }),
        )
        .on_mouse_up(
            gpui::MouseButton::Left,
            cx.listener(|this, _, _, _| {
                this.eq_drag = None;
            }),
        )
        .on_mouse_up_out(
            gpui::MouseButton::Left,
            cx.listener(|this, _, _, _| {
                this.eq_drag = None;
            }),
        );

    // Subtle horizontal dB guide lines (+12, +6, 0, -6, -12).
    for (db, alpha) in [
        (12.0_f32, 0.25_f32),
        (6.0, 0.16),
        (0.0, 0.65),
        (-6.0, 0.16),
        (-12.0, 0.25),
    ] {
        let y = center_y - (db / 12.0) * usable_half;
        deck = deck.child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px(y))
                .h(px(1.))
                .bg(rgb(FERN).alpha(alpha)),
        );
    }

    deck = deck.child(curve(*bands, pad, false, SAGE).absolute().inset_0());
    for (index, &gain) in bands.iter().enumerate() {
        let clamped = gain.clamp(-12, 12);
        let offset = f32::from(clamped) / 12.0 * usable_half;
        let thumb_y = center_y - offset;

        let is_selected = index == selected;

        let col = div()
            .id((id_prefix, index))
            .flex_1()
            .min_w_0()
            .h_full()
            .relative()
            .flex()
            .justify_center()
            .rounded_md()
            .when(is_selected, |col| col.bg(rgb(SAGE).alpha(0.06)))
            .hover(|s| s.bg(rgb(SAGE).alpha(0.10)))
            .on_scroll(cx.listener(move |this, event: &gpui::ScrollEvent, _, cx| {
                let dy = f32::from(event.delta.pixel_delta(px(16.)).y);
                let delta = if dy > 0.0 {
                    1
                } else if dy < 0.0 {
                    -1
                } else {
                    return;
                };
                adjust_eq_draft(this, is_mic, index, delta);
                cx.stop_propagation();
                cx.notify();
            }))
            .child(
                div()
                    .absolute()
                    .top(px(pad))
                    .bottom(px(pad))
                    .w(px(1.))
                    .bg(rgb(DUST).alpha(0.08)),
            )
            .child(
                div()
                    .absolute()
                    .top(px(thumb_y - 6.))
                    .size(px(12.))
                    .rounded_full()
                    .border_2()
                    .border_color(rgb(SAGE))
                    .bg(rgb(if is_selected { SAGE } else { DEEP })),
            );
        deck = deck.child(col);
    }

    // Per-band value & frequency row aligned under the exact same flex width as `deck`.
    let mut labels = div()
        .mt_2()
        .flex()
        .items_center()
        .child(div().w(px(30.)).flex_none());
    let mut label_cells = div().flex_1().min_w_0().flex().gap_1();
    for (index, &gain) in bands.iter().enumerate() {
        let sign = if gain > 0 { "+" } else { "" };
        let is_selected = index == selected;
        label_cells = label_cells.child(
            div()
                .flex_1()
                .min_w_0()
                .py_1()
                .rounded_sm()
                .when(is_selected, |cell| cell.bg(rgb(PINE)))
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .text_size(px(10.5))
                        .font_weight(if is_selected {
                            gpui::FontWeight::SEMIBOLD
                        } else {
                            gpui::FontWeight::NORMAL
                        })
                        .text_color(rgb(if is_selected { DUST } else { SAGE }))
                        .child(format!("{sign}{gain}")),
                )
                .child(
                    div()
                        .text_size(px(10.))
                        .text_color(rgb(if is_selected { SAGE } else { DUST }))
                        .child(EQ_FREQUENCIES[index]),
                ),
        );
    }
    labels = labels.child(label_cells);

    let value = bands[selected];
    let sign = if value > 0 { "+" } else { "" };
    let freq = EQ_FREQUENCIES[selected];
    let flat_id = if is_mic { "mic-eq-flat" } else { "spk-eq-flat" };
    let reset_id = if is_mic {
        "mic-eq-reset"
    } else {
        "spk-eq-reset"
    };
    let apply_id = if is_mic {
        "mic-eq-apply"
    } else {
        "spk-eq-apply"
    };

    let editor = div()
        .mt_2p5()
        .pt_2p5()
        .border_t_1()
        .border_color(rgb(FERN).alpha(0.6))
        .flex()
        .items_center()
        .justify_between()
        .flex_wrap()
        .gap_2()
        .child(
            action_row()
                .child(
                    div()
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(DUST))
                        .child(format!("{freq} Hz · {sign}{value} dB")),
                )
                .child(
                    div()
                        .text_size(px(10.5))
                        .text_color(rgb(SAGE))
                        .child("Drag a point · Scroll to fine-tune"),
                ),
        )
        .child(
            action_row()
                .when(dirty, |row| {
                    row.child(layer_badge("Unsaved", BadgeTone::Warn))
                })
                .child(
                    styled_button(flat_id, "Flatten", ButtonStyle::Quiet)
                        .px_2p5()
                        .py_0p5()
                        .text_xs()
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let flat = [0i8; EQ_BAND_COUNT];
                            if is_mic {
                                this.mic_eq_draft = if Some(flat) == this.headset_info.mic_custom_eq
                                {
                                    None
                                } else {
                                    Some(flat)
                                };
                            } else {
                                let original = this
                                    .headset_info
                                    .active_speaker_eq()
                                    .and_then(|slot| slot.bands);
                                this.speaker_eq_draft = if Some(flat) == original {
                                    None
                                } else {
                                    Some(flat)
                                };
                            }
                            cx.notify();
                        })),
                )
                .when(dirty, |row| {
                    row.child(
                        styled_button(reset_id, "Reset", ButtonStyle::Quiet)
                            .px_2p5()
                            .py_0p5()
                            .text_xs()
                            .on_click(cx.listener(move |this, _, _, cx| {
                                if is_mic {
                                    this.mic_eq_draft = None;
                                } else {
                                    this.speaker_eq_draft = None;
                                }
                                cx.notify();
                            })),
                    )
                    .child({
                        #[cfg(windows)]
                        {
                            styled_button(apply_id, "Apply EQ", ButtonStyle::Primary)
                                .px_2p5()
                                .py_0p5()
                                .text_xs()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    if is_mic {
                                        if let Some(bands) = this.mic_eq_draft {
                                            this.apply_headset_setting(
                                                headset_switcher::HeadsetSettingWrite::MicCustomEq(
                                                    bands,
                                                ),
                                                cx,
                                            );
                                        }
                                    } else if let (Some(bands), Some(slot)) = (
                                        this.speaker_eq_draft,
                                        this.headset_info.active_speaker_eq().cloned(),
                                    ) {
                                        this.apply_headset_setting(
                                            headset_switcher::HeadsetSettingWrite::SpeakerEqSlot {
                                                slot,
                                                bands,
                                                custom: true,
                                            },
                                            cx,
                                        );
                                    }
                                }))
                        }
                        #[cfg(not(windows))]
                        {
                            let _ = apply_id;
                            chip("Apply EQ", false)
                        }
                    })
                }),
        );

    let idx = usize::from(is_mic);

    let current = *bands;
    let compare = action_row()
        .mb_2()
        .flex_wrap()
        .child(caption().child("Compare drafts"))
        .children([("A", false), ("B", true)].map(|(name, is_b)| {
            chip_button(name, name, active == is_b).on_click(cx.listener(move |this, _, _, cx| {
                if this.headset_write_busy || this.eq_comparisons[idx].b_active == is_b {
                    return;
                }
                let original = if is_mic {
                    this.headset_info.mic_custom_eq
                } else {
                    this.headset_info
                        .active_speaker_eq()
                        .and_then(|slot| slot.bands)
                };
                if let Some(original) = original {
                    let draft = this.eq_comparisons[idx].swap(current, original);
                    if is_mic {
                        this.mic_eq_draft = draft
                    } else {
                        this.speaker_eq_draft = draft
                    }
                    cx.notify();
                }
            }))
        }))
        .child(
            styled_button(
                "copy-eq",
                if active { "Copy to A" } else { "Copy to B" },
                ButtonStyle::Quiet,
            )
            .py_1()
            .text_xs()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.eq_comparisons[idx].other = Some(current);
                cx.notify();
            })),
        );
    container
        .child(compare)
        .child(div().flex().items_stretch().child(scale_col).child(deck))
        .child(labels)
        .child(editor)
}

fn page_footer(note: &'static str, busy: bool, cx: &mut Context<Preview>) -> Div {
    div()
        .mt_4()
        .pt_3()
        .border_t_1()
        .border_color(rgb(FERN))
        .flex()
        .items_center()
        .justify_between()
        .flex_wrap()
        .gap_3()
        .child(div().text_xs().text_color(rgb(SAGE)).child(note))
        .child(
            action_row().child(
                button(
                    "refresh-device-info",
                    if busy {
                        "Refreshing…"
                    } else {
                        "Read from headset"
                    },
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.refresh(cx);
                    cx.notify();
                })),
            ),
        )
}

impl Preview {
    pub(super) fn equalizer_page(
        &self,
        link: Option<ConnectionState>,
        cx: &mut Context<Self>,
    ) -> Div {
        let connected = link == Some(ConnectionState::Connected);
        let mut body = div()
            .child(
                action_row()
                    .justify_between()
                    .flex_wrap()
                    .child(div().text_3xl().child("Equalizer"))
                    .child(
                        action_row().children([("Speaker", false), ("Mic", true)].map(
                            |(label, mic)| {
                                chip_button(label, label, self.eq_mic == mic).on_click(cx.listener(
                                    move |this, _, _, cx| {
                                        this.eq_mic = mic;
                                        this.eq_drag = None;
                                        cx.notify()
                                    },
                                ))
                            },
                        )),
                    ),
            )
            .child(caption().mt_2().mb_3().child(
                "Presets switch immediately. Compare custom curves locally before applying EQ.",
            ));
        if !connected {
            return body.child(page_footer(
                "Connect your headset to read its equalizer.",
                self.busy,
                cx,
            ));
        }
        if self.eq_mic {
            let preset = self.headset_info.mic_preset_eq;
            #[cfg(windows)]
            let mic_preset_chips = action_row()
                .flex_wrap()
                .child(
                    chip_button(
                        "mic-preset-default",
                        "Default",
                        preset == Some(MicPresetEq::Default),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::MicPresetEq(
                                MicPresetEq::Default,
                            ),
                            cx,
                        );
                    })),
                )
                .child(
                    chip_button(
                        "mic-preset-boost",
                        "Mic boost",
                        preset == Some(MicPresetEq::MicBoost),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::MicPresetEq(
                                MicPresetEq::MicBoost,
                            ),
                            cx,
                        );
                    })),
                )
                .child(
                    chip_button(
                        "mic-preset-broadcast",
                        "Broadcast",
                        preset == Some(MicPresetEq::Broadcast),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::MicPresetEq(
                                MicPresetEq::Broadcast,
                            ),
                            cx,
                        );
                    })),
                )
                .child(
                    chip_button(
                        "mic-preset-conference",
                        "Conference",
                        preset == Some(MicPresetEq::Conference),
                    )
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::MicPresetEq(
                                MicPresetEq::Conference,
                            ),
                            cx,
                        );
                    })),
                )
                .when(matches!(preset, Some(MicPresetEq::Unknown(_))), |row| {
                    row.child(chip("Custom", true))
                });
            #[cfg(not(windows))]
            let mic_preset_chips = action_row()
                .flex_wrap()
                .child(chip("Default", preset == Some(MicPresetEq::Default)))
                .child(chip("Mic boost", preset == Some(MicPresetEq::MicBoost)))
                .child(chip("Broadcast", preset == Some(MicPresetEq::Broadcast)))
                .child(chip("Conference", preset == Some(MicPresetEq::Conference)))
                .when(matches!(preset, Some(MicPresetEq::Unknown(_))), |row| {
                    row.child(chip("Custom", true))
                });
            let mic_bands = self.mic_eq_draft.or(self.headset_info.mic_custom_eq);
            let mic_dirty = self.mic_eq_draft.is_some();
            let eq_section = div()
                .py_3()
                .border_t_1()
                .border_color(rgb(FERN))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap_2()
                        .child(section_header(
                            "Mic equalizer",
                            ("Onboard firmware", BadgeTone::Firmware),
                        ))
                        .child(mic_preset_chips),
                )
                .child(eq_chart(
                    "mic",
                    mic_bands.as_ref(),
                    self.mic_eq_band,
                    mic_dirty,
                    self.eq_comparisons[1].b_active,
                    if connected {
                        "Click Read from headset to load the onboard 10-band mic EQ."
                    } else {
                        "Connect the headset to read onboard mic EQ settings."
                    },
                    cx,
                ));

            body = body.child(eq_section);
        } else {
            // Speaker EQ
            let active_slot = self.headset_info.active_speaker_eq().cloned();
            let mut slot_chips = action_row().flex_wrap();
            for slot in self
                .headset_info
                .speaker_eq_slots
                .iter()
                .filter(|slot| slot.enabled)
            {
                #[cfg(windows)]
                {
                    let slot_copy = slot.clone();
                    let label = slot.label();
                    let active = slot.active;
                    slot_chips = slot_chips.child(
                        interactive(
                            control_frame(("speaker-slot", usize::from(slot.index)))
                                .px_2p5()
                                .py_1()
                                .border_color(rgb(if active { SAGE } else { FERN }))
                                .bg(rgb(if active { SAGE } else { HUNTER }))
                                .text_xs()
                                .font_weight(if active {
                                    gpui::FontWeight::SEMIBOLD
                                } else {
                                    gpui::FontWeight::NORMAL
                                })
                                .text_color(rgb(if active { DEEP } else { DUST })),
                            DUST,
                        )
                        .role(gpui::Role::Button)
                        .aria_label(label.clone())
                        .tab_index(0)
                        .hover(|s| s.opacity(0.9))
                        .child(label)
                        .when_some(slot.bands, |d, bands| {
                            d.child(
                                curve(bands, 1., true, if active { DEEP } else { SAGE })
                                    .w(px(94.))
                                    .h(px(28.)),
                            )
                        })
                        .on_click(cx.listener(move |this, _, _, cx| {
                            let bands = slot_copy.bands.unwrap_or([0; EQ_BAND_COUNT]);
                            this.apply_headset_setting(
                                headset_switcher::HeadsetSettingWrite::SpeakerEqSlot {
                                    slot: slot_copy.clone(),
                                    bands,
                                    custom: slot_copy.custom,
                                },
                                cx,
                            );
                        })),
                    );
                }
                #[cfg(not(windows))]
                {
                    slot_chips = slot_chips.child(chip(slot.label(), slot.active));
                }
            }
            if self.headset_info.speaker_eq_slots.is_empty() {
                slot_chips =
                    slot_chips.child(chip(if connected { "Unread" } else { "Offline" }, false));
            }
            let spk_bands = self
                .speaker_eq_draft
                .or_else(|| active_slot.as_ref().and_then(|slot| slot.bands));
            let spk_dirty = self.speaker_eq_draft.is_some();
            body = body.child(
                div()
                    .py_3()
                    .border_t_1()
                    .border_color(rgb(FERN))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap_2()
                            .child(section_header(
                                "Speaker equalizer",
                                ("Onboard firmware", BadgeTone::Firmware),
                            ))
                            .child(slot_chips),
                    )
                    .child(eq_chart(
                        "spk",
                        spk_bands.as_ref(),
                        self.speaker_eq_band,
                        spk_dirty,
                        self.eq_comparisons[0].b_active,
                        if connected {
                            "Click Read from headset to load the active speaker EQ curve."
                        } else {
                            "Connect the headset to read onboard speaker EQ slots."
                        },
                        cx,
                    )),
            );
        }
        body.children(self.headset_write_error.clone())
            .child(page_footer(
                "Gain in dB · Frequency in Hz",
                self.busy || self.headset_write_busy,
                cx,
            ))
    }
    pub(super) fn microphone_page(&self, cx: &mut Context<Self>) -> Div {
        let physical_muted = self.headset_controls.1;
        let (mute_label, mute_fg, mute_bg) = match physical_muted {
            Some(true) => ("Mic muted (headset)", 0xffb4ac, 0x553431),
            Some(false) => ("Mic live", 0xb5d69b, HUNTER),
            None => ("Mic mute unknown", DUST, DEEP),
        };

        let mut body = div().child(
            div()
                .mb_4()
                .flex()
                .items_start()
                .justify_between()
                .gap_3()
                .child(heading(
                    "Microphone",
                    "Windows gain, optional THX noise cancellation, and onboard headset mic settings.",
                ))
                .child(
                    div()
                        .flex_none()
                        .px_2p5()
                        .py_1()
                        .rounded_full()
                        .border_1()
                        .border_color(rgb(FERN))
                        .bg(rgb(mute_bg))
                        .text_xs()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .text_color(rgb(mute_fg))
                        .child(mute_label),
                ),
        );

        // Layer 1: Windows Core Audio
        let input_row = match &self.capture_mic {
            Some(mic) => {
                #[cfg(windows)]
                let controls = action_row()
                    .flex_wrap()
                    .child(level_bar(mic.volume, !mic.muted))
                    .child(
                        styled_button("capture-mic-down", "−", ButtonStyle::Secondary)
                            .aria_label("Decrease mic volume")
                            .px_2p5()
                            .py_1()
                            .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                                let step = if event.modifiers().shift { -10 } else { -5 };
                                this.adjust_capture_mic_volume(step, cx);
                            })),
                    )
                    .child(
                        styled_button("capture-mic-up", "+", ButtonStyle::Secondary)
                            .aria_label("Increase mic volume")
                            .px_2p5()
                            .py_1()
                            .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                                let step = if event.modifiers().shift { 10 } else { 5 };
                                this.adjust_capture_mic_volume(step, cx);
                            })),
                    )
                    .child(
                        styled_button(
                            "capture-mic-mute",
                            if mic.muted { "Unmute" } else { "Mute" },
                            if mic.muted {
                                ButtonStyle::Selected
                            } else {
                                ButtonStyle::Secondary
                            },
                        )
                        .aria_label(if mic.muted {
                            "Unmute Windows microphone"
                        } else {
                            "Mute Windows microphone"
                        })
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_capture_mic_mute(cx);
                        })),
                    );
                #[cfg(not(windows))]
                let controls = level_bar(mic.volume, !mic.muted);

                div()
                    .mt_2()
                    .flex()
                    .items_center()
                    .justify_between()
                    .flex_wrap()
                    .gap_3()
                    .child(
                        div()
                            .min_w_0()
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(rgb(SAGE))
                                    .child(mic.name.clone()),
                            )
                            .child(caption().child(if mic.muted {
                                "Windows capture mute is ON (separate from headset switch). Shift-click ± for 10%."
                            } else {
                                "Windows capture mute is off (separate from headset switch). Shift-click ± for 10%."
                            })),
                    )
                    .child(controls)
            }
            None => div()
                .mt_2()
                .text_xs()
                .text_color(rgb(SAGE))
                .child("No unique BlackShark wireless capture microphone found."),
        };
        body = body.child(
            div()
                .py_3()
                .border_t_1()
                .border_color(rgb(FERN))
                .child(section_header(
                    "Input level",
                    ("Windows Core Audio", BadgeTone::Neutral),
                ))
                .child(input_row)
                .when_some(self.capture_mic_error.clone(), |section, error| {
                    section.child(
                        div()
                            .mt_2()
                            .text_xs()
                            .text_color(rgb(0xe9c38b))
                            .child(error),
                    )
                }),
        );

        // Layer 2: Optional THX APO service
        let thx_active = self.thx_status.as_ref().is_some_and(|s| s.active());
        let thx_badge = if thx_active {
            ("THX APO service", BadgeTone::Active)
        } else {
            ("THX APO unavailable", BadgeTone::Warn)
        };
        let mut thx_section = div()
            .py_3()
            .border_t_1()
            .border_color(rgb(FERN))
            .child(section_header("Noise cancellation", thx_badge));

        match &self.thx_status {
            Some(status) if status.active() => {
                if let Some(mic) = &status.mic {
                    thx_section = thx_section
                        .child(
                            div()
                                .mt_2()
                                .flex()
                                .items_center()
                                .justify_between()
                                .flex_wrap()
                                .gap_3()
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(rgb(SAGE))
                                        .child("THX settings are read-only in Segue."),
                                )
                                .child(
                                    action_row()
                                        .child(level_bar(
                                            mic.noise_cancellation_level,
                                            mic.noise_cancellation_enabled,
                                        ))
                                        .child(caption().child(
                                            if mic.noise_cancellation_enabled {
                                                "On"
                                            } else {
                                                "Off"
                                            },
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .mt_3()
                                .flex()
                                .flex_wrap()
                                .gap_2()
                                .child(enhancement_status(
                                    "Voice clarity",
                                    format!("Saved {}%", mic.voice_clarity_level),
                                    mic.voice_clarity_enabled,
                                ))
                                .child(enhancement_status(
                                    "Vol. leveling",
                                    format!("Saved {}%", mic.volume_leveling_level),
                                    mic.volume_leveling_enabled,
                                ))
                                .child(enhancement_status(
                                    "Voice gate",
                                    format!("Saved {} dB", mic.voice_gate_threshold_db),
                                    mic.voice_gate_enabled,
                                )),
                        );
                } else {
                    thx_section =
                        thx_section.child(div().mt_2().text_xs().text_color(rgb(SAGE)).child(
                            "THX service is running, but mic properties could not be read.",
                        ));
                }
            }
            _ => {
                thx_section = thx_section.child(
                    div()
                        .mt_2()
                        .p_3()
                        .rounded_md()
                        .bg(rgb(0x3a3020))
                        .border_1()
                        .border_color(rgb(0x9b7a46))
                        .text_xs()
                        .text_color(rgb(0xe9c38b))
                        .child(
                            "THX Spatial Audio is unavailable. Software mic noise cancellation is inactive.",
                        ),
                );
            }
        }
        body = body.child(thx_section);

        body = body.child(eq_link(true, cx));

        let sidetone = self.headset_info.sidetone;
        #[cfg(windows)]
        let sidetone_controls = action_row()
            .child(
                styled_button("sidetone-down", "−", ButtonStyle::Secondary)
                    .aria_label("Decrease sidetone")
                    .px_2p5()
                    .py_1()
                    .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                        let current = this.headset_info.sidetone.unwrap_or(0);
                        let step = if event.modifiers().shift { 3 } else { 1 };
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::Sidetone(
                                current.saturating_sub(step),
                            ),
                            cx,
                        );
                    })),
            )
            .child(chip(
                sidetone.map_or("—".into(), |v| format!("{v} / 15")),
                sidetone.is_some_and(|v| v > 0),
            ))
            .child(
                styled_button("sidetone-up", "+", ButtonStyle::Secondary)
                    .aria_label("Increase sidetone")
                    .px_2p5()
                    .py_1()
                    .on_click(cx.listener(|this, event: &gpui::ClickEvent, _, cx| {
                        let current = this.headset_info.sidetone.unwrap_or(0);
                        let step = if event.modifiers().shift { 3 } else { 1 };
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::Sidetone(
                                (current + step).min(15),
                            ),
                            cx,
                        );
                    })),
            )
            .child(
                styled_button(
                    "sidetone-toggle",
                    if sidetone.is_some_and(|v| v > 0) {
                        "On"
                    } else {
                        "Off"
                    },
                    if sidetone.is_some_and(|v| v > 0) {
                        ButtonStyle::Selected
                    } else {
                        ButtonStyle::Secondary
                    },
                )
                .px_2p5()
                .py_1()
                .text_xs()
                .on_click(cx.listener(|this, _, _, cx| {
                    let next = if this.headset_info.sidetone.is_some_and(|v| v > 0) {
                        0
                    } else {
                        5
                    };
                    this.apply_headset_setting(
                        headset_switcher::HeadsetSettingWrite::Sidetone(next),
                        cx,
                    );
                })),
            );
        #[cfg(not(windows))]
        let sidetone_controls = action_row()
            .child(chip(
                sidetone.map_or("—".into(), |v| format!("{v} / 15")),
                sidetone.is_some_and(|v| v > 0),
            ))
            .child(switch_track(if sidetone.is_some_and(|v| v > 0) {
                1.
            } else {
                0.
            }));
        body = body.child(
            div()
                .py_3()
                .border_t_1()
                .border_color(rgb(FERN))
                .flex()
                .items_center()
                .justify_between()
                .flex_wrap()
                .gap_3()
                .child(
                    div()
                        .child(section_header(
                            "Sidetone",
                            ("Onboard firmware", BadgeTone::Firmware),
                        ))
                        .child(caption().child("Hear your own voice through the headset.")),
                )
                .child(sidetone_controls),
        );

        body = body.when_some(self.headset_write_error.clone(), |body, error| {
            body.child(
                div()
                    .mt_2()
                    .text_xs()
                    .text_color(rgb(0xe9c38b))
                    .child(error),
            )
        });

        body.child(page_footer(
            "Sidetone changes are saved on the headset.",
            self.busy || self.headset_write_busy,
            cx,
        ))
    }

    pub(super) fn headset_page(
        &self,
        link: Option<ConnectionState>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> Div {
        let connected = link == Some(ConnectionState::Connected);
        let mut body = div().child(
            div()
                .rounded_xl()
                .bg(rgb(PINE))
                .px_5()
                .py_3()
                .flex()
                .items_center()
                .child(
                    div()
                        .flex_1()
                        .child(caption().text_color(rgb(SAGE)).child("HEADSET"))
                        .child(
                            div()
                                .text_2xl()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .child("BlackShark V3 Pro"),
                        )
                        .child(caption().child(if connected {
                            "Connected via 2.4 GHz receiver"
                        } else {
                            "Headset unavailable"
                        }))
                        .child(eq_link(false, cx)),
                )
                .when(!self.appearance.hide_art, |d| {
                    d.child(
                        gpui::img(raster("headset", 146., window))
                            .size(px(if self.appearance.compact { 104. } else { 144. })),
                    )
                }),
        );

        // ANC
        let anc = self.headset_info.anc;
        let saved_level = anc.map_or(4, |a| a.level.clamp(1, 4));
        #[cfg(windows)]
        let anc_controls = action_row()
            .flex_wrap()
            .child(
                chip_button(
                    "anc-off",
                    "Off",
                    anc.is_some_and(|a| a.mode == AncMode::Off),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply_headset_setting(
                        headset_switcher::HeadsetSettingWrite::Anc(headset_switcher::AncState {
                            mode: AncMode::Off,
                            level: saved_level,
                        }),
                        cx,
                    );
                })),
            )
            .child(
                chip_button("anc-on", "ANC", anc.is_some_and(|a| a.mode == AncMode::Anc)).on_click(
                    cx.listener(move |this, _, _, cx| {
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::Anc(
                                headset_switcher::AncState {
                                    mode: AncMode::Anc,
                                    level: saved_level,
                                },
                            ),
                            cx,
                        );
                    }),
                ),
            )
            .child(
                chip_button(
                    "anc-ambient",
                    "Ambient",
                    anc.is_some_and(|a| a.mode == AncMode::Ambient),
                )
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.apply_headset_setting(
                        headset_switcher::HeadsetSettingWrite::Anc(headset_switcher::AncState {
                            mode: AncMode::Ambient,
                            level: saved_level,
                        }),
                        cx,
                    );
                })),
            )
            .child(
                styled_button("anc-level-down", "−", ButtonStyle::Secondary)
                    .aria_label("Decrease ANC level")
                    .px_2()
                    .py_1()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let mode = this.headset_info.anc.map_or(AncMode::Anc, |a| a.mode);
                        let next = saved_level.saturating_sub(1).max(1);
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::Anc(
                                headset_switcher::AncState { mode, level: next },
                            ),
                            cx,
                        );
                    })),
            )
            .child(chip(
                format!("L{saved_level}"),
                anc.is_some_and(|a| a.mode != AncMode::Off),
            ))
            .child(
                styled_button("anc-level-up", "+", ButtonStyle::Secondary)
                    .aria_label("Increase ANC level")
                    .px_2()
                    .py_1()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        let mode = this.headset_info.anc.map_or(AncMode::Anc, |a| a.mode);
                        let next = (saved_level + 1).min(4);
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::Anc(
                                headset_switcher::AncState { mode, level: next },
                            ),
                            cx,
                        );
                    })),
            );
        #[cfg(not(windows))]
        let anc_controls = action_row()
            .child(chip("Off", anc.is_some_and(|a| a.mode == AncMode::Off)))
            .child(chip("ANC", anc.is_some_and(|a| a.mode == AncMode::Anc)))
            .child(chip(
                "Ambient",
                anc.is_some_and(|a| a.mode == AncMode::Ambient),
            ));
        body = body.child(
            div()
                .py_3()
                .border_t_1()
                .border_color(rgb(FERN))
                .child(
                    div()
                        .flex()
                        .items_center()
                        .justify_between()
                        .flex_wrap()
                        .gap_2()
                        .child(section_header(
                            "Active noise cancellation",
                            ("Onboard firmware", BadgeTone::Firmware),
                        ))
                        .child(anc_controls),
                )
                .child(caption().mt_1().child("Level range is 1–4 on the headset.")),
        );

        // Power & wireless
        let led = self.headset_info.led_status;
        let auto_off = self.headset_info.auto_power_off_minutes;
        let hs_mode = self.headset_info.hyperspeed_mode;
        #[cfg(windows)]
        let led_controls = action_row()
            .child(
                chip_button("led-0", "Off", led == Some(0)).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::LedStatus(0),
                            cx,
                        );
                    },
                )),
            )
            .child(
                chip_button("led-1", "Mode 1", led == Some(1)).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::LedStatus(1),
                            cx,
                        );
                    },
                )),
            )
            .child(
                chip_button("led-2", "Mode 2", led == Some(2)).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::LedStatus(2),
                            cx,
                        );
                    },
                )),
            );
        #[cfg(not(windows))]
        let led_controls = action_row()
            .child(chip("Off", led == Some(0)))
            .child(chip("Mode 1", led == Some(1)))
            .child(chip("Mode 2", led == Some(2)));

        #[cfg(windows)]
        let auto_off_controls = action_row()
            .child(
                chip_button("sleep-15", "15 min", auto_off == Some(15)).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::AutoPowerOff(15),
                            cx,
                        );
                    },
                )),
            )
            .child(
                chip_button("sleep-30", "30 min", auto_off == Some(30)).on_click(cx.listener(
                    |this, _, _, cx| {
                        this.apply_headset_setting(
                            headset_switcher::HeadsetSettingWrite::AutoPowerOff(30),
                            cx,
                        );
                    },
                )),
            )
            .when(auto_off.is_some_and(|m| m != 15 && m != 30), |row| {
                let label = match auto_off {
                    Some(0) => "Off".into(),
                    Some(m) => format!("{m} min"),
                    None => "Unread".into(),
                };
                row.child(chip(label, true))
            });
        #[cfg(not(windows))]
        let auto_off_controls = chip(
            match auto_off {
                Some(0) => "Off".into(),
                Some(m) => format!("{m} min"),
                None => "Unread".into(),
            },
            auto_off.is_some_and(|m| m > 0),
        );

        #[cfg(windows)]
        let hs_controls = action_row()
            .child(
                chip_button(
                    "hs-range",
                    "Range",
                    hs_mode == Some(headset_switcher::HyperSpeedMode::Range),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.apply_headset_setting(
                        headset_switcher::HeadsetSettingWrite::HyperSpeed(
                            headset_switcher::HyperSpeedMode::Range,
                        ),
                        cx,
                    );
                })),
            )
            .child(
                chip_button(
                    "hs-ull",
                    "Ultra low latency",
                    hs_mode == Some(headset_switcher::HyperSpeedMode::UltraLowLatency),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.apply_headset_setting(
                        headset_switcher::HeadsetSettingWrite::HyperSpeed(
                            headset_switcher::HyperSpeedMode::UltraLowLatency,
                        ),
                        cx,
                    );
                })),
            );
        #[cfg(not(windows))]
        let hs_controls = chip(
            hs_mode.map_or("Unread", |mode| mode.label()),
            matches!(
                hs_mode,
                Some(headset_switcher::HyperSpeedMode::UltraLowLatency)
            ),
        );

        body =
            body.child(
                div()
                    .py_3()
                    .border_t_1()
                    .border_color(rgb(FERN))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .mb_2()
                            .child("Power & wireless"),
                    )
                    .child(
                        div()
                            .py_1p5()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(div().child("Receiver LED indicator").child(
                                caption().child("Status light mode on the 2.4 GHz USB dongle."),
                            ))
                            .child(led_controls),
                    )
                    .child(
                        div()
                            .py_1p5()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .child("Auto power-off")
                                    .child(caption().child("Sleep timeout when idle.")),
                            )
                            .child(auto_off_controls),
                    )
                    .child(
                        div()
                            .py_1p5()
                            .flex()
                            .items_center()
                            .justify_between()
                            .gap_3()
                            .child(
                                div()
                                    .child("HyperSpeed wireless mode")
                                    .child(caption().child("Latency mode over 2.4 GHz wireless.")),
                            )
                            .child(hs_controls),
                    ),
            );

        // Hardware controls
        let roller = self.headset_info.roller_function;
        let bt_call = self.headset_info.bt_call_action;
        #[cfg(windows)]
        let bt_call_controls = action_row()
            .flex_wrap()
            .child(
                chip_button(
                    "bt-call-none",
                    "Do nothing",
                    bt_call == Some(headset_switcher::BtCallAction::DoNothing),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.apply_headset_setting(
                        headset_switcher::HeadsetSettingWrite::BtCallAction(
                            headset_switcher::BtCallAction::DoNothing,
                        ),
                        cx,
                    );
                })),
            )
            .child(
                chip_button(
                    "bt-call-lower",
                    "Lower volume",
                    bt_call == Some(headset_switcher::BtCallAction::LowerVolume),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.apply_headset_setting(
                        headset_switcher::HeadsetSettingWrite::BtCallAction(
                            headset_switcher::BtCallAction::LowerVolume,
                        ),
                        cx,
                    );
                })),
            )
            .child(
                chip_button(
                    "bt-call-mute",
                    "Mute",
                    bt_call == Some(headset_switcher::BtCallAction::Mute),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.apply_headset_setting(
                        headset_switcher::HeadsetSettingWrite::BtCallAction(
                            headset_switcher::BtCallAction::Mute,
                        ),
                        cx,
                    );
                })),
            );
        #[cfg(not(windows))]
        let bt_call_controls = chip(bt_call.map_or("Unread", |a| a.label()), bt_call.is_some());
        #[cfg(windows)]
        let roller_controls = action_row()
            .flex_wrap()
            .child(
                chip_button(
                    "roller-balance",
                    "Game/Chat balance",
                    roller == Some(headset_switcher::RollerFunction::GameChatBalance),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.apply_headset_setting(
                        headset_switcher::HeadsetSettingWrite::RollerFunction(
                            headset_switcher::RollerFunction::GameChatBalance,
                        ),
                        cx,
                    );
                })),
            )
            .child(
                chip_button(
                    "roller-bt",
                    "Bluetooth volume",
                    roller == Some(headset_switcher::RollerFunction::BluetoothVolume),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.apply_headset_setting(
                        headset_switcher::HeadsetSettingWrite::RollerFunction(
                            headset_switcher::RollerFunction::BluetoothVolume,
                        ),
                        cx,
                    );
                })),
            );
        #[cfg(not(windows))]
        let roller_controls = chip(roller.map_or("Unread", |r| r.label()), roller.is_some());
        body =
            body.child(
                div()
                    .py_3()
                    .border_t_1()
                    .border_color(rgb(FERN))
                    .child(
                        div()
                            .py_1p5()
                            .flex()
                            .items_center()
                            .justify_between()
                            .flex_wrap()
                            .gap_3()
                            .child(
                                div()
                                    .child(section_header(
                                        "Balance dial function",
                                        ("Onboard firmware", BadgeTone::Firmware),
                                    ))
                                    .child(caption().child("Physical roller on the right earcup.")),
                            )
                            .child(roller_controls),
                    )
                    .child(
                        div()
                            .py_1p5()
                            .flex()
                            .items_center()
                            .justify_between()
                            .flex_wrap()
                            .gap_3()
                            .child(div().child("Bluetooth incoming call").child(
                                caption().child("What happens to PC audio during a BT call."),
                            ))
                            .child(bt_call_controls),
                    ),
            );

        body = body.when_some(self.headset_write_error.clone(), |body, error| {
            body.child(
                div()
                    .mt_2()
                    .text_xs()
                    .text_color(rgb(0xe9c38b))
                    .child(error),
            )
        });

        body.child(page_footer(
            "All onboard controls write with readback · firmware updates still use Razer's updater.",
            self.busy || self.headset_write_busy,
            cx,
        ))
    }
}

#[cfg(test)]
mod eq_tests {
    use super::*;

    #[test]
    fn comparing_drafts_keeps_both_curves_and_marks_original_clean() {
        let mut comparison = Comparison::default();
        let original = [0; EQ_BAND_COUNT];
        let a = [2; EQ_BAND_COUNT];
        let b = [-3; EQ_BAND_COUNT];
        assert_eq!(comparison.swap(a, original), None);
        assert_eq!(comparison.swap(b, original), Some(a));
        assert_eq!(comparison.swap(a, original), Some(b));
    }

    #[test]
    fn maps_pointer_coordinates_to_expected_band_and_gain() {
        assert_eq!(
            eq_band_and_gain(0.0, 14.0, 500.0, 200.0, 14.0),
            Some((0, 12))
        );
        assert_eq!(
            eq_band_and_gain(250.0, 100.0, 500.0, 200.0, 14.0),
            Some((5, 0))
        );
        assert_eq!(
            eq_band_and_gain(499.0, 186.0, 500.0, 200.0, 14.0),
            Some((9, -12))
        );
        // Dragging past top or bottom clamps cleanly to ±12 dB.
        assert_eq!(eq_gain_from_y(-50.0, 200.0, 14.0), 12);
        assert_eq!(eq_gain_from_y(300.0, 200.0, 14.0), -12);
    }
}
