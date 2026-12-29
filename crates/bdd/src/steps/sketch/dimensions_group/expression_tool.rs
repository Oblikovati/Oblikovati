// SPDX-License-Identifier: GPL-2.0-only
//! The value editor of a dimension with a formula in the live window (#4430).

use super::super::{measure_tool, pick, shared_asserts::active_sketch_entities};
use super::{annotation, line_tool, ops::fetch_active_dimensions, round_tool};
use crate::{steps::expect, world::BddWorld};

/// Title of the window for a formula that the document refuses.
const REFUSAL: &str = "Edit Dimension Value";
/// Part of a dimension line from its start to a click beside its text.
const NEAR_END: f64 = 0.85;

/// Open the editor of the dimension with the text `text`. The text of the editor is selected.
///
/// # Example
/// `expression_tool::open(world, "fx:40")`
pub(super) fn open(world: &mut BddWorld, text: &str) {
    look(world);
    round_tool::reopen(world, text);
}

/// Leave the tool and show all of the sketch: a new size can move an end out of the view, or below
/// a panel.
///
/// # Example
/// `expression_tool::look(world)`
pub(super) fn look(world: &mut BddWorld) {
    round_tool::leave(world);
    pick::look_at_sketch(world);
}

/// Write `formula` in the editor of the dimension `text`, accept it, and leave the tool.
///
/// # Example
/// `expression_tool::set(world, "20", "30")`
pub(super) fn set(world: &mut BddWorld, text: &str, formula: &str) {
    open(world, text);
    annotation::note_shape(world);
    annotation::type_value(world, formula);
    round_tool::leave(world);
}

/// Try to accept `formula`, and see the window that refuses it.
///
/// # Example
/// `expression_tool::try_to_accept(world, "d50")`
pub(super) fn try_to_accept(world: &mut BddWorld, formula: &str) {
    round_tool::type_keys(world, formula);
    super::ops::tap_key(world, "Return");
    expect::text_shown(world, &[REFUSAL]);
}

/// The window says that the document did not take the formula.
///
/// # Example
/// `expression_tool::refused(world)`
pub(super) fn refused(world: &BddWorld) {
    expect::text_shown(world, &[REFUSAL, "Failed to edit dimension value"]);
}

/// Leave the refused formula and open the editor of the dimension `text` again.
///
/// # Example
/// `expression_tool::cancel_and_reopen(world, "12")`
pub(super) fn cancel_and_reopen(world: &mut BddWorld, text: &str) {
    super::ops::click_ui(world, "Cancel");
    expect::text_absent(world, &[REFUSAL]);
    open(world, text);
}

/// Open the vertical dimension `name` with a click on its line, away from its text.
///
/// # Example
/// `expression_tool::open_by_line(world, "d64")`
pub(super) fn open_by_line(world: &mut BddWorld, name: &str) {
    round_tool::leave(world);
    round_tool::press_d(world);
    let sizes = fetch_active_dimensions(world);
    let size = sizes.iter().find(|size| size.name == name);
    let size = size.unwrap_or_else(|| panic!("dimension {name}: expected it, got {sizes:?}"));
    let text = size.text_point.as_deref().and_then(|at| at.first());
    let beside = *text.expect("a dimension with a place of its text");
    let [from, _] = line_tool::ends(world, 0);
    let on_line = [beside, from[1] + size.value * NEAR_END];
    pick::click(world, pick::Target::At(on_line));
    expect::text_shown(world, &["Edit Dimension"]);
}

/// Measure tells the distance between the ends of the first line, along Y, along Z, and straight.
///
/// # Example
/// `expression_tool::ends_measured(world, ["20.000", "40.000", "44.721"])`
pub(super) fn ends_measured(world: &BddWorld, [along_y, along_z, straight]: [&str; 3]) {
    line_tool::deltas(world, &[("Y", along_y), ("Z", along_z)]);
    measure_tool::reports(world, &[&format!("Minimum Distance {straight} mm")]);
}

/// Select both ends of the first line with Measure.
///
/// # Example
/// `expression_tool::measure_ends(world)`
pub(super) fn measure_ends(world: &mut BddWorld) {
    look(world);
    let ends = line_tool::both_ends(world, 0);
    measure_tool::select(world, &ends);
}

/// The view shows the height `text` of the rectangle, and its sides have this length.
///
/// # Example
/// `expression_tool::rectangle_is_high(world, "12")`
pub(super) fn rectangle_is_high(world: &BddWorld, text: &str) {
    annotation::shown(world, &[text]);
    assert_eq!(count(world, "line"), 4, "sides of the rectangle");
    line_tool::is_long(world, 1, text.parse().expect("a height in millimeters"));
}

fn count(world: &BddWorld, kind: &str) -> usize {
    let rows = active_sketch_entities(world);
    rows.iter().filter(|row| row.kind == kind).count()
}
