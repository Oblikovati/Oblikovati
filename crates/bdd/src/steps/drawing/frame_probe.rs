// SPDX-License-Identifier: GPL-2.0-only
//! Pixel-level verification of rendered drawing frames (e.g., Basic tolerance rectangle) (#4301).

use crate::{steps::drawing::helpers::find_bounds, world::BddWorld};
use oblikovati_api::wire::CaptureViewportArgs;
use std::path::Path;

const CONTRAST_THRESHOLD: i32 = 45;
const EDGE_COVERAGE_NUM: usize = 7;
const EDGE_COVERAGE_DEN: usize = 10;

/// Decoded 8-bit RGBA viewport image for pixel assertions.
pub(crate) struct RgbaImage {
    pub(crate) width: u32,
    pub(crate) height: u32,
    pub(crate) pixels: Vec<u8>,
}

fn rgb_at(img: &RgbaImage, x: i32, y: i32) -> Option<[u8; 3]> {
    if x < 0 || y < 0 || x as u32 >= img.width || y as u32 >= img.height {
        return None;
    }
    let idx = ((y as u32 * img.width + x as u32) * 4) as usize;
    Some([img.pixels[idx], img.pixels[idx + 1], img.pixels[idx + 2]])
}

fn contrasts(a: [u8; 3], b: [u8; 3]) -> bool {
    let dr = (i32::from(a[0]) - i32::from(b[0])).abs();
    let dg = (i32::from(a[1]) - i32::from(b[1])).abs();
    let db = (i32::from(a[2]) - i32::from(b[2])).abs();
    dr + dg + db >= CONTRAST_THRESHOLD
}

fn local_background(img: &RgbaImage, [x, y, w, h]: [i32; 4]) -> [u8; 3] {
    let probes = [
        (x - 10, y - 10),
        (x + w + 10, y - 10),
        (x - 10, y + h + 10),
        (x + w + 10, y + h + 10),
    ];
    let samples: Vec<[u8; 3]> = probes
        .into_iter()
        .filter_map(|(px, py)| rgb_at(img, px, py))
        .collect();
    if samples.is_empty() {
        return [255, 255, 255];
    }
    let n = samples.len() as u32;
    [
        (samples.iter().map(|c| u32::from(c[0])).sum::<u32>() / n) as u8,
        (samples.iter().map(|c| u32::from(c[1])).sum::<u32>() / n) as u8,
        (samples.iter().map(|c| u32::from(c[2])).sum::<u32>() / n) as u8,
    ]
}

fn has_horizontal_edge(img: &RgbaImage, bg: [u8; 3], x_span: [i32; 2], y_band: [i32; 2]) -> bool {
    let total = (x_span[1] - x_span[0] + 1).max(1) as usize;
    (y_band[0]..=y_band[1]).any(|y| {
        let hits = (x_span[0]..=x_span[1])
            .filter(|&x| rgb_at(img, x, y).is_some_and(|c| contrasts(c, bg)))
            .count();
        hits * EDGE_COVERAGE_DEN >= total * EDGE_COVERAGE_NUM
    })
}

fn has_vertical_edge(img: &RgbaImage, bg: [u8; 3], y_span: [i32; 2], x_band: [i32; 2]) -> bool {
    let total = (y_span[1] - y_span[0] + 1).max(1) as usize;
    (x_band[0]..=x_band[1]).any(|x| {
        let hits = (y_span[0]..=y_span[1])
            .filter(|&y| rgb_at(img, x, y).is_some_and(|c| contrasts(c, bg)))
            .count();
        hits * EDGE_COVERAGE_DEN >= total * EDGE_COVERAGE_NUM
    })
}

/// True when all four sides of a rectangular outline surround `rect` (`[x, y, w, h]`) in `img`.
pub(crate) fn has_rectangular_frame(img: &RgbaImage, rect: [i32; 4]) -> bool {
    let [x, y, w, h] = rect;
    let bg = local_background(img, rect);
    let x_span = [x - 3, x + w + 3];
    let y_span = [y - 3, y + h + 3];
    has_horizontal_edge(img, bg, x_span, [y - 8, y - 2])
        && has_horizontal_edge(img, bg, x_span, [y + h + 2, y + h + 8])
        && has_vertical_edge(img, bg, y_span, [x - 7, x - 2])
        && has_vertical_edge(img, bg, y_span, [x + w + 2, x + w + 7])
}

fn decode_png_rgba(path: &Path) -> RgbaImage {
    let file = std::fs::File::open(path).expect("open captured PNG");
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::ALPHA);
    let mut reader = decoder.read_info().expect("decode PNG header");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("read PNG pixels");
    buf.truncate(info.buffer_size());
    let pixels = match info.color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        other => panic!("unsupported captured PNG color type {other:?}"),
    };
    RgbaImage {
        width: info.width,
        height: info.height,
        pixels,
    }
}

fn label_rect_in_image(world: &BddWorld, label: &str, img: &RgbaImage) -> [i32; 4] {
    let nodes = world.query_widgets().unwrap_or_default();
    let [wx, wy, ww, wh] = find_bounds(&nodes, |n| n.role == "frame")
        .or_else(|| world.shell.os_window.as_ref().map(|w| w.bounds))
        .expect("live window bounds for frame probe");
    let [lx, ly, lw, lh] = find_bounds(&nodes, |n| n.role == "label" && n.name.trim() == label)
        .unwrap_or_else(|| panic!("expected drawn label {label:?} with bounds for frame probe"));
    let sx = img.width as f32 / f32::from(ww.max(1));
    let sy = img.height as f32 / f32::from(wh.max(1));
    [
        (f32::from(lx - wx) * sx).round() as i32,
        (f32::from(ly - wy) * sy).round() as i32,
        (f32::from(lw) * sx).round() as i32,
        (f32::from(lh) * sy).round() as i32,
    ]
}

/// Capture the live framebuffer and assert a rectangular frame surrounds drawn `label`.
pub(crate) fn assert_label_has_rectangular_frame(world: &BddWorld, label: &str) {
    let dir = tempfile::tempdir().expect("frame probe tempdir");
    let path = dir.path().join("basic-frame-probe.png");
    world
        .client()
        .expect("wire client")
        .view()
        .capture(&CaptureViewportArgs {
            path: path.to_string_lossy().into_owned(),
        })
        .expect("capture framebuffer for basic-frame check");
    let img = decode_png_rgba(&path);
    let rect = label_rect_in_image(world, label, &img);
    assert!(
        has_rectangular_frame(&img, rect),
        "expected rectangular Basic frame around label {label:?} at framebuffer rect {rect:?}"
    );
}
