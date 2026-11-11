//! Pre-scales the 3328x3328 source PNGs in ../assets down to tray size and
//! writes raw RGBA buffers into OUT_DIR. The binary embeds those, so there is
//! no PNG decoding or resizing at runtime.

use image::imageops::FilterType;
use std::{env, fs, path::PathBuf};

/// 22pt menu bar icon at 2x (retina).
const SIZE: u32 = 44;

const FRAMES: &[(&str, &str)] = &[
    ("frame1.png", "frame1_dark.rgba"),
    ("frame2.png", "frame2_dark.rgba"),
    ("frame1-blackpng.png", "frame1_light.rgba"),
    ("frame2-black.png", "frame2_light.rgba"),
];

fn main() {
    let assets = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../assets");
    let out = PathBuf::from(env::var("OUT_DIR").unwrap());

    for (src, dst) in FRAMES {
        let path = assets.join(src);
        println!("cargo:rerun-if-changed={}", path.display());
        let img = image::open(&path)
            .unwrap_or_else(|e| panic!("failed to open {}: {e}", path.display()))
            .resize_exact(SIZE, SIZE, FilterType::Lanczos3)
            .into_rgba8();
        fs::write(out.join(dst), img.as_raw()).unwrap();
        // Small PNG of the same frame, decoded once into an NSImage on macOS.
        img.save(out.join(dst).with_extension("png")).unwrap();
    }
    println!("cargo:rustc-env=FRAME_SIZE={SIZE}");
}
