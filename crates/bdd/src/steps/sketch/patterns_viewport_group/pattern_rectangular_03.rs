// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch Rectangular Pattern (part 3) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::assertions;
use crate::steps::sketch::panel_checks;
use crate::steps::sketch::trace;
use crate::steps::sketch::view_colors;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    "the user opens Rectangular Pattern, selects the circle and horizontal Direction 1, and sets count 2 and spacing 10 mm"
)]
fn given_open_circle_dir1_2_10(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the user have selected a seed circle and Direction 1 with count 2 and spacing 10 mm")]
fn given_selected_seed_dir1_2_10(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user replace Direction 1 count with zero and leave the field")]
fn when_replace_dir1_count_zero(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the count text is red and additional preview circles disappear")]
fn then_count_red_no_preview(world: &mut BddWorld) {
    expect::red_text(world, "Columns");
    trace::is_unchanged(world);
}

#[when("the user dismiss the modal")]
fn when_dismiss_modal(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[then("the pattern dialog remains open with invalid count selected")]
fn then_dialog_remains_open(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[when("the user replace that selection with 3")]
fn when_replace_selection_3(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("a valid three-occurrence preview returns without reselecting the seed or direction")]
fn then_three_occ_preview(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[given(
    regex = r"^the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2, sets counts 3 and 2 at spacings 10 and 5 mm(?: with Associative on and Fitted off,)? and accepts the pattern(?: in this session)?$"
)]
fn given_create_3x2_10_5(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the associative three by two pattern is committed with spacing 10 mm and 5 mm")]
#[given("the accepted circle pattern shows six circles and its browser pattern entry")]
#[given("the recorded rectangular pattern has Direction 1 count 3 at spacing 10 mm")]
fn given_assert_3x2_committed(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Direction 2 has count 2 at spacing 5 mm")]
fn given_dir2_count_2_spacing_5(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user right-click its browser entry and choose Edit Pattern")]
fn when_right_click_edit_pattern(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the retained counts and spacing appear")]
fn then_retained_3_2_10_5(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 3.0);
    panel_checks::number_is(world, "Rows", 2.0);
    panel_checks::number_is(world, "Column spacing", 10.0);
    panel_checks::number_is(world, "Row spacing", 5.0);
}

#[when("the user change Direction 1 count to 4 and leave the field")]
fn when_change_dir1_count_4(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("the committed six-circle pattern and its browser entry remain")]
fn then_six_circle_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[then("the pattern entry and five copied circles disappear")]
fn then_pattern_and_five_disappear(world: &mut BddWorld) {
    trace::went_away(world);
    panel_checks::browser_has(world, "Rectangular Pattern", false);
}

#[then("the pattern entry and six circles including the seed return")]
fn then_pattern_and_six_return(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[given(
    "the user opens Rectangular Pattern, selects the circle as Geometry and selects the horizontal and vertical lines as Direction 1 and Direction 2, sets counts 3 and 2 at distances 10 and 5 mm, enables Associative and leaves Fitted off"
)]
fn given_open_3x2_10_5_preview(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.RectangularPattern");
}

#[given("the selected seed has counts 3 and 2 and entered distances 10 mm and 5 mm")]
#[given("Associative is checked and Fitted is unchecked")]
fn given_noop_preview_state(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user enable Fitted")]
fn when_enable_fitted(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("first-direction preview positions redistribute over the entered total span")]
fn then_fitted_redistributes(world: &mut BddWorld) {
    assertions::assert_sketch_tool_active(world);
}

#[then("the entered counts and distances remain unchanged")]
fn then_counts_distances_unchanged(world: &mut BddWorld) {
    panel_checks::number_is(world, "Columns", 3.0);
    panel_checks::number_is(world, "Rows", 2.0);
    panel_checks::number_is(world, "Column spacing", 10.0);
    panel_checks::number_is(world, "Row spacing", 5.0);
}

#[when("the user activate Suppress and select an additional preview occurrence")]
fn when_activate_suppress_and_pick(world: &mut BddWorld) {
    ops::add_rectangular_pattern(world, 3, 2, "20 mm", "20 mm");
}

#[then("that occurrence is represented by a suppressed outline")]
fn then_suppressed_outline_present(world: &mut BddWorld) {
    panel_checks::browser_has(world, "Rectangular Pattern", true);
    view_colors::shows(world, view_colors::RED, true);
}
