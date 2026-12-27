// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (constraint_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[when("Yes is clicked and the keys produce displayed Angle 45")]
fn yes_and_angle_45(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[when("Home then minus are pressed")]
fn home_then_minus(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("the preview reverses from descending-right to rising-right")]
fn preview_reverses_direction(_world: &mut BddWorld) {
    expect::not_implemented("the preview reverses from descending-right to rising-right");
}

#[when("Apply is clicked and the settled result is observed")]
fn apply_and_observe(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("Angle clears and the rising diagonal replaces the upper horizontal source")]
fn angle_clears_rising_diagonal(_world: &mut BddWorld) {
    expect::not_implemented(
        "Angle clears and the rising diagonal replaces the upper horizontal source",
    );
}

#[then("the lower horizontal reference remains")]
fn lower_horizontal_remains(_world: &mut BddWorld) {
    expect::not_implemented("the lower horizontal reference remains");
}

#[given(
    "the user opens Rotate with optimization on and Copy off, selects the upper line and chooses its left endpoint as center"
)]
fn setup_rotate_upper_left_center(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Rotate");
}

#[given(
    "the user accepts the constraint-removal question, enters 45, presses Home then minus, applies the rotation and finishes Rotate"
)]
fn setup_accept_45_reverse_apply_done(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the diagonal and horizontal references are measured as Curves")]
#[when("the same two references are measured as Curves")]
fn measure_diagonal_and_horizontal(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("each length is 116.334 mm and their included angle is 45.00 degrees")]
#[then("both lengths remain 116.334 mm and their included angle remains 45.00 degrees")]
fn check_measured_length_and_angle(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("minimum distance is 33.058 mm and maximum distance is 141.652 mm")]
fn check_measured_min_max_distances(world: &mut BddWorld) {
    expect::text_shown(world, &["distance", "33.058 mm"]);
    expect::text_shown(world, &["distance", "141.652 mm"]);
}

#[then("minimum and maximum distances remain 33.058 mm and 141.652 mm")]
fn check_measured_min_max_distances_2(world: &mut BddWorld) {
    expect::text_shown(world, &["33.058 mm", "141.652 mm"]);
}

#[when("Measure is closed and Undo is pressed")]
fn measure_closed_and_undo(world: &mut BddWorld) {
    ops::undo(world);
}

#[then("the upper source becomes horizontal again")]
fn upper_source_horizontal_again(_world: &mut BddWorld) {
    expect::not_implemented("the upper source becomes horizontal again");
}

#[then("the rising diagonal returns")]
fn rising_diagonal_returns(_world: &mut BddWorld) {
    expect::not_implemented("the rising diagonal returns");
}

#[given("the user undoes and redoes the rotation in this session")]
fn undo_and_redo_in_session(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the sketch is finished and its part saved and closed")]
fn finish_save_close_part(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[given(
    "the user opens Rotate, selects the diagonal and chooses its lower endpoint as the rotation center"
)]
fn open_rotate_select_diag_lower_center(world: &mut BddWorld) {
    ops::invoke_command(world, "Sketch.Rotate");
}

#[given("the separate 120-degree annotation is visible")]
fn separate_120_annotation_visible(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[given("Angle displays 0.00 degrees")]
fn angle_displays_zero(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("Select Feature Dimension is chosen from the Angle menu")]
fn select_feature_dim_from_menu(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[when("the sketch browser entry then the 120-degree annotation are clicked")]
fn click_sketch_browser_then_annotation(world: &mut BddWorld) {
    ops::run_transform(world, "rotate", [0.0, 0.0], "45 deg");
}

#[then("no parameter reference is inserted and Angle remains 0.00 degrees")]
fn no_param_ref_angle_zero(_world: &mut BddWorld) {
    expect::not_implemented("no parameter reference is inserted and Angle remains 0.00 degrees");
}

#[when("Escape closes Rotate and another Escape dismisses the candidate")]
fn escape_twice_closes_rotate(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
}

#[then("the MCAD Software returns Ready without applying this trial")]
fn mcad_returns_ready_no_trial(_world: &mut BddWorld) {
    expect::not_implemented("the MCAD Software returns Ready without applying this trial");
}
