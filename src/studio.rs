use super::*;
pub(crate) mod controls;
pub(crate) mod style;
mod theme;
use controls::*;
use gpui::{ObjectFit, StyledImage, img, relative};
use std::borrow::Cow;
pub(crate) use theme::Theme;

pub(crate) fn battery_indicator(n: u8, charging: bool) -> gpui::Div {
    use style::{MODE_PAUSED, SAGE, rgb};
    let color = rgb(match n {
        0..=5 => 0xf47777,
        6..=10 => 0xf49c58,
        11..=20 => MODE_PAUSED,
        _ => SAGE,
    });
    div()
        .flex()
        .items_center()
        .gap_1()
        .text_color(color)
        .child(battery_symbol(n, color, charging))
        .child(format!("{n}%"))
}

pub(crate) fn battery_symbol(n: u8, color: gpui::Rgba, charging: bool) -> gpui::Div {
    if charging {
        return div()
            .flex()
            .items_center()
            .child(style::icon(CHARGING, 17.).text_color(color));
    }
    div()
        .flex()
        .items_center()
        .child(
            div()
                .w(px(21.))
                .h(px(11.))
                .border_1()
                .border_color(color)
                .rounded(px(2.))
                .p(px(1.))
                .child(div().h_full().w(relative(f32::from(n) / 100.)).bg(color)),
        )
        .child(div().w(px(2.)).h(px(5.)).bg(color))
}

pub(crate) fn balance_status(balance: Option<u8>) -> gpui::Stateful<gpui::Div> {
    let label = match balance {
        Some(10) => "Game/Chat balance centered".into(),
        Some(step) => format!("Game/Chat balance {step} of 20"),
        None => "Game/Chat balance unknown".into(),
    };
    div()
        .id("headset-balance")
        .role(gpui::Role::Status)
        .aria_label(label)
}

pub(crate) fn balance_blocks(balance: Option<u8>, gap: gpui::Pixels) -> gpui::Div {
    div()
        .flex()
        .flex_1()
        .items_center()
        .gap(gap)
        .children((0..=20).map(|segment| {
            let lit = balance.is_some_and(|step| (step.min(10)..=step.max(10)).contains(&segment));
            div()
                .flex_1()
                .h(px(if segment == 10 { 14. } else { 8. }))
                .rounded_sm()
                .bg(rgb(if lit { SAGE } else { DUST }).alpha(if lit { 1. } else { 0.25 }))
        }))
}
pub fn title_bar(window: &Window, actions: gpui::Div) -> gpui::Div {
    let brand = div()
        .flex()
        .items_center()
        .flex_1()
        .h_full()
        .pl_4()
        .gap_2()
        .child(logo(36., window))
        .child(
            div()
                .text_2xl()
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child("Segue"),
        );
    #[cfg(windows)]
    let brand = brand.window_control_area(gpui::WindowControlArea::Drag);
    let bar = div()
        .flex()
        .items_center()
        .h(px(56.))
        .flex_none()
        .border_b_1()
        .border_color(rgb(FERN))
        .child(brand)
        .child(actions);
    #[cfg(windows)]
    {
        use gpui::WindowControlArea::{Close, Max, Min};
        // Windows handles clicks, double-clicks, dragging and the snap menu.
        let maximize = if window.is_maximized() {
            "\u{e923}"
        } else {
            "\u{e922}"
        };
        let mut controls = div().ml_3().flex().h_full();
        for (area, glyph) in [(Min, "\u{e921}"), (Max, maximize), (Close, "\u{e8bb}")] {
            controls = controls.child(
                div()
                    .window_control_area(area)
                    .flex()
                    .justify_center()
                    .items_center()
                    .w(px(46.))
                    .h_full()
                    .font_family("Segoe MDL2 Assets")
                    .text_size(px(11.))
                    .hover(move |s| {
                        s.bg(rgb(if matches!(area, Close) {
                            0xc42b1c
                        } else {
                            HUNTER
                        }))
                    })
                    .child(glyph),
            );
        }
        bar.child(controls)
    }
    #[cfg(not(windows))]
    {
        let _ = window;
        bar.pr_4()
    }
}

macro_rules! variant {
    ($name:literal) => {
        ($name, include_bytes!(concat!(env!("OUT_DIR"), "/", $name)))
    };
}

fn closest(name: &str, pixels: f32) -> &'static str {
    FILES
        .iter()
        .filter_map(|(path, _)| {
            let (base, size) = path.strip_suffix(".png")?.split_once('-')?;
            if base != name {
                return None;
            }
            let size = size.parse::<f32>().ok()?;
            Some((*path, (size - pixels).abs()))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .expect("missing image variants")
        .0
}

pub fn raster(name: &str, points: f32, window: &Window) -> &'static str {
    closest(name, points * window.scale_factor())
}

fn logo_path(theme: Theme, pixels: f32) -> String {
    let size = [32, 36, 45, 54, 72]
        .into_iter()
        .min_by(|a, b| ((*a as f32 - pixels).abs()).total_cmp(&(*b as f32 - pixels).abs()))
        .unwrap();
    format!("{}-mark-{size}.png", theme.id())
}

pub(crate) fn logo(points: f32, window: &Window) -> impl IntoElement {
    img(gpui::SharedString::from(logo_path(
        Theme::active(),
        points * window.scale_factor(),
    )))
    .size(px(points))
}

#[cfg(windows)]
pub(crate) fn tray_logo(theme: Theme) -> &'static [u8] {
    let path = format!("{}-mark.rgba", theme.id());
    MARKS.iter().find(|(key, _)| *key == path).unwrap().1
}

pub struct Assets;
const MARKS: &[(&str, &[u8])] = include!(concat!(env!("OUT_DIR"), "/marks.rs"));
const FILES: &[(&str, &[u8])] = &[
    variant!("headset-144.png"),
    variant!("headset-216.png"),
    variant!("headset-288.png"),
    variant!("headset-400.png"),
    variant!("headset-544.png"),
    variant!("headset-800.png"),
    variant!("speakers-400.png"),
    variant!("speakers-544.png"),
    variant!("speakers-800.png"),
    (
        "headset-1254.png",
        include_bytes!("../assets/blackshark-v3-pro.png"),
    ),
    (
        "speakers-1254.png",
        include_bytes!("../assets/eris-3-5.png"),
    ),
    (
        "studio.png",
        include_bytes!("../assets/studio/backdrop.png"),
    ),
    ("glow.png", include_bytes!("../assets/studio/glow.png")),
    variant!("nightfall-studio.png"),
    variant!("nightfall-glow.png"),
    variant!("juniper-studio.png"),
    variant!("juniper-glow.png"),
    variant!("porcelain-studio.png"),
    variant!("porcelain-glow.png"),
    variant!("carbon-studio.png"),
    variant!("carbon-glow.png"),
    variant!("deep-sea-studio.png"),
    variant!("deep-sea-glow.png"),
    variant!("midnight-purple-studio.png"),
    variant!("midnight-purple-glow.png"),
    variant!("monochrome-beach-studio.png"),
    variant!("monochrome-beach-glow.png"),
    variant!("slate-teal-studio.png"),
    variant!("slate-teal-glow.png"),
    variant!("chocolate-stack-studio.png"),
    variant!("chocolate-stack-glow.png"),
    variant!("woodland-camp-studio.png"),
    variant!("woodland-camp-glow.png"),
    (
        "landscape.png",
        include_bytes!("../assets/studio/landscape.png"),
    ),
    ("shadow.png", include_bytes!("../assets/studio/shadow.png")),
];
impl gpui::AssetSource for Assets {
    fn load(&self, path: &str) -> gpui::Result<Option<Cow<'static, [u8]>>> {
        Ok(FILES
            .iter()
            .chain(MARKS)
            .find(|(key, _)| *key == path)
            .map(|(_, bytes)| Cow::Borrowed(*bytes)))
    }
    fn list(&self, path: &str) -> gpui::Result<Vec<gpui::SharedString>> {
        Ok(FILES
            .iter()
            .chain(MARKS)
            .filter(|(key, _)| key.starts_with(path))
            .map(|(key, _)| (*key).into())
            .collect())
    }
}

#[derive(Debug, PartialEq, Eq, Copy, Clone)]
pub(super) enum Destination {
    Headset,
    Speakers,
    Other,
    Mixed,
    Unavailable,
}

pub(super) fn destination(p: &Playback, selected: &Selection) -> Destination {
    if !p
        .defaults
        .iter()
        .all(|d| d.as_ref().is_some_and(|id| p.available(id)))
    {
        return Destination::Unavailable;
    }
    let matches = |index: usize| selected.iter().filter(|id| **id == selected[index]).count() == 1;
    let [games, media, calls] = &p.defaults;
    if games == media && games == &selected[0] && calls == &selected[1] && matches(0) && matches(1)
    {
        Destination::Headset
    } else if games != media || games != calls {
        Destination::Mixed
    } else if games == &selected[2] && matches(2) {
        Destination::Speakers
    } else {
        Destination::Other
    }
}

// Coordinates are fractions of the Studio area, measured from the layer center.
pub(crate) fn layer(name: &'static str, x: f32, y: f32, w: f32, h: f32) -> impl IntoElement {
    let name = match (Theme::active(), name) {
        (Theme::Nightfall, "studio.png") => "nightfall-studio.png",
        (Theme::Nightfall, "glow.png") => "nightfall-glow.png",
        (Theme::Juniper, "studio.png") => "juniper-studio.png",
        (Theme::Juniper, "glow.png") => "juniper-glow.png",
        (Theme::Porcelain, "studio.png") => "porcelain-studio.png",
        (Theme::Porcelain, "glow.png") => "porcelain-glow.png",
        (Theme::Carbon, "studio.png") => "carbon-studio.png",
        (Theme::Carbon, "glow.png") => "carbon-glow.png",
        (Theme::DeepSea, "studio.png") => "deep-sea-studio.png",
        (Theme::DeepSea, "glow.png") => "deep-sea-glow.png",
        (Theme::MidnightPurple, "studio.png") => "midnight-purple-studio.png",
        (Theme::MidnightPurple, "glow.png") => "midnight-purple-glow.png",
        (Theme::MonochromeBeach, "studio.png") => "monochrome-beach-studio.png",
        (Theme::MonochromeBeach, "glow.png") => "monochrome-beach-glow.png",
        (Theme::SlateTeal, "studio.png") => "slate-teal-studio.png",
        (Theme::SlateTeal, "glow.png") => "slate-teal-glow.png",
        (Theme::ChocolateStack, "studio.png") => "chocolate-stack-studio.png",
        (Theme::ChocolateStack, "glow.png") => "chocolate-stack-glow.png",
        (Theme::WoodlandCamp, "studio.png") => "woodland-camp-studio.png",
        (Theme::WoodlandCamp, "glow.png") => "woodland-camp-glow.png",
        _ => name,
    };
    img(name)
        .absolute()
        .left(relative(x - w / 2.))
        .top(relative(y - h / 2.))
        .w(relative(w))
        .h(relative(h))
        .object_fit(ObjectFit::Fill)
}

// Store progress on the window so reopening never replays an old switch.
#[derive(Default)]
struct Transition<const MS: u16> {
    target: Option<f32>,
    start: Option<(std::time::Instant, f32)>,
}
impl<const MS: u16> Transition<MS> {
    fn frame(
        &mut self,
        target: Option<f32>,
        now: std::time::Instant,
        reduced: bool,
    ) -> Option<f32> {
        let previous = std::mem::replace(&mut self.target, target);
        let (Some(from), Some(to)) = (previous, target) else {
            self.start = None;
            return target;
        };
        if reduced {
            self.start = None;
            return target;
        }
        let current = match self.start {
            Some((at, value)) => {
                let t = (now.duration_since(at).as_secs_f32() / (MS as f32 / 1000.)).min(1.);
                if t >= 1. {
                    self.start = None;
                    from
                } else {
                    value + (from - value) * t * t * (3. - 2. * t)
                }
            }
            None => from,
        };
        if from != to {
            self.start = Some((now, current));
        }
        Some(current)
    }
}
impl Preview {
    fn headset_mic_status(&self) -> impl IntoElement {
        let muted = self.headset_controls.1;
        let mic = match muted {
            Some(true) => "Headset mic muted",
            Some(false) => "Headset mic unmuted",
            None => "Headset mic status unknown",
        };
        let (label, foreground, fill) = match muted {
            Some(true) => ("Mic muted", 0xffb4ac, 0x553431),
            Some(false) => ("Mic on", DUST, DEEP),
            None => ("Mic unknown", DUST, DEEP),
        };
        action_row()
            .id("headset-mic-status")
            .role(gpui::Role::Status)
            .aria_label(mic)
            .flex_none()
            .gap_1()
            .px_2p5()
            .py_1p5()
            .rounded_full()
            .bg(rgb(fill))
            .text_size(px(13.))
            .text_color(rgb(foreground))
            .child(
                icon(if muted == Some(true) { MIC_MUTED } else { MIC }, 15.)
                    .text_color(rgb(foreground)),
            )
            .child(div().font_weight(gpui::FontWeight::SEMIBOLD).child(label))
    }

    pub(crate) fn route_summary(&self, p: &Playback, stacked: bool) -> gpui::Div {
        let label = |i: usize| {
            let id = &p.defaults[i];
            if id.as_ref().is_some_and(|key| p.available(key)) {
                let mut indices = self.selected.iter().enumerate().filter(|(_, v)| *v == id);
                if let Some((index, _)) = indices.next()
                    && indices.next().is_none()
                {
                    return TARGETS[index].to_string();
                }
                return p.label(id).to_owned();
            }
            "Unavailable".into()
        };
        let card = |symbol: &'static [u8], name: &'static str, value: String| {
            action_row()
                .flex_1()
                .min_w_0()
                .rounded_xl()
                .bg(rgb(PINE))
                .px_4()
                .py(px(if stacked || self.appearance.compact {
                    8.
                } else {
                    14.
                }))
                .child(
                    div()
                        .rounded_lg()
                        .p_2()
                        .bg(rgb(SAGE).alpha(0.12))
                        .child(icon(symbol, 19.).text_color(rgb(SAGE))),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .when(!stacked, |d| d.flex_col())
                        .when(stacked, |d| d.items_center().gap_2())
                        .child(caption().flex_none().child(name))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .font_weight(gpui::FontWeight::SEMIBOLD)
                                .text_color(rgb(SAGE))
                                .child(value),
                        ),
                )
        };
        div()
            .flex()
            .gap_2()
            .when(stacked, |d| d.flex_col().gap_0())
            .child(card(
                GAME,
                "Games & media",
                if p.defaults[0] == p.defaults[1] {
                    label(0)
                } else {
                    "Split".into()
                },
            ))
            .child(card(CHAT, "Voice calls", label(2)))
    }
    pub(crate) fn balance_meter(&self) -> gpui::Div {
        let balance = self.headset_controls.0.filter(|step| *step <= 20);
        let label = |name: &str, value: Option<u8>| {
            value.map_or_else(
                || format!("{name} unknown"),
                |v| format!("{name} {}%", v * 5),
            )
        };
        div()
            .rounded_xl()
            .bg(rgb(PINE))
            .px_5()
            .py_3()
            .child(
                action_row()
                    .child(
                        div()
                            .flex_1()
                            .font_weight(gpui::FontWeight::MEDIUM)
                            .child("Game / Chat balance"),
                    )
                    .child(self.headset_mic_status()),
            )
            .child(
                balance_status(balance)
                    .mt_2()
                    .flex()
                    .items_center()
                    .gap_3()
                    .child(label("Game", balance.map(|v| 20 - v)))
                    .child(div().flex().flex_1().gap_1().children((0..20).map(|i| {
                        div().flex_1().h(px(10.)).rounded_sm().bg(
                            if balance.is_some_and(|v| i < 20 - v) {
                                rgb(SAGE)
                            } else {
                                rgb(DUST).alpha(0.32)
                            },
                        )
                    })))
                    .child(label("Chat", balance)),
            )
    }
    pub fn studio_preview() -> Self {
        let mut view = Self::setup_preview();
        view.selected = ["0", "1", "2"].map(|id| Some(id.into()));
        view.monitor = Some(Default::default());
        view.battery = Some(78);
        view.headset_controls = (Some(8), Some(true));
        view.apply_synthetic_device_details(false);
        view.update_simulated_playback();
        view
    }

    pub fn apply_synthetic_device_details(&mut self, thx_absent: bool) {
        self.capture_mic = Some(headset_switcher::CaptureMicStatus {
            name: "Microphone (BlackShark V3 Pro XBOX - Chat)".into(),
            volume: 85,
            muted: false,
        });
        self.thx_status = Some(if thx_absent {
            headset_switcher::ThxStatus {
                service_installed: false,
                service_running: false,
                mic: None,
            }
        } else {
            headset_switcher::ThxStatus {
                service_installed: true,
                service_running: true,
                mic: Some(headset_switcher::ThxMicSettings {
                    noise_cancellation_enabled: true,
                    noise_cancellation_level: 35,
                    voice_clarity_enabled: false,
                    voice_clarity_level: 55,
                    volume_leveling_enabled: false,
                    volume_leveling_level: 55,
                    voice_gate_enabled: false,
                    voice_gate_threshold_db: -55,
                }),
            }
        });
        self.headset_info = headset_switcher::HeadsetInfo {
            firmware_version: Some("1.4.4.0".into()),
            anc: Some(headset_switcher::AncState {
                mode: headset_switcher::AncMode::Off,
                level: 4,
            }),
            sidetone: Some(0),
            auto_power_off_minutes: Some(15),
            hyperspeed_mode: Some(headset_switcher::HyperSpeedMode::UltraLowLatency),
            mic_preset_eq: Some(headset_switcher::MicPresetEq::Conference),
            mic_custom_eq: Some([-4, -3, -2, -1, 0, 1, 2, 2, 1, 0]),
            speaker_eq_slots: vec![
                headset_switcher::SpeakerEqSlot {
                    index: 0,
                    voice_prompt_index: 0,
                    enabled: true,
                    active: true,
                    cloud_eq_id: 0,
                    custom: false,
                    bands: Some([0; 10]),
                },
                headset_switcher::SpeakerEqSlot {
                    index: 1,
                    voice_prompt_index: 1,
                    enabled: true,
                    active: false,
                    cloud_eq_id: 1,
                    custom: false,
                    bands: Some([2, 2, 4, 3, 1, -1, 2, 3, 2, 2]),
                },
                headset_switcher::SpeakerEqSlot {
                    index: 2,
                    voice_prompt_index: 3,
                    enabled: true,
                    active: false,
                    cloud_eq_id: 3,
                    custom: false,
                    bands: Some([3, 3, 2, -1, -3, -2, 2, 3, 2, 2]),
                },
                headset_switcher::SpeakerEqSlot {
                    index: 3,
                    voice_prompt_index: 2,
                    enabled: true,
                    active: false,
                    cloud_eq_id: 2,
                    custom: false,
                    bands: Some([2, 1, 0, 0, 1, -1, 0, 2, 2, 2]),
                },
            ],
            led_status: Some(1),
            roller_function: Some(headset_switcher::RollerFunction::GameChatBalance),
            bt_call_action: Some(headset_switcher::BtCallAction::DoNothing),
        };
    }
    fn simulate_link(&mut self, next: ConnectionState) {
        if !self.simulated {
            return;
        }
        if let Some(Ok((_, link))) = &mut self.snapshot {
            *link = next;
            self.update_simulated_playback();
        }
    }

    pub(super) fn update_simulated_playback(&mut self) {
        if let (Some(monitor), Some(Ok((p, link)))) = (&mut self.monitor, &mut self.snapshot)
            && let Some(changes) = monitor.observe(p, *link, &self.selected)
        {
            for (role, next) in p.defaults.iter_mut().zip(changes) {
                if next.is_some() {
                    *role = next;
                }
            }
        }
    }
    pub fn studio(
        &self,
        p: &Playback,
        link: ConnectionState,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let dest = destination(p, &self.selected);
        let width = f32::from(window.viewport_size().width) - settings::SIDEBAR_WIDTH - 40.;
        let unit = (width / 100.)
            .min(f32::from(window.viewport_size().height) / 64.)
            .clamp(5., 11.);
        let (title, subtitle) = match dest {
            Destination::Headset => ("Headset", "BlackShark V3 Pro for Xbox"),
            Destination::Speakers => ("Speakers", p.label(&p.defaults[0])),
            Destination::Mixed => ("Mixed outputs", "Windows roles use different devices"),
            Destination::Other => ("Other output", p.label(&p.defaults[0])),
            Destination::Unavailable => ("Unavailable", "Check Windows playback devices"),
        };
        let mut scene = div()
            .relative()
            .overflow_hidden()
            .flex_1()
            .rounded_xl()
            .min_h(px(232.))
            .child(layer("studio.png", 0.5, 0.5, 1., 1.));
        let height = f32::from(window.viewport_size().height) - 310.;
        let scale = window.scale_factor();
        let product = |path: &'static str, x: f32, y: f32, w: f32| {
            img(closest(path, width.min(height * 24. / 13.) * w * scale))
                .absolute()
                .left(relative(x - w / 2.))
                .top(relative(y - w * 12. / 13.))
                .w(relative(w))
                .h(relative(w * 24. / 13.))
        };
        let target = match dest {
            Destination::Headset => Some(0.),
            Destination::Speakers => Some(1.),
            _ => None,
        };
        let now = std::time::Instant::now();
        let motion = window.use_state(cx, |_, _| Transition::<460>::default());
        let reduced = cx.reduce_motion();
        let frame = motion.update(cx, |state, _| state.frame(target, now, reduced));
        if frame != target {
            window.request_animation_frame();
        }
        if let Some(t) = frame.filter(|_| !self.appearance.hide_art) {
            scene = scene.child(layer(
                "glow.png",
                0.76 - 0.03 * t,
                0.52,
                0.77 + 0.11 * t,
                1.66,
            ));
            let group = |opacity: f32| div().absolute().inset_0().opacity(opacity);
            // Keep each product at its resting height and scale. Its shadows
            // travel the same distance so the whole group slides as one.
            let travel = 0.09;
            if t < 1. {
                let x = -travel * t;
                scene = scene.child(
                    group(1. - t)
                        .child(layer("shadow.png", 0.75 + x, 0.86, 0.64, 0.22))
                        .child(product("headset", 0.75 + x, 0.47, 0.52)),
                );
            }
            if t > 0. {
                let x = travel * (1. - t);
                scene = scene.child(
                    group(t)
                        .child(layer("shadow.png", 0.63 + x, 0.88, 0.44, 0.24))
                        .child(layer("shadow.png", 0.86 + x, 0.88, 0.44, 0.24))
                        .child(product("speakers", 0.745 + x, 0.52, 0.5)),
                );
            }
        } else {
            scene = scene.child(layer("glow.png", 0.91, 0.5, 0.9, 1.8));
        }
        let battery = self.battery.filter(|_| link == ConnectionState::Connected);
        let wireless = match link {
            ConnectionState::Connected => "Headset connected",
            ConnectionState::Disconnected => "Headset disconnected",
            ConnectionState::Unknown => "Wireless status unknown",
        };
        let illustrated = !self.appearance.hide_art
            && matches!(dest, Destination::Headset | Destination::Speakers);
        let info = div()
            .absolute()
            .left(relative(0.05))
            .top(relative(0.15))
            .w(relative(if illustrated { 0.49 } else { 0.84 }))
            .child(
                div()
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .text_size(px((unit * 1.55).max(11.)))
                    .text_color(rgb(DUST))
                    .child("WINDOWS PLAYBACK"),
            )
            .child(
                div()
                    .id("playback-destination")
                    .role(gpui::Role::Heading)
                    .aria_level(1)
                    .aria_label(format!("Windows default: {title}. {subtitle}"))
                    .mt_3()
                    .text_size(px(unit * 6.3))
                    .line_height(px(unit * 7.4))
                    .child(title),
            )
            .child(
                div()
                    .id("device-name")
                    .tooltip({
                        let name = subtitle.to_owned();
                        move |_, cx| cx.new(|_| controls::Hint(name.clone())).into()
                    })
                    .text_size(px((unit * 2.1).max(14.)))
                    .truncate()
                    .child(subtitle.to_owned()),
            )
            .child(
                action_row()
                    .mt_4()
                    .flex_wrap()
                    .child(
                        action_row()
                            .id("wireless-status")
                            .role(gpui::Role::Status)
                            .aria_label(battery.map_or_else(
                                || wireless.to_owned(),
                                |n| {
                                    if self.charging == Some(true) {
                                        format!("{wireless}, charging {n}%")
                                    } else {
                                        format!("{wireless}, battery {n}%")
                                    }
                                },
                            ))
                            .flex_none()
                            .gap_1()
                            .px_2p5()
                            .py_1p5()
                            .rounded_full()
                            .bg(rgb(DEEP))
                            .text_size(px(13.))
                            .child(icon(wireless_icon(link), 15.).text_color(rgb(SAGE)))
                            .child(match link {
                                ConnectionState::Connected
                                    if self.charging == Some(true) && battery.is_some() =>
                                {
                                    "Charging"
                                }
                                ConnectionState::Connected if battery.is_some() => "Connected",
                                ConnectionState::Connected => "Headset connected",
                                ConnectionState::Disconnected => "Headset disconnected",
                                ConnectionState::Unknown => "Link unknown",
                            })
                            .children(
                                battery.map(|n| battery_indicator(n, self.charging == Some(true))),
                            ),
                    )
                    .when(link == ConnectionState::Connected, |row| {
                        let row = if let Some(thx) = &self.thx_status {
                            let (nc_text, nc_fg, nc_bg) = if !thx.active() {
                                ("THX absent".to_string(), 0xe9c38b, 0x3a3020)
                            } else if let Some(mic) = &thx.mic
                                && mic.noise_cancellation_enabled
                            {
                                (
                                    format!("NC {}%", mic.noise_cancellation_level),
                                    0xb5d69b,
                                    DEEP,
                                )
                            } else {
                                ("NC off".to_string(), DUST, DEEP)
                            };
                            row.child(
                                interactive(
                                    action_row()
                                        .id("studio-nc-status")
                                        .role(gpui::Role::Button)
                                        .aria_label(format!("Noise cancellation: {nc_text}"))
                                        .flex_none()
                                        .gap_1()
                                        .px_2p5()
                                        .py_1p5()
                                        .rounded_full()
                                        .bg(rgb(nc_bg))
                                        .text_size(px(13.))
                                        .text_color(rgb(nc_fg)),
                                    DUST,
                                )
                                .hover(|s| s.bg(rgb(HUNTER)))
                                .child(nc_text)
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.open_panel(settings::Panel::Microphone);
                                        cx.notify();
                                    },
                                )),
                            )
                        } else {
                            row
                        };
                        if let Some(anc) = self.headset_info.anc {
                            let anc_text = if anc.mode == headset_switcher::AncMode::Off {
                                "ANC Off".into()
                            } else {
                                format!("ANC L{}", anc.level)
                            };
                            row.child(
                                interactive(
                                    action_row()
                                        .id("studio-anc-status")
                                        .role(gpui::Role::Button)
                                        .aria_label(format!(
                                            "Active noise cancellation: {anc_text}"
                                        ))
                                        .flex_none()
                                        .gap_1()
                                        .px_2p5()
                                        .py_1p5()
                                        .rounded_full()
                                        .bg(rgb(DEEP))
                                        .text_size(px(13.))
                                        .text_color(rgb(DUST)),
                                    DUST,
                                )
                                .hover(|s| s.bg(rgb(HUNTER)))
                                .child(anc_text)
                                .on_click(cx.listener(
                                    |this, _, _, cx| {
                                        this.open_panel(settings::Panel::Headset);
                                        cx.notify();
                                    },
                                )),
                            )
                        } else {
                            row
                        }
                    }),
            );
        let routes = self.route_summary(p, false);
        div()
            .id("overview-page")
            .overflow_y_scroll()
            .flex()
            .flex_col()
            .flex_1()
            .min_h_0()
            .p(px(if self.appearance.compact { 12. } else { 20. }))
            .gap(px(if self.appearance.compact { 8. } else { 12. }))
            .child(
                action_row().flex_none().child(
                    div()
                        .text_2xl()
                        .font_weight(gpui::FontWeight::SEMIBOLD)
                        .child("Overview"),
                ),
            )
            .child(scene.child(info))
            .child(routes.flex_none())
            .when(link == ConnectionState::Connected, |page| {
                page.child(self.balance_meter().flex_none())
            })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn motion_reverses_without_jumping_and_skips_reduced_motion() {
        let mut state = Transition::<460>::default();
        let now = std::time::Instant::now();
        let half = now + std::time::Duration::from_millis(230);
        assert_eq!(state.frame(Some(0.), now, false), Some(0.));
        assert_eq!(state.frame(Some(1.), now, false), Some(0.));
        assert_eq!(state.frame(Some(1.), half, false), Some(0.5));
        assert_eq!(state.frame(Some(0.), half, false), Some(0.5));
        assert_eq!(state.frame(Some(0.), half, true), Some(0.));
        assert_eq!(state.frame(None, half, false), None);
        assert_eq!(state.frame(Some(1.), half, false), Some(1.));
    }

    #[test]
    fn studio_preview_keeps_wireless_and_defaults_independent() {
        use ConnectionState::*;
        let mut view = Preview::studio_preview();
        assert!(view.simulated && view.automatic());
        view.simulate_link(Disconnected);
        let (p, link) = view.snapshot.as_ref().unwrap().as_ref().unwrap();
        assert_eq!(*link, Disconnected);
        assert_eq!(destination(p, &view.selected), Destination::Speakers);
        view.simulate_link(Unknown);
        let (p, link) = view.snapshot.as_ref().unwrap().as_ref().unwrap();
        assert_eq!(*link, Unknown);
        assert_eq!(destination(p, &view.selected), Destination::Speakers);
        assert!(matches!(
            status_notice(p, *link, &view.selected, true),
            Some(Notice::Paused(_))
        ));
        view.simulate_link(Connected);
        let (p, link) = view.snapshot.as_ref().unwrap().as_ref().unwrap();
        assert_eq!(destination(p, &view.selected), Destination::Headset);
        assert_eq!(status_notice(p, *link, &view.selected, true), None);

        view.monitor = None;
        view.simulate_link(Disconnected);
        let (p, link) = view.snapshot.as_ref().unwrap().as_ref().unwrap();
        assert_eq!(*link, Disconnected);
        assert_eq!(destination(p, &view.selected), Destination::Headset);
    }

    #[test]
    fn studio_preview_preserves_manual_defaults_until_the_route_changes() {
        use ConnectionState::*;
        let mut view = Preview::studio_preview();
        let (p, _) = view.snapshot.as_mut().unwrap().as_mut().unwrap();
        p.defaults[2] = view.selected[2].clone();
        view.simulate_link(Connected);
        view.simulate_link(Unknown);
        view.simulate_link(Connected);
        let (p, link) = view.snapshot.as_ref().unwrap().as_ref().unwrap();
        assert_eq!(p.defaults[2], view.selected[2]);
        assert_eq!(
            status_notice(p, *link, &view.selected, true),
            Some(Notice::Different)
        );

        view.simulate_link(Disconnected);
        view.simulate_link(Connected);
        let (p, link) = view.snapshot.as_ref().unwrap().as_ref().unwrap();
        assert_eq!(p.defaults[2], view.selected[1]);
        assert_eq!(status_notice(p, *link, &view.selected, true), None);
    }

    #[test]
    fn raster_sizes_follow_display_pixels() {
        for theme in Theme::ALL {
            for (pixels, size) in [(30., 32), (36., 36), (54., 54), (80., 72)] {
                let path = logo_path(theme, pixels);
                assert_eq!(path, format!("{}-mark-{size}.png", theme.id()));
                assert!(MARKS.iter().any(|(key, _)| *key == path));
            }
        }
        assert_eq!(closest("headset", 144.), "headset-144.png");
        assert_eq!(closest("headset", 557.), "headset-544.png");
        assert_eq!(closest("speakers", 1037.), "speakers-1254.png");
    }

    #[test]
    fn artwork_follows_verified_roles() {
        let ids = ["game", "chat", "desk", "external"];
        let mut p = Playback {
            devices: ids
                .map(|id| headset_switcher::Device {
                    id: id.into(),
                    name: "Speakers".into(),
                    state: "active",
                })
                .into(),
            ..Default::default()
        };
        let selected = ["game", "chat", "desk"].map(|s| Some(s.into()));
        for (defaults, expected) in [
            (["game", "game", "chat"], Destination::Headset),
            (["desk"; 3], Destination::Speakers),
            (["external"; 3], Destination::Other),
            (["game", "desk", "chat"], Destination::Mixed),
            (["desk", "desk", "chat"], Destination::Mixed),
            (["missing"; 3], Destination::Unavailable),
        ] {
            p.defaults = defaults.map(|s| Some(s.into()));
            assert_eq!(destination(&p, &selected), expected);
        }
        p.defaults = std::array::from_fn(|_| None);
        assert_eq!(
            destination(&p, &Selection::default()),
            Destination::Unavailable
        );
    }
}

#[derive(Debug, PartialEq)]
pub enum Notice {
    Paused(String),
    Different,
    Preview,
}

pub fn status_notice(
    p: &Playback,
    link: ConnectionState,
    selected: &Selection,
    automatic: bool,
) -> Option<Notice> {
    match p.preview(link, selected) {
        Err(_) if link == ConnectionState::Unknown && automatic => Some(Notice::Paused(
            "Check the receiver. Segue will check again automatically.".into(),
        )),
        Err(reason) => Some(Notice::Paused(reason)),
        Ok(_) if !automatic => Some(Notice::Preview),
        Ok(changes) if changes.iter().any(Option::is_some) => Some(Notice::Different),
        Ok(_) => None,
    }
}

impl Notice {
    pub fn render(self, cx: &mut Context<Preview>) -> gpui::Div {
        use settings::Panel;
        let (title, body, action, panel) = match self {
            Self::Paused(reason) => ("Switching paused", reason, "Check outputs", Panel::Outputs),
            Self::Different => (
                "Windows defaults differ",
                "Segue keeps your current outputs until the next routing change.".into(),
                "Compare",
                Panel::Roles,
            ),
            Self::Preview => (
                "Auto-switch is off",
                "Windows keeps your current playback defaults.".into(),
                "Review outputs",
                Panel::Outputs,
            ),
        };
        div()
            .flex()
            .items_center()
            .gap_3()
            .px_5()
            .py_2()
            .bg(rgb(DEEP))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .id("switch-status")
                    .role(gpui::Role::Status)
                    .aria_label(format!("{title}. {body}"))
                    .child(
                        div()
                            .font_weight(gpui::FontWeight::SEMIBOLD)
                            .text_color(rgb(SAGE))
                            .child(title),
                    )
                    .child(body),
            )
            .child(
                button("review", action).on_click(cx.listener(move |this, _, _, cx| {
                    this.open_panel(panel);
                    cx.notify()
                })),
            )
    }
}

#[cfg(test)]
mod notice_tests {
    use super::*;
    #[test]
    fn status_reflects_observed_defaults_and_clears_on_recovery() {
        let mut view = Preview::studio_preview();
        let (mut p, link) = view.snapshot.take().unwrap().unwrap();
        let status = |p: &Playback, link, auto| status_notice(p, link, &view.selected, auto);
        assert_eq!(status(&p, link, true), None);
        assert_eq!(status(&p, link, false), Some(Notice::Preview));
        assert!(matches!(
            status(&p, ConnectionState::Unknown, true),
            Some(Notice::Paused(_))
        ));
        p.defaults[2] = view.selected[2].clone();
        assert_eq!(status(&p, link, true), Some(Notice::Different));
        let chat = p.devices.remove(1);
        assert!(matches!(status(&p, link, true), Some(Notice::Paused(_))));
        p.devices.push(chat);
        p.defaults[2] = view.selected[1].clone();
        assert_eq!(status(&p, link, true), None);
    }

    #[test]
    fn themes_round_trip_and_have_distinct_ids() {
        for theme in Theme::ALL {
            assert_eq!(
                Theme::from_id(theme.id()).map(Theme::label),
                Some(theme.label())
            );
        }
        assert_eq!(Theme::default().id(), "nightfall");
    }

    #[test]
    fn small_text_has_sufficient_contrast() {
        fn luminance(color: u32) -> f64 {
            [16, 8, 0]
                .into_iter()
                .zip([0.2126, 0.7152, 0.0722])
                .map(|(shift, weight)| {
                    let c = f64::from((color >> shift) & 255u32) / 255.;
                    weight
                        * if c <= 0.04045 {
                            c / 12.92
                        } else {
                            ((c + 0.055) / 1.055).powf(2.4)
                        }
                })
                .sum()
        }
        for theme in [
            Theme::Nightfall,
            Theme::Juniper,
            Theme::Porcelain,
            Theme::Carbon,
        ] {
            let [base, panel, accent, text, control, _, hover, _] = theme.colors();
            for (foreground, background) in [
                (text, base),
                (text, panel),
                (accent, base),
                (accent, panel),
                (text, control),
                (text, hover),
            ] {
                let a = luminance(foreground) + 0.05;
                let b = luminance(background) + 0.05;
                assert!(a.max(b) / a.min(b) >= 4.5, "{} contrast", theme.label());
            }
        }
        for (light, dark) in [
            (SAGE, DEEP),
            (DUST, PINE),
            (DUST, HUNTER),
            (DUST, DEEP),
            (DUST, style::HUNTER_HOVER),
        ] {
            assert!((luminance(light) + 0.05) / (luminance(dark) + 0.05) >= 4.5);
        }
    }
}
