// SPDX-License-Identifier: GPL-2.0-only
//! The preview of an open feature panel, as the pixels of the window show it (#4432).
//!
//! The view draws each face that a feature makes or changes in green, or in red for a cut.

use super::free_place;
use crate::{
    steps::shell::workspace_viewport_group::common::set_view_orientation, wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::{
    types::{
        BACK_VIEW_ORIENTATION, BOTTOM_VIEW_ORIENTATION, FRONT_VIEW_ORIENTATION,
        ISO_BOTTOM_LEFT_VIEW_ORIENTATION, ISO_TOP_RIGHT_VIEW_ORIENTATION, LEFT_VIEW_ORIENTATION,
        RIGHT_VIEW_ORIENTATION, TOP_VIEW_ORIENTATION, ViewOrientationTypeEnum,
    },
    wire::CaptureWindowArgs,
};
use std::{path::Path, time::Duration};

/// A preview can need a replay of the part.
const PREVIEW_TIME: Duration = Duration::from_secs(10);
/// The lines of the axis triad and the letters are thinner than this run of pixels.
const FACE_RUN: usize = 8;
/// An edge or an axis along a row is a long run, but it is not higher than this (#4405).
const LINE_HEIGHT: usize = 4;
/// A mark of the window can have a few pixels with the color of a preview, but no changed face.
pub(super) const FACE_PIXELS: usize = 300;
/// A smaller difference of a color channel is no change of the view.
const COLOR_STEP: u8 = 24;

/// The six sides from which a user can look at the model.
pub(super) const SIDES: [ViewOrientationTypeEnum; 6] = [
    FRONT_VIEW_ORIENTATION,
    BACK_VIEW_ORIENTATION,
    LEFT_VIEW_ORIENTATION,
    RIGHT_VIEW_ORIENTATION,
    TOP_VIEW_ORIENTATION,
    BOTTOM_VIEW_ORIENTATION,
];

/// The wall of a hole is not in view from a side; these views show each end of it.
const CORNERS: [ViewOrientationTypeEnum; 2] = [
    ISO_TOP_RIGHT_VIEW_ORIENTATION,
    ISO_BOTTOM_LEFT_VIEW_ORIENTATION,
];

/// The part of the window that the changed faces cover.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct PreviewArea {
    pub(super) pixels: usize,
    pub(super) left: usize,
    pub(super) top: usize,
    pub(super) right: usize,
    pub(super) bottom: usize,
}

impl PreviewArea {
    /// The numbers of the area, to compare it in a later step.
    pub(super) fn numbers(&self) -> [usize; 5] {
        [self.pixels, self.left, self.top, self.right, self.bottom]
    }

    fn add_run(&mut self, y: usize, [start, end]: [usize; 2]) {
        if self.pixels == 0 {
            (self.left, self.top) = (start, y);
        }
        self.pixels += end - start;
        self.left = self.left.min(start);
        self.right = self.right.max(end);
        self.bottom = self.bottom.max(y + 1);
    }
}

/// Wait until the view shows a preview, and give its area.
///
/// # Example
/// `let before = preview_view::shown(world);`
pub(super) fn shown(world: &BddWorld) -> PreviewArea {
    wait_until(world, "a preview", |area| area.pixels >= FACE_PIXELS)
}

/// The preview area at this moment; it has no pixels when the view shows no preview.
///
/// # Example
/// `let before = preview_view::now(world);`
pub(super) fn now(world: &BddWorld) -> PreviewArea {
    measure(world)
}

/// Turn the view to each side of the model until a side shows a preview. The changed faces can be
/// on the back of the model or behind the panel.
///
/// # Example
/// `preview_view::shown_on_a_side(world);`
pub(super) fn shown_on_a_side(world: &BddWorld) -> PreviewArea {
    let mut best = PreviewArea::default();
    let visible = |time, best: &mut PreviewArea| {
        wait_for(time, || {
            let area = measure(world);
            if area.pixels > best.pixels {
                *best = area;
            }
            (area.pixels >= FACE_PIXELS).then_some(area)
        })
    };
    if let Some(area) = visible(PREVIEW_TIME / 4, &mut best) {
        return area;
    }
    for side in SIDES.into_iter().chain(CORNERS) {
        set_view_orientation(world, side);
        if let Some(area) = visible(PREVIEW_TIME / 4, &mut best) {
            return area;
        }
    }
    let note = world
        .query_widgets()
        .ok()
        .and_then(|nodes| {
            nodes
                .into_iter()
                .find(|n| n.name.contains("No preview"))
                .map(|n| n.name)
        })
        .unwrap_or_default();
    panic!("view: expected a preview from a side or a corner (max {best:?}, note {note:?})")
}

/// Wait until the view shows no preview.
///
/// # Example
/// `preview_view::absent(world);`
pub(super) fn absent(world: &BddWorld) {
    wait_until(world, "no preview", |area| area.pixels < FACE_PIXELS);
}

/// Wait until the preview area has the property that `expected` names.
///
/// # Example
/// `preview_view::wait_until(world, "a smaller preview", |now| now.pixels < before.pixels);`
pub(super) fn wait_until(
    world: &BddWorld,
    expected: &str,
    accept: impl Fn(&PreviewArea) -> bool,
) -> PreviewArea {
    let mut last = PreviewArea::default();
    let found = wait_for(PREVIEW_TIME, || {
        last = measure(world);
        accept(&last).then_some(last)
    });
    found.unwrap_or_else(|| panic!("view: expected {expected}, got {last:?}"))
}

/// Keep the present picture of the view, for `picture_changes` in a later step.
///
/// # Example
/// `preview_view::keep_picture(world);`
pub(super) fn keep_picture(world: &mut BddWorld) {
    let (_, pixels) = view_pixels(world);
    let file = kept_picture(world);
    std::fs::write(file, pixels.concat()).expect("keep the picture");
}

/// Whether a step of this scenario kept a picture.
///
/// # Example
/// `if preview_view::has_picture(world) { preview_view::picture_changes(world, false); }`
pub(super) fn has_picture(world: &mut BddWorld) -> bool {
    kept_picture(world).exists()
}

fn kept_picture(world: &mut BddWorld) -> std::path::PathBuf {
    let scratch = world.ensure_scratch_dir().expect("scenario directory");
    scratch.join("kept-view.rgb")
}

/// Wait until the view differs from the kept picture, or until it is the same again.
///
/// # Example
/// `preview_view::picture_changes(world, true);`
pub(super) fn picture_changes(world: &mut BddWorld, changes: bool) {
    let file = kept_picture(world);
    let kept = std::fs::read(file).expect("a kept picture");
    let mut other = 0;
    let found = wait_for(PREVIEW_TIME, || {
        other = different_pixels(&kept, &view_pixels(world).1);
        ((other >= FACE_PIXELS) == changes).then_some(())
    });
    assert!(
        found.is_some(),
        "view: expected a change = {changes}, got {other} different pixels"
    );
}

/// The pixels whose color differs by more than the edge of a line can.
fn different_pixels(kept: &[u8], pixels: &[[u8; 3]]) -> usize {
    let (kept, _) = kept.as_chunks::<3>();
    let differs = |(old, new): &(&[u8; 3], &[u8; 3])| {
        let mut channels = old.iter().zip(*new);
        channels.any(|(old, new)| old.abs_diff(*new) > COLOR_STEP)
    };
    kept.iter().zip(pixels).filter(differs).count()
}

fn measure(world: &BddWorld) -> PreviewArea {
    let (width, pixels) = view_pixels(world);
    changed_area(width, &pixels)
}

/// The width of the window and its pixels, without the widgets.
fn view_pixels(world: &BddWorld) -> (usize, Vec<[u8; 3]>) {
    let folder = tempfile::tempdir().expect("folder for a picture");
    let path = folder.path().join("view.png");
    let args = CaptureWindowArgs {
        path: path.to_string_lossy().into_owned(),
    };
    let client = world.client().expect("wire client");
    // The places of the widgets are places of the window. A picture of only the view starts at
    // another corner, and the panel then hid a part of the model and not its own red text (#4432).
    let taken = client.view().capture_window(&args);
    taken.expect("viewport.captureWindow");
    let (width, mut pixels) = read_picture(&path);
    hide_widgets(world, width, &mut pixels);
    (width, pixels)
}

/// The icons of the window can have the colors of a preview, thus paint each widget black.
fn hide_widgets(world: &BddWorld, width: usize, pixels: &mut [[u8; 3]]) {
    let window = world.shell.os_window.as_ref().expect("a live window");
    let [left, top, ..] = window.bounds.map(f64::from);
    let covered = free_place::covered_areas(world);
    let column = |x: f64| (x - left).clamp(0.0, width as f64) as usize;
    for (y, row) in pixels.chunks_exact_mut(width).enumerate() {
        let y = y as f64 + top;
        let here = |area: &&[f64; 4]| area[1] <= y && y < area[1] + area[3];
        for [x, _, wide, _] in covered.iter().filter(here) {
            row[column(*x)..column(x + wide)].fill([0; 3]);
        }
    }
}

/// The width of a picture, and the red, green, and blue of each pixel.
fn read_picture(path: &Path) -> (usize, Vec<[u8; 3]>) {
    let file = std::fs::File::open(path).expect("open the picture");
    let mut reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .expect("PNG header");
    let mut bytes = vec![0; reader.output_buffer_size().expect("PNG size")];
    let info = reader.next_frame(&mut bytes).expect("PNG pixels");
    let samples = info.color_type.samples();
    let pixels = bytes[..info.buffer_size()].chunks_exact(samples);
    let color = |pixel: &[u8]| [pixel[0], pixel[1], pixel[2]];
    (info.width as usize, pixels.map(color).collect())
}

fn changed_area(width: usize, pixels: &[[u8; 3]]) -> PreviewArea {
    let mut area = PreviewArea::default();
    let faces = without_flat_lines(width, pixels);
    for (y, row) in faces.chunks_exact(width).enumerate() {
        let mut start = 0;
        for x in 0..=width {
            if row.get(x).is_some_and(|face| *face) {
                continue;
            }
            if x - start >= FACE_RUN {
                area.add_run(y, [start, x]);
            }
            start = x + 1;
        }
    }
    area
}

/// The pixels with the color of a changed face, without the lines along a row. The edge of a selected
/// sketch has the green of a preview, and it was a preview that did not go away (#4405).
fn without_flat_lines(width: usize, pixels: &[[u8; 3]]) -> Vec<bool> {
    let mut faces: Vec<bool> = pixels.iter().map(|pixel| is_changed_face(*pixel)).collect();
    let height = faces.len() / width;
    for x in 0..width {
        let mut start = 0;
        for y in 0..=height {
            if y < height && faces[y * width + x] {
                continue;
            }
            if y - start <= LINE_HEIGHT {
                (start..y).for_each(|row| faces[row * width + x] = false);
            }
            start = y + 1;
        }
    }
    faces
}

/// The light makes a face darker, but it does not change the relation of the colors. A cut has as
/// much green as blue; a selected sketch or work plane is orange and has less blue (#4432).
fn is_changed_face(pixel: [u8; 3]) -> bool {
    let [red, green, blue] = pixel.map(f64::from);
    let is_green = green > 50.0 && green > 1.25 * red && green > 1.12 * blue;
    let is_red = red > 50.0 && red > 1.35 * green && red > 1.35 * blue && green < 1.25 * blue;
    is_green || is_red
}

#[cfg(test)]
#[path = "preview_view_tests.rs"]
mod tests;
