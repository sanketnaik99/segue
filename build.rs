use image::{RgbaImage, imageops::FilterType};
use std::{env, path::PathBuf};

// Filter premultiplied colors so transparent pixels cannot tint the edges.
fn variants(source: &str, name: &str, sizes: &[u32]) {
    println!("cargo:rerun-if-changed=assets/{source}");
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut original = image::open(format!("assets/{source}"))
        .unwrap()
        .into_rgba32f();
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

fn main() {
    variants("segue.png", "mark", &[36, 45, 54, 72]);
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
