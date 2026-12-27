// SPDX-License-Identifier: GPL-2.0-only
//! Pixel-level verification of rendered drawing frames (e.g., Basic tolerance rectangle) (#4301).

use crate::{
    a11y::A11yNode, input::InputChannelProvenance, steps::drawing::helpers::find_bounds,
    world::BddWorld,
};
use oblikovati_api::wire::CaptureWindowArgs;
use std::path::Path;

const CONTRAST_THRESHOLD: i32 = 45;
const EDGE_COVERAGE_NUM: usize = 7;
const EDGE_COVERAGE_DEN: usize = 10;
const LOGICAL_LABEL_HEIGHT_PX: f32 = 14.0;

/// Decoded 8-bit RGBA viewport image for pixel assertions.
#[derive(Clone, Debug)]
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

fn local_background(img: &RgbaImage, [x, y, w, h]: [i32; 4], scale: f32) -> [u8; 3] {
    let off = scaled_px(10, scale);
    let probes = [
        (x - off, y - off),
        (x + w + off, y - off),
        (x - off, y + h + off),
        (x + w + off, y + h + off),
    ];
    let samples: Vec<[u8; 3]> = probes
        .into_iter()
        .filter_map(|(px, py)| rgb_at(img, px, py))
        .collect();
    let n = samples.len() as u32;
    if n == 0 {
        return [255, 255, 255];
    }
    [0, 1, 2].map(|c| (samples.iter().map(|s| u32::from(s[c])).sum::<u32>() / n) as u8)
}

fn row_has_edge(img: &RgbaImage, bg: [u8; 3], span: [i32; 2], b: i32, horiz: bool) -> bool {
    let total = (span[1] - span[0] + 1).max(1) as usize;
    let hits = (span[0]..=span[1])
        .filter(|&s| {
            let (x, y) = if horiz { (s, b) } else { (b, s) };
            rgb_at(img, x, y).is_some_and(|c| contrasts(c, bg))
        })
        .count();
    hits * EDGE_COVERAGE_DEN >= total * EDGE_COVERAGE_NUM
}

fn has_edge(img: &RgbaImage, bg: [u8; 3], span: [i32; 2], band: [i32; 2], horiz: bool) -> bool {
    (band[0]..=band[1]).any(|b| row_has_edge(img, bg, span, b, horiz))
}

/// True when all four sides of a rectangular outline surround `rect` (`[x, y, w, h]`) in `img`.
pub(crate) fn has_rectangular_frame(img: &RgbaImage, rect: [i32; 4], scale: f32) -> bool {
    let [x, y, w, h] = rect;
    let bg = local_background(img, rect, scale);
    let pad = scaled_px(3, scale);
    let inner = scaled_px(2, scale);
    let outer_x = scaled_px(7, scale);
    let outer_y = scaled_px(8, scale);
    let x_span = [x - pad, x + w + pad];
    let y_span = [y - pad, y + h + pad];
    has_edge(img, bg, x_span, [y - outer_y, y - inner], true)
        && has_edge(img, bg, x_span, [y + h + inner, y + h + outer_y], true)
        && has_edge(img, bg, y_span, [x - outer_x, x - inner], false)
        && has_edge(img, bg, y_span, [x + w + inner, x + w + outer_x], false)
}

fn to_rgba_pixels(color_type: png::ColorType, buf: Vec<u8>) -> Vec<u8> {
    match color_type {
        png::ColorType::Rgba => buf,
        png::ColorType::Rgb => buf
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|c| [c[0], c[1], c[2], 255])
            .collect(),
        other => panic!(
            "unsupported captured PNG color type: expected ColorType::Rgba or ColorType::Rgb, got {other:?}"
        ),
    }
}

fn decode_png_rgba(path: &Path) -> RgbaImage {
    let file = std::fs::File::open(path).expect("open captured PNG");
    let mut decoder = png::Decoder::new(std::io::BufReader::new(file));
    decoder.set_transformations(png::Transformations::ALPHA);
    let mut reader = decoder.read_info().expect("decode PNG header");
    let mut buf = vec![0u8; reader.output_buffer_size().expect("PNG size")];
    let info = reader.next_frame(&mut buf).expect("read PNG pixels");
    buf.truncate(info.buffer_size());
    RgbaImage {
        width: info.width,
        height: info.height,
        pixels: to_rgba_pixels(info.color_type, buf),
    }
}

fn scaled_px(px: i32, scale: f32) -> i32 {
    (px as f32 * scale.max(1.0)).round() as i32
}

/// Resolve the framebuffer client bounds in OS screen space, excluding OS titlebar/borders.
pub(crate) fn client_bounds_from_nodes(nodes: &[A11yNode], fallback: Option<[i16; 4]>) -> [i16; 4] {
    let [wx, wy, ww, wh] = find_bounds(nodes, |n| n.role == "frame")
        .or(fallback)
        .expect("live window bounds for frame probe");
    let ribbon = find_bounds(nodes, |n| n.name == "Ribbon");
    let cx = ribbon.map_or(wx, |r| r[0]);
    let cy = ribbon.map_or(wy, |r| r[1]);
    let cw = ribbon.map_or(ww, |r| r[2].max(1));
    let bottom = find_bounds(nodes, |n| n.role == "status bar")
        .map_or(wy.saturating_add(wh), |sb| sb[1].saturating_add(sb[3]));
    [cx, cy, cw, bottom.saturating_sub(cy).max(1)]
}

/// Map a drawn `label` node to framebuffer pixel coordinates and effective HiDPI scale.
///
/// `GuiFrameEngine` pre-scales AccessKit widget bounds by `layout_scale()`, so `"Ribbon"` width
/// can already match `img_size[0]` (`sx == 1.0`); the framebuffer label height `rect[3]` still
/// reflects the rendered DPI scale (`~14px * scale`).
pub(crate) fn resolve_label_frame_rect(
    nodes: &[A11yNode],
    fallback: Option<[i16; 4]>,
    label: &str,
    img_size: [u32; 2],
) -> ([i32; 4], f32) {
    let bounds = find_bounds(nodes, |n| n.role == "label" && n.name.trim() == label)
        .unwrap_or_else(|| panic!("expected drawn label {label:?} with bounds for frame probe"));
    let client = client_bounds_from_nodes(nodes, fallback);
    let (rect, [sx, sy]) = frame_rect(client, bounds, img_size);
    let scale = (rect[3] as f32 / LOGICAL_LABEL_HEIGHT_PX)
        .max(sx)
        .max(sy)
        .max(1.0);
    (rect, scale)
}

/// The place of `bounds` in the picture of the window, and the picture pixels per screen pixel.
fn frame_rect(
    [cx, cy, cw, ch]: [i16; 4],
    [lx, ly, lw, lh]: [i16; 4],
    img_size: [u32; 2],
) -> ([i32; 4], [f32; 2]) {
    let sx = img_size[0] as f32 / f32::from(cw.max(1));
    let sy = img_size[1] as f32 / f32::from(ch.max(1));
    let rect = [
        (f32::from(lx - cx) * sx).round() as i32,
        (f32::from(ly - cy) * sy).round() as i32,
        (f32::from(lw) * sx).round() as i32,
        (f32::from(lh) * sy).round() as i32,
    ];
    (rect, [sx, sy])
}

/// How many pixels in `rect` (`[x, y, w, h]`) are red, as the text of an invalid value.
pub(crate) fn red_pixels(img: &RgbaImage, [x, y, w, h]: [i32; 4]) -> usize {
    let is_red = |[r, g, b]: [u8; 3]| r > 150 && r / 2 > g && r / 2 > b;
    let rows = (y..y + h).flat_map(|row| (x..x + w).map(move |column| [column, row]));
    rows.filter_map(|[column, row]| rgb_at(img, column, row))
        .filter(|color| is_red(*color))
        .count()
}

/// Capture the window and count the red pixels in the widget with the name `name`.
pub(crate) fn red_pixels_of_widget(world: &mut BddWorld, name: &str) -> usize {
    let img = capture_framebuffer(world);
    let nodes = world.query_widgets().unwrap_or_default();
    let fallback = world.shell.os_window.as_ref().map(|w| w.bounds);
    let bounds = find_bounds(&nodes, |n| n.name.trim() == name)
        .unwrap_or_else(|| panic!("widget {name:?}: expected it on the screen"));
    let client = client_bounds_from_nodes(&nodes, fallback);
    let (rect, _) = frame_rect(client, bounds, [img.width, img.height]);
    red_pixels(&img, rect)
}

pub(crate) fn capture_framebuffer(world: &mut BddWorld) -> RgbaImage {
    let dir = tempfile::tempdir().expect("frame probe tempdir");
    let path = dir.path().join("basic-frame-probe.png");
    world
        .record_input(
            "viewport.captureWindow",
            InputChannelProvenance::PublicWireApi,
        )
        .expect("record viewport.captureWindow provenance");
    let args = CaptureWindowArgs {
        path: path.to_string_lossy().into_owned(),
    };
    world
        .client()
        .expect("wire client")
        .view()
        .capture_window(&args)
        .expect("capture window framebuffer for frame probe");
    decode_png_rgba(&path)
}

/// Capture the live framebuffer and assert a rectangular frame surrounds drawn `label`.
pub(crate) fn assert_label_has_rectangular_frame(world: &mut BddWorld, label: &str) {
    let img = capture_framebuffer(world);
    let nodes = world.query_widgets().unwrap_or_default();
    let fallback = world.shell.os_window.as_ref().map(|w| w.bounds);
    let (rect, scale) = resolve_label_frame_rect(&nodes, fallback, label, [img.width, img.height]);
    assert!(
        has_rectangular_frame(&img, rect, scale),
        "expected rectangular Basic frame around label {label:?} at framebuffer rect {rect:?} (scale {scale:.2})"
    );
}

/// The colors in areas of the screen (left, top, width, height), with `side` probes on each side.
/// All areas are of one frame.
pub(crate) fn pictures_at(
    world: &mut BddWorld,
    places: &[[i16; 4]],
    side: usize,
) -> Vec<Vec<[u8; 3]>> {
    let img = capture_framebuffer(world);
    // The image is the full window. A ribbon at a side or free of the window is smaller.
    let client = world.window_bounds().expect("bounds of the window");
    let size = [img.width, img.height];
    let areas = places
        .iter()
        .map(|place| frame_rect(client, *place, size).0);
    areas.map(|area| probes(&img, area, side)).collect()
}

fn probes(img: &RgbaImage, [x, y, width, height]: [i32; 4], side: usize) -> Vec<[u8; 3]> {
    let count = side as i32;
    let at = |start: i32, size: i32, index: i32| start + (2 * index + 1) * size / (2 * count);
    let places = (0..count).flat_map(|row| (0..count).map(move |column| (column, row)));
    let color = |(column, row)| rgb_at(img, at(x, width, column), at(y, height, row));
    places
        .map(|place| color(place).unwrap_or_default())
        .collect()
}

/// The different colors in a rectangle of the screen (left, top, width, height).
pub(crate) fn colors_at(world: &mut BddWorld, place: [i16; 4]) -> Vec<[u8; 3]> {
    let (img, [x, y, width, height]) = capture_place(world, place);
    let points = (y..=y + height).flat_map(|py| (x..=x + width).map(move |px| [px, py]));
    let colors = points.filter_map(|[px, py]| rgb_at(&img, px, py));
    let colors: std::collections::BTreeSet<_> = colors.collect();
    colors.into_iter().collect()
}

/// The green points in a rectangle of the screen (left, top, width, height), from its corner.
pub(crate) fn green_points(world: &mut BddWorld, place: [i16; 4]) -> Vec<[f64; 2]> {
    let (img, [x, y, width, height]) = capture_place(world, place);
    let points = (0..=height).flat_map(|down| (0..=width).map(move |right| [right, down]));
    let green =
        points.filter(|[right, down]| rgb_at(&img, x + right, y + down).is_some_and(is_green));
    // One picture pixel can be a part of a screen pixel.
    let scale = f64::from(place[2].max(1)) / f64::from(width.max(1));
    green
        .map(|at| at.map(|part| f64::from(part) * scale))
        .collect()
}

/// Capture the window, and find a rectangle of the screen (left, top, width, height) in the picture.
fn capture_place(world: &mut BddWorld, place: [i16; 4]) -> (RgbaImage, [i32; 4]) {
    let img = capture_framebuffer(world);
    let nodes = world.query_widgets().unwrap_or_default();
    let fallback = world.shell.os_window.as_ref().map(|w| w.bounds);
    let client = client_bounds_from_nodes(&nodes, fallback);
    let (rect, _) = frame_rect(client, place, [img.width, img.height]);
    (img, rect)
}

/// The part of a view that must have a colour other than the paper.
const FILLED_PART: f64 = 0.2;
const PROBES: i32 = 12;

/// Capture the live framebuffer and assert that surfaces, not only lines, fill a rectangle of the
/// screen (left, top, width, height).
pub(crate) fn assert_filled(world: &mut BddWorld, name: &str, place: [i16; 4]) {
    let (img, rect) = capture_place(world, place);
    let part = filled_part(&img, rect);
    assert!(
        part >= FILLED_PART,
        "view {name:?}: expected surfaces on more than {FILLED_PART} of {rect:?}, got {part:.3}"
    );
}

const LINE_PROBES: i32 = 60;
/// Half the width of the search across a line, and the distance to the paper beside it.
const LINE_REACH: i32 = 2;
const PAPER_BESIDE: i32 = 7;

/// The part of a level line (left, top, width, height) that is green.
pub(crate) fn green_part(world: &mut BddWorld, place: [i16; 4]) -> f64 {
    let (img, [x, y, width, _]) = capture_place(world, place);
    let hits = (0..LINE_PROBES).filter(|k| {
        let along = x + width * k / LINE_PROBES;
        let mut line = (-LINE_REACH..=LINE_REACH).filter_map(|off| rgb_at(&img, along, y + off));
        line.any(is_green)
    });
    hits.count() as f64 / f64::from(LINE_PROBES)
}

/// A place of the screen has the green ink of a selected item.
pub(crate) fn has_selected_ink(world: &mut BddWorld, place: [i16; 4]) -> bool {
    let (img, [x, y, width, height]) = capture_place(world, place);
    let mut points = (y..=y + height).flat_map(|py| (x..=x + width).map(move |px| [px, py]));
    points.any(|[px, py]| rgb_at(&img, px, py).is_some_and(is_green))
}

fn is_green([red, green, blue]: [u8; 3]) -> bool {
    green > red.saturating_add(40) && green > blue.saturating_add(40)
}

/// The part of an upright line between two points of the screen that has ink.
pub(crate) fn upright_line_part(world: &mut BddWorld, [x, top]: [i16; 2], bottom: i16) -> f64 {
    let (img, rect) = capture_place(world, [x, top, 0, bottom - top]);
    inked_part(&img, rect)
}

/// The part of a level line between two points of the screen that has ink.
pub(crate) fn level_line_part(world: &mut BddWorld, [left, y]: [i16; 2], right: i16) -> f64 {
    let (img, rect) = capture_place(world, [left, y, right - left, 0]);
    inked_level_part(&img, rect)
}

pub(crate) fn inked_part(img: &RgbaImage, [x, y, _, h]: [i32; 4]) -> f64 {
    inked(img, h, |along, across| [x + across, y + along])
}

pub(crate) fn inked_level_part(img: &RgbaImage, [x, y, w, _]: [i32; 4]) -> f64 {
    inked(img, w, |along, across| [x + along, y + across])
}

/// `place` gives the pixel at a distance along the line and across it.
fn inked(img: &RgbaImage, length: i32, place: impl Fn(i32, i32) -> [i32; 2]) -> f64 {
    let color = |along, across| {
        let [x, y] = place(along, across);
        rgb_at(img, x, y)
    };
    let hits = (0..LINE_PROBES).filter(|k| {
        let along = length * k / LINE_PROBES;
        let paper = color(along, PAPER_BESIDE);
        let mut line = (-LINE_REACH..=LINE_REACH).filter_map(|across| color(along, across));
        paper.is_some_and(|paper| line.any(|ink| contrasts(ink, paper)))
    });
    hits.count() as f64 / f64::from(LINE_PROBES)
}

/// A line covers few points of a grid, thus the part of a view that has only lines is small.
pub(crate) fn filled_part(img: &RgbaImage, [x, y, w, h]: [i32; 4]) -> f64 {
    let paper = local_background(img, [x, y, w, h], 1.0);
    let at = |start: i32, size: i32, k: i32| start + size * (2 * k + 1) / (2 * PROBES);
    let grid = (0..PROBES).flat_map(|i| (0..PROBES).map(move |j| [i, j]));
    let hits = grid.filter(|[i, j]| {
        let colour = rgb_at(img, at(x, w, *i), at(y, h, *j));
        colour.is_some_and(|colour| contrasts(colour, paper))
    });
    hits.count() as f64 / f64::from(PROBES * PROBES)
}
