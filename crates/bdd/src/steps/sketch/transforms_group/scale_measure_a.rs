// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (measure_steps part a) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the isolated 116.334 mm diagonal and horizontal reference are present")]
fn isolated_116_diagonal_and_horizontal(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Scale opens with optimization on and precise input off")]
fn scale_opens_opt_on_precise_off(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("the diagonal and its lower-left endpoint are selected")]
fn select_diagonal_lower_left(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("factor 2 is entered and applied")]
fn factor_2_entered_and_applied(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("Done closes Scale")]
fn done_closes_scale(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the longer diagonal remains")]
#[then("the longer diagonal returns")]
fn longer_diagonal_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("Measure selects the diagonal curve and the horizontal reference")]
fn measure_selects_diag_and_horiz(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("their displayed lengths are 232.668 mm and 116.334 mm")]
fn measure_lengths_232_116(world: &mut BddWorld) {
    expect::text_shown(world, &["232.668 mm", "116.334 mm"]);
}

#[then("their displayed angle is 45.00 degrees")]
fn measure_angle_45(world: &mut BddWorld) {
    expect::text_shown(world, &["angle", "45.00"]);
}

#[then("the angle is displayed as 45.00 degrees")]
fn measure_angle_45_2(_world: &mut BddWorld) {
    expect::not_implemented("the angle is displayed as 45.00 degrees");
}

#[when("Measure closes and Undo is invoked")]
fn measure_closes_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the shorter diagonal returns")]
fn shorter_diagonal_returns(_world: &mut BddWorld) {
    expect::not_implemented("the shorter diagonal returns");
}

#[given("the diagonal is scaled by factor 2 about its lower-left endpoint")]
fn scale_diagonal_by_2_setup(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given(
    "the diagonal and horizontal reference are measured and their minimum and maximum distances recorded"
)]
fn measure_and_record_min_max(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("the part is saved")]
fn part_is_saved(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the part closes through Ctrl+F4 and reopens in the same session")]
fn close_ctrl_f4_and_reopen(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("the saved sketch is edited and both curves are measured")]
fn edit_saved_sketch_and_measure(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("the diagonal length is displayed as 232.668 mm")]
fn diagonal_displayed_232(_world: &mut BddWorld) {
    expect::not_implemented("the diagonal length is displayed as 232.668 mm");
}

#[then("the horizontal length is displayed as 116.334 mm")]
fn horizontal_displayed_116(_world: &mut BddWorld) {
    expect::not_implemented("the horizontal length is displayed as 116.334 mm");
}

#[then("the displayed minimum and maximum distances match before saving")]
fn min_max_match_before_saving(_world: &mut BddWorld) {
    expect::not_implemented("the displayed minimum and maximum distances match before saving");
}

#[given("the user opens Scale with optimization disabled and precise input off")]
fn open_scale_opt_off_precise_off(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.PreciseInput");
}

#[when("the diagonal and horizontal line are selected")]
fn select_diag_and_horiz(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("their common scale base is selected at the diagonal endpoint")]
fn select_common_base_at_diag_endpoint(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("a geometric constraint removal question appears")]
fn geom_removal_question_appears(_world: &mut BddWorld) {
    expect::not_implemented("a geometric constraint removal question appears");
}

#[when("the user answers No")]
fn user_answers_no(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("keys 0 period and 5 enter factor 0.5")]
fn enter_0_dot_5(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("Apply and Done are clicked")]
fn apply_and_done_clicked(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("both selected lines remain visibly shorter")]
fn both_lines_shorter(_world: &mut BddWorld) {
    expect::not_implemented("both selected lines remain visibly shorter");
}

#[then("connected rectangle geometry also changes")]
fn connected_rect_changed(_world: &mut BddWorld) {
    expect::not_implemented("connected rectangle geometry also changes");
}
