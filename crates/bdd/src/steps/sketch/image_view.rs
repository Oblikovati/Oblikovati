// SPDX-License-Identifier: GPL-2.0-only
//! The bitmap of an inserted image in the picture of the window (#4430). The contract does not tell
//! the content of the bitmap.

use super::view_colors::{self, Color};
use crate::{steps::drawing::frame_probe::pictures_at, wait::wait_for, world::BddWorld};
use std::time::Duration;

const PICTURE_TIME: Duration = Duration::from_secs(3);
/// Color probes on each side of the area of the sketch.
const PROBES: usize = 80;
/// A channel of the bitmaps in the fixtures is brighter than this, and the background is darker.
const BRIGHT: u8 = 130;
/// Curves and grid lines cover a smaller part of the area than a bitmap.
const BITMAP_PART: f64 = 0.04;
/// Each channel of a shaded face is brighter than this, and the background is darker.
const SHADE: u8 = 60;
/// A body covers a larger part of the view than the lines of the sketch.
const BODY_PART: f64 = 0.1;
/// The probes of a corner are this part of the bitmap away from its border.
const INSET: f64 = 0.12;
/// The state of the scenario has the last seen bitmap under this name.
const SEEN: &str = "seen_bitmap";

/// The probes of the area of the sketch, one row after the other.
fn probes(world: &mut BddWorld) -> Vec<Color> {
    let area = view_colors::middle(world);
    pictures_at(world, &[area], PROBES).swap_remove(0)
}

fn is_bright(color: &Color) -> bool {
    color.iter().any(|part| *part > BRIGHT)
}

fn has_bitmap(colors: &[Color]) -> bool {
    let bright = colors.iter().filter(|color| is_bright(color)).count();
    bright as f64 >= BITMAP_PART * colors.len() as f64
}

/// The view shows a bitmap, or it shows none. A shown bitmap is noted for `is_changed`.
///
/// # Example
/// `image_view::is_shown(world, true)`
pub(super) fn is_shown(world: &mut BddWorld, shown: bool) {
    let mut colors = Vec::new();
    let settled = wait_for(PICTURE_TIME, || {
        colors = probes(world);
        (has_bitmap(&colors) == shown).then_some(())
    });
    assert!(settled.is_some(), "view: expected a bitmap = {shown}");
    if shown {
        let text = serde_json::to_string(&colors).expect("colors as JSON");
        world.sketch.kv.insert(SEEN.into(), text);
    }
}

/// The picture is different from the last noted bitmap, or it is the same.
///
/// # Example
/// `image_view::is_changed(world, true)`
pub(super) fn is_changed(world: &mut BddWorld, changed: bool) {
    let noted = world.sketch.kv.get(SEEN);
    let noted = noted.expect("image: expected an earlier step that sees the bitmap");
    let noted: Vec<Color> = serde_json::from_str(noted).expect("colors as JSON");
    let settled = wait_for(PICTURE_TIME, || {
        ((probes(world) != noted) == changed).then_some(())
    });
    assert!(
        settled.is_some(),
        "bitmap: expected a change of the picture = {changed}"
    );
}

/// The view shows the shading of a body behind the sketch, or it shows none.
///
/// # Example
/// `image_view::body_is_shaded(world, false)`
pub(super) fn body_is_shaded(world: &mut BddWorld, shaded: bool) {
    let is_shade = |color: &Color| color.iter().all(|part| *part > SHADE);
    let mut part = 0.0;
    let settled = wait_for(PICTURE_TIME, || {
        let colors = probes(world);
        part = colors.iter().filter(|color| is_shade(color)).count() as f64 / colors.len() as f64;
        ((part > BODY_PART) == shaded).then_some(())
    });
    assert!(
        settled.is_some(),
        "view: expected a shaded body = {shaded}, but {part:.2} of the view is bright"
    );
}

/// The first and the last index with a bright probe, along the rows and along the columns.
fn borders(colors: &[Color]) -> Option<[[usize; 2]; 2]> {
    let bright = (0..colors.len()).filter(|index| is_bright(&colors[*index]));
    bright.fold(None, |found: Option<[[usize; 2]; 2]>, index| {
        let at = [index / PROBES, index % PROBES];
        let old = found.unwrap_or([[at[0]; 2], [at[1]; 2]]);
        Some([0, 1].map(|axis| [old[axis][0].min(at[axis]), old[axis][1].max(at[axis])]))
    })
}

fn corners(colors: &[Color]) -> Option<[Color; 4]> {
    let [rows, columns] = borders(colors)?;
    let place = |[low, high]: [usize; 2], part: f64| low + ((high - low) as f64 * part) as usize;
    let at = |down: f64, right: f64| colors[place(rows, down) * PROBES + place(columns, right)];
    let far = 1.0 - INSET;
    Some([
        at(INSET, INSET),
        at(INSET, far),
        at(far, INSET),
        at(far, far),
    ])
}

/// The corners of the bitmap have these colors: the two upper ones, then the two lower ones.
///
/// # Example
/// `image_view::corners_are(world, [GREEN, WHITE, RED, BLUE])`
pub(super) fn corners_are(world: &mut BddWorld, wanted: [Color; 4]) {
    let mut found = None;
    let settled = wait_for(PICTURE_TIME, || {
        found = corners(&probes(world));
        let mut pairs = found?.into_iter().zip(wanted);
        pairs
            .all(|(found, wanted)| view_colors::is_near(found, wanted))
            .then_some(())
    });
    assert!(
        settled.is_some(),
        "corners of the bitmap: expected {wanted:?}, got {found:?}"
    );
}

#[cfg(test)]
mod tests {
    use super::{Color, PROBES, corners, has_bitmap};

    #[test]
    fn the_corners_of_a_bitmap_have_their_own_colors() {
        let dark: Color = [20, 20, 20];
        let mut colors = vec![dark; PROBES * PROBES];
        assert!(!has_bitmap(&colors));
        for row in 10..50 {
            for column in 20..60 {
                let red = if row < 30 { 255 } else { 0 };
                let blue = if column < 40 { 255 } else { 0 };
                colors[row * PROBES + column] = [red, 255 - red, blue];
            }
        }
        assert!(has_bitmap(&colors));
        let wanted = [[255, 0, 255], [255, 0, 0], [0, 255, 255], [0, 255, 0]];
        assert_eq!(corners(&colors), Some(wanted));
    }
}
