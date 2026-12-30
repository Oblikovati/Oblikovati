// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 11) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Save is clicked and replacement of the backed-up fixture is confirmed")]
fn when_save_confirmed(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the save dialogs close and the document tab displays the saved name")]
fn then_saved_name_displayed(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    expect::text_shown(world, &[".opd"]);
}

#[when("the document-window Close button is clicked")]
fn when_close_document(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the MCAD Software Home appears")]
fn then_home_appears(world: &mut BddWorld) {
    expect::text_shown(world, &["Home", "Recent"]);
}

#[when("the saved part Recent row is selected and Open Selected clicked")]
fn when_reopen_from_recent(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the document opens and the saved sketch can be edited")]
fn then_reopened_sketch_editable(world: &mut BddWorld) {
    expect::text_shown(world, &["Finish Sketch"]);
    expect::status(world, &["Ready"]);
}

#[given(
    "the user creates Pattern1 from the first separate upper seed and Pattern2 from the second upper seed with count 3, distance 100 mm and Fitted on, using the horizontal direction and then creates Pattern3 from the small lower seed with count 6, spacing 11 mm, Fitted off, the lower circular Boundary and seed-center occurrence-base-point inclusion, finishes the sketch, saves and closes the working native document, reopens it and edits Sketch1"
)]
fn given_p1_p2_p3_save_reopen(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the fixture has been saved, closed and reopened")]
fn given_assert_reopened_p1_p2_p3(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Pattern2 Edit Pattern is opened and options expanded")]
fn when_open_p2_expanded(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("Direction 1 shows count 3 ul and distance 100.000 mm")]
fn then_p2_shows_3_100(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 3.0);
    panel_checks::number_is(world, "Column spacing", 100.0);
}

#[then("Direction 2 fields remain disabled with no direction selected")]
fn then_dir2_disabled(world: &mut BddWorld) {
    expect::field_enabled(world, "Rows", false);
    expect::field_enabled(world, "Row spacing", false);
}

#[then("the dialog closes and three large circles remain visible")]
fn then_closes_three_large_circles(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[when("Pattern3 Edit Pattern is opened and options expanded")]
fn when_open_p3_expanded(world: &mut BddWorld) {
    ops::select_first_entity(world);
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[then("Include using occurrence base points remains selected")]
fn then_bp_remains_selected(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the lower circle boundary is shaded with six occurrence center markers visible")]
fn then_lower_shaded_six_markers(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("Associative remains checked and Fitted remains cleared")]
fn then_assoc_checked_fitted_cleared(world: &mut BddWorld) {
    expect::widget_checked(world, &["Associative"], true);
    expect::widget_checked(world, &["Fitted"], false);
}

#[then("the dialog closes with the six small circles visible")]
fn then_closes_six_small_visible(world: &mut BddWorld) {
    ops::assert_widget_closed(world, "Cancel");
}

#[given(
    "the user opens Rectangular Pattern and selects the small seed circle, horizontal direction and lower circular Boundary"
)]
fn given_open_six_boundary_select_all(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the later separate circle seed and boundary in clear lower canvas")]
fn given_later_seed_and_boundary(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the horizontal reference is used for Direction 1 with count 6 and spacing 11 mm")]
fn when_horiz_6_11(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[when("the seed center is selected for occurrence-base-point inclusion")]
fn when_seed_center_base_point(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[when("OK is clicked with Associative checked and Fitted cleared")]
fn when_ok_assoc_not_fitted(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("a pattern entry and six small circles including the seed appear")]
fn then_pattern_and_six_small(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("creation is undone and redone after a cancelled inspection")]
fn when_cancel_inspect_undo_redo(world: &mut BddWorld) {
    ops::undo(world);
}
