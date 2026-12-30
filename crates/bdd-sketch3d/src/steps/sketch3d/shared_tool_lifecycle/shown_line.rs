// SPDX-License-Identifier: GPL-2.0-only
//! The one line of a visible 3D sketch that a scenario points at (#4430).

use crate::steps::camera_view::Space;
use crate::steps::expect;
use crate::steps::sketch3d::equation_curve::body;
use crate::world::BddWorld;

/// The place in the scenario state for the ends of the line.
const SHOWN_LINE: &str = "shown_line";

/// Keep the ends of the line, in centimeters, for the later steps.
///
/// # Example
/// `shown_line::note(world, [[0.0; 3], [4.0, 0.0, 0.0]])`
pub(super) fn note(world: &mut BddWorld, ends: [Space; 2]) {
    let text = serde_json::to_string(&ends).expect("ends as JSON");
    world.sketch.kv.insert(SHOWN_LINE.into(), text);
}

fn ends(world: &BddWorld) -> [Space; 2] {
    let text = world.sketch.kv.get(SHOWN_LINE);
    let text = text.expect("the shown line: expected an earlier step that keeps it");
    serde_json::from_str(text).expect("ends as JSON")
}

/// Click the middle of the line.
///
/// # Example
/// `shown_line::click(world)`
pub(super) fn click(world: &mut BddWorld) {
    let [start, end] = ends(world);
    let middle = [0, 1, 2].map(|axis| (start[axis] + end[axis]) * 0.5);
    let at = body::pixel_of(world, middle);
    world.click_at(at).expect("click the shown line");
}

/// The line is the selected item, and the view shows it in green below the pointer.
///
/// # Example
/// `shown_line::is_green(world)`
pub(super) fn is_green(world: &mut BddWorld) {
    let line = ends(world);
    body::line_is_green(world, line);
    expect::selected(world, 1);
}

/// The line is the selected item, and the view shows it in blue.
///
/// # Example
/// `shown_line::is_blue(world)`
pub(super) fn is_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
    let line = ends(world);
    body::line_has_selection_color(world, line, true);
}

/// Nothing is selected, and the line has its usual color.
///
/// # Example
/// `shown_line::is_plain(world)`
pub(super) fn is_plain(world: &mut BddWorld) {
    expect::selected(world, 0);
    let line = ends(world);
    body::line_has_selection_color(world, line, false);
}
