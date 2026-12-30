// SPDX-License-Identifier: GPL-2.0-only
//! The tint that a line gives to a place of the sketch, also below the shade of a dialog (#4430).

use super::{ink::selection_color, pixel_at};
use crate::{steps::drawing::frame_probe::colors_at, world::BddWorld};

/// The difference between the color of a line and its background, for red, green and blue.
type Tint = [f64; 3];

/// The line can be this many screen pixels beside the calculated place.
const REACH: i16 = 2;
/// The place in the scenario state for the color of the background without a dialog.
const BACKGROUND: &str = "canvas_background";
/// The cosine of the largest angle between two tints that a person sees as one.
const SAME_TINT: f64 = 0.96; // tol:test

fn brightness(color: &[u8; 3]) -> u32 {
    color.iter().copied().map(u32::from).sum()
}

fn difference(line: [u8; 3], background: [u8; 3]) -> Tint {
    [0, 1, 2].map(|part| f64::from(line[part]) - f64::from(background[part]))
}

/// A shade makes all differences smaller by one factor, thus the direction of the tint stays.
fn is_same(first: Tint, second: Tint) -> bool {
    let product = |a: Tint, b: Tint| a.iter().zip(b).map(|(x, y)| x * y).sum::<f64>();
    let sizes = (product(first, first) * product(second, second)).sqrt();
    sizes > 0.0 && product(first, second) / sizes >= SAME_TINT
}

/// The darkest and the brightest color near the place `at`: the background and the line.
fn extremes(world: &mut BddWorld, at: [f64; 2]) -> [[u8; 3]; 2] {
    let [x, y] = pixel_at(world, at);
    let side = 2 * REACH + 1;
    let seen = colors_at(world, [x - REACH, y - REACH, side, side]);
    let darkest = seen.iter().copied().min_by_key(brightness);
    let brightest = seen.iter().copied().max_by_key(brightness);
    [darkest, brightest].map(|color| color.expect("a color in the picture"))
}

/// Remember the background near `at` while no dialog shades the view.
///
/// # Example
/// `pick::note_background(world, [1.0, 0.0])`
pub(in crate::steps::sketch) fn note_background(world: &mut BddWorld, at: [f64; 2]) {
    let [background, _] = extremes(world, at);
    let text = serde_json::to_string(&background).expect("color as JSON");
    world.sketch.kv.insert(BACKGROUND.into(), text);
}

/// The line at `at` has the tint of the selection. A dialog can shade the view.
///
/// # Example
/// `pick::has_selection_tint(world, [1.0, 0.0])`
pub(in crate::steps::sketch) fn has_selection_tint(world: &mut BddWorld, at: [f64; 2]) {
    let noted = world.sketch.kv.get(BACKGROUND);
    let noted = noted.expect("the background: expected an earlier step that notes it");
    let clear: [u8; 3] = serde_json::from_str(noted).expect("color as JSON");
    let wanted = difference(selection_color(world), clear);
    let [background, line] = extremes(world, at);
    let found = difference(line, background);
    assert!(
        is_same(found, wanted),
        "place {at:?}: expected the tint {wanted:?} of the selection, got {found:?}"
    );
}

#[cfg(test)]
mod tests {
    use super::{difference, is_same};

    #[test]
    fn a_shade_keeps_the_tint_and_a_different_color_does_not_have_it() {
        let teal = difference([45, 212, 191], [26, 30, 36]);
        assert!(is_same([7.0, 64.0, 54.0], teal));
        let green = difference([142, 206, 157], [137, 139, 143]);
        assert!(!is_same(green, teal));
        assert!(!is_same([0.0; 3], teal));
    }
}
