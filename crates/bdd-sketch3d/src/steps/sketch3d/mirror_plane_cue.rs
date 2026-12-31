// SPDX-License-Identifier: GPL-2.0-only
//! The fill of the mirror plane covers a large part of the view (#4430).

use crate::{
    steps::drawing::frame_probe::{RgbaImage, capture_framebuffer},
    world::BddWorld,
};

const KEY: &str = "view before the mirror plane";
/// The samples of one side of the grid in the middle half of the window.
const SIDE: usize = 40;
/// The fill lets the background through, thus the change of a channel is small.
const CHANGE: i32 = 8;
/// The plane covers more samples than the lines of the sketch and of their copies.
const COVERED: usize = SIDE * SIDE / 10;
/// Where the view is from. The three origin planes are not on edge there.
const EYE: [f64; 3] = [9.0, 7.0, 12.0];

/// Turn the view, make the click, and keep the places of the view that it changed.
pub(super) fn after(world: &mut BddWorld, choose_plane: impl FnOnce(&mut BddWorld)) {
    let [x, y, z] = view_target(world);
    let eye = [x + EYE[0], y + EYE[1], z + EYE[2]];
    super::super::constraint_ops::set_camera_view(world, eye, [x, y, z], "mirror-plane");
    let before = samples(&capture_framebuffer(world));
    choose_plane(world);
    let now = samples(&capture_framebuffer(world));
    let covered: Vec<String> = changed_samples(&before, &now)
        .into_iter()
        .map(|at| format!("{at}:{}", before[at]))
        .collect();
    world.sketch.kv.insert(KEY.into(), covered.join(" "));
}

/// The first line of the sketch. A sketch for an intersection curve has no line (#4405), and there
/// the solid at the origin is in the middle of the view.
fn view_target(world: &mut BddWorld) -> [f64; 3] {
    let sketch = super::super::constraint_ops::current_sketch3d(world);
    let entities = super::super::constraint_ops::entities3d(world, sketch);
    if entities.iter().any(|entity| entity.kind == "line") {
        return super::super::click_target::nth_entity_click_target(world, "line", 0);
    }
    [0.0; 3]
}

/// The plane covers a large part of the view.
pub(super) fn is_shown(world: &mut BddWorld) {
    let [covered, changed] = covered_and_changed(world);
    assert!(
        covered >= COVERED && changed * 10 >= covered * 9,
        "mirror plane: expected it at {COVERED} samples or more, got {covered} and {changed} now"
    );
}

/// The view is again as it was before the click at almost each place that the plane covered. The
/// palette can change also.
pub(super) fn is_gone(world: &mut BddWorld) {
    let [covered, changed] = covered_and_changed(world);
    assert!(
        covered >= COVERED && changed * 4 < covered,
        "mirror plane: expected no change at {covered} samples, got {changed}"
    );
}

/// How many samples the plane covered, and how many of them are not as before the click.
fn covered_and_changed(world: &mut BddWorld) -> [usize; 2] {
    let kept = world.sketch.kv.get(KEY);
    let kept = kept.expect("view before the plane: expected a click on a plane row");
    let read = |pair: &str| -> Option<(usize, i32)> {
        let (at, color) = pair.split_once(':')?;
        Some((at.parse().ok()?, color.parse().ok()?))
    };
    let kept: Vec<_> = kept.split(' ').filter_map(read).collect();
    let now = samples(&capture_framebuffer(world));
    let differs = |(at, color): &&(usize, i32)| (now[*at] - color).abs() > CHANGE;
    [kept.len(), kept.iter().filter(differs).count()]
}

/// The first channel with a change of each changed sample.
fn changed_samples(before: &[i32], now: &[i32]) -> Vec<usize> {
    let changed = (0..before.len() / 3).filter_map(|sample| {
        let mut channels = sample * 3..sample * 3 + 3;
        channels.find(|at| (before[*at] - now[*at]).abs() > CHANGE)
    });
    changed.collect()
}

/// The red, green, and blue channels of a grid in the middle half of the picture.
fn samples(image: &RgbaImage) -> Vec<i32> {
    let (width, height) = (image.width as usize, image.height as usize);
    let place = |step: usize, size: usize| size / 4 + step * size / (2 * SIDE);
    let grid = (0..SIDE).flat_map(|row| (0..SIDE).map(move |column| (row, column)));
    let offsets = grid.map(|(row, column)| (place(row, height) * width + place(column, width)) * 4);
    let pixels = offsets.flat_map(|at| image.pixels[at..at + 3].to_vec());
    pixels.map(i32::from).collect()
}

#[cfg(test)]
mod tests {
    use super::{COVERED, SIDE, changed_samples, samples};
    use crate::steps::drawing::frame_probe::RgbaImage;

    fn picture(filled_rows: usize) -> RgbaImage {
        let mut pixels = vec![20_u8; 160 * 160 * 4];
        pixels[..filled_rows * 160 * 4].fill(60);
        RgbaImage {
            width: 160,
            height: 160,
            pixels,
        }
    }

    #[test]
    fn a_fill_changes_many_samples_and_a_line_changes_few() {
        let before = samples(&picture(0));
        assert_eq!(before.len(), SIDE * SIDE * 3);
        assert!(changed_samples(&before, &samples(&picture(0))).is_empty());
        assert_eq!(changed_samples(&before, &samples(&picture(41))).len(), SIDE);
        assert!(changed_samples(&before, &samples(&picture(80))).len() >= COVERED);
    }
}
