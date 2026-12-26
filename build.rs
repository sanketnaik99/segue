use image::{RgbaImage, imageops::FilterType};
use std::{env, path::PathBuf};

#[allow(dead_code)]
#[path = "src/studio/theme.rs"]
mod theme;

// Filter premultiplied colors so transparent pixels cannot tint the edges.
fn variants(source: &str, name: &str, sizes: &[u32]) {
    println!("cargo:rerun-if-changed=assets/{source}");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let original = image::open(format!("assets/{source}"))
        .unwrap()
        .into_rgba32f();
    save_variants(&out, original, name, sizes);
}

fn save_variants(
    out: &std::path::Path,
    mut original: image::Rgba32FImage,
    name: &str,
    sizes: &[u32],
) {
    for pixel in original.pixels_mut() {
        let alpha = pixel[3];
        for color in &mut pixel.0[..3] {
            *color *= alpha;
        }
    }
    for &size in sizes {
        let scaled = image::imageops::resize(&original, size, size, FilterType::Triangle);
        let output = RgbaImage::from_fn(size, size, |x, y| {
            let [r, g, b, a] = scaled.get_pixel(x, y).0;
            let channel = |v: f32| (v / a.max(f32::EPSILON) * 255.).round() as u8;
            image::Rgba([channel(r), channel(g), channel(b), (a * 255.).round() as u8])
        });
        output.save(out.join(format!("{name}-{size}.png"))).unwrap();
    }
}

fn marks() {
    println!("cargo:rerun-if-changed=assets/segue.png");
    println!("cargo:rerun-if-changed=src/studio/theme.rs");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let original = image::open("assets/segue.png").unwrap().into_rgba32f();
    let sizes = [32, 36, 45, 54, 72];
    let mut assets = String::from("&[\n");
    for theme in theme::Theme::ALL {
        let [_, surface, accent, text, ..] = theme.colors();
        let mut mark = original.clone();
        if theme != theme::Theme::Segue {
            let source = [channels(0x344e41), channels(0xa3b18a), channels(0xdad7cd)];
            let target = [channels(surface), channels(accent), channels(text)];
            for pixel in mark.pixels_mut() {
                let [r, g, b, a] = pixel.0;
                if a == 0. {
                    continue;
                }
                let rgb = [r, g, b];
                if let Some(fill) = source.iter().position(|color| *color == rgb) {
                    pixel.0[..3].copy_from_slice(&target[fill]);
                    continue;
                }
                // The source has three flat fills. Preserve antialiasing by
                // interpolating between the two fills at each edge.
                let mut best = f32::INFINITY;
                for (start, end) in [(0, 1), (0, 2), (1, 2)] {
                    let delta =
                        std::array::from_fn::<_, 3, _>(|i| source[end][i] - source[start][i]);
                    let amount = ((0..3)
                        .map(|i| (rgb[i] - source[start][i]) * delta[i])
                        .sum::<f32>()
                        / delta.iter().map(|v| v * v).sum::<f32>())
                    .clamp(0., 1.);
                    let error = (0..3)
                        .map(|i| (rgb[i] - source[start][i] - delta[i] * amount).powi(2))
                        .sum();
                    if error < best {
                        best = error;
                        for i in 0..3 {
                            pixel[i] =
                                target[start][i] + (target[end][i] - target[start][i]) * amount;
                        }
                    }
                }
            }
        }
        let name = format!("{}-mark", theme.id());
        save_variants(&out, mark, &name, &sizes);
        let tray = image::open(out.join(format!("{name}-32.png")))
            .unwrap()
            .into_rgba8();
        std::fs::write(out.join(format!("{name}.rgba")), tray.as_raw()).unwrap();
        for file in sizes
            .map(|size| format!("{name}-{size}.png"))
            .into_iter()
            .chain([format!("{name}.rgba")])
        {
            assets.push_str(&format!("variant!({file:?}),\n"));
        }
    }
    assets.push_str("]\n");
    std::fs::write(out.join("marks.rs"), assets).unwrap();
}

fn channels(color: u32) -> [f32; 3] {
    [16, 8, 0].map(|shift| ((color >> shift) & 0xff) as f32 / 255.)
}

fn studio_lighting() {
    println!("cargo:rerun-if-changed=assets/studio/backdrop.png");
    println!("cargo:rerun-if-changed=assets/studio/glow.png");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let backdrop = image::open("assets/studio/backdrop.png")
        .unwrap()
        .into_rgba8();
    let glow = image::open("assets/studio/glow.png").unwrap().into_rgba8();
    for (name, dark, light, tint) in [
        ("nightfall", [16, 21, 31], [28, 37, 52], [137, 203, 255]),
        ("juniper", [16, 29, 27], [27, 48, 44], [140, 225, 181]),
        ("porcelain", [244, 243, 238], [255, 255, 251], [40, 86, 179]),
        ("carbon", [21, 22, 23], [36, 38, 40], [228, 239, 120]),
        ("deep-sea", [13u8, 27, 42], [42u8, 62, 87], [119, 141, 169]),
        ("midnight-purple", [17, 0, 28], [58, 1, 92], [156, 73, 209]),
        (
            "monochrome-beach",
            [40, 47, 52],
            [40, 75, 99],
            [60, 110, 113],
        ),
        ("slate-teal", [27, 32, 40], [57, 62, 70], [0, 112, 121]),
        ("chocolate-stack", [45, 36, 36], [92, 61, 46], [184, 92, 56]),
        ("woodland-camp", [40, 54, 24], [71, 84, 42], [96, 108, 56]),
    ] {
        let mut themed = backdrop.clone();
        for pixel in themed.pixels_mut() {
            let amount = ((f32::from(pixel[1]) - 35.) / 65.).clamp(0., 1.);
            for channel in 0..3 {
                let start = f32::from(dark[channel]);
                pixel[channel] =
                    (start + (f32::from(light[channel]) - start) * amount).round() as u8;
            }
        }
        themed.save(out.join(format!("{name}-studio.png"))).unwrap();
        let mut themed = glow.clone();
        for pixel in themed.pixels_mut() {
            pixel.0[..3].copy_from_slice(&tint);
            pixel[3] = (f32::from(pixel[3]) * 0.60).round() as u8;
        }
        themed.save(out.join(format!("{name}-glow.png"))).unwrap();
    }
}

fn main() {
    studio_lighting();
    marks();
    variants(
        "blackshark-v3-pro.png",
        "headset",
        &[144, 216, 288, 400, 544, 800],
    );
    variants("eris-3-5.png", "speakers", &[400, 544, 800]);
    if std::env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("windows") {
        println!("cargo:rerun-if-changed=assets/segue.ico");
        winresource::WindowsResource::new()
            .set_icon("assets/segue.ico")
            .compile()
            .expect("embed the Segue icon");
    }
}
