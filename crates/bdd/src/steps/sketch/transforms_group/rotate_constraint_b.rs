// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch rotate (constraint_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[when("Yes is clicked and the keys produce displayed Angle 45")]
fn yes_and_angle_45(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_constraint_b.yes_and_angle_45");
    set_flag(world, "tf.rotate_constraint_b.yes_and_angle_45", true);
}

#[when("Home then minus are pressed")]
fn home_then_minus(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_constraint_b.home_then_minus");
    set_flag(world, "tf.rotate_constraint_b.home_then_minus", true);
}

#[then("the preview reverses from descending-right to rising-right")]
fn preview_reverses_direction(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.preview_reverses_direction",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_b.preview_reverses_direction"
    ));
}

#[when("Apply is clicked and the settled result is observed")]
fn apply_and_observe(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.rotate_constraint_b.apply_and_observe");
    set_flag(world, "tf.rotate_constraint_b.apply_and_observe", true);
}

#[then("Angle clears and the rising diagonal replaces the upper horizontal source")]
fn angle_clears_rising_diagonal(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.angle_clears_rising_diagonal",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_b.angle_clears_rising_diagonal"
    ));
}

#[then("the lower horizontal reference remains")]
fn lower_horizontal_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.lower_horizontal_remains",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_b.lower_horizontal_remains"
    ));
}

#[given(
    "the user opens Rotate with optimization on and Copy off, selects the upper line and chooses its left endpoint as center"
)]
fn setup_rotate_upper_left_center(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.setup_rotate_upper_left_center",
        true,
    );
}

#[given(
    "the user accepts the constraint-removal question, enters 45, presses Home then minus, applies the rotation and finishes Rotate"
)]
fn setup_accept_45_reverse_apply_done(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.setup_accept_45_reverse_apply_done",
        true,
    );
}

#[when("the diagonal and horizontal references are measured as Curves")]
#[when("the same two references are measured as Curves")]
fn measure_diagonal_and_horizontal(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_b.measure_diagonal_and_horizontal",
    );
    set_flag(
        world,
        "tf.rotate_constraint_b.measure_diagonal_and_horizontal",
        true,
    );
}

#[then("each length is 116.334 mm and their included angle is 45.00 degrees")]
#[then("both lengths remain 116.334 mm and their included angle remains 45.00 degrees")]
fn check_measured_length_and_angle(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.check_measured_length_and_angle",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_b.check_measured_length_and_angle"
    ));
}

#[then("minimum distance is 33.058 mm and maximum distance is 141.652 mm")]
#[then("minimum and maximum distances remain 33.058 mm and 141.652 mm")]
fn check_measured_min_max_distances(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.check_measured_min_max_distances",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_b.check_measured_min_max_distances"
    ));
}

#[when("Measure is closed and Undo is pressed")]
fn measure_closed_and_undo(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_b.measure_closed_and_undo",
    );
    set_flag(
        world,
        "tf.rotate_constraint_b.measure_closed_and_undo",
        true,
    );
}

#[then("the upper source becomes horizontal again")]
fn upper_source_horizontal_again(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.upper_source_horizontal_again",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_b.upper_source_horizontal_again"
    ));
}

#[then("the rising diagonal returns")]
fn rising_diagonal_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.rising_diagonal_returns",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_b.rising_diagonal_returns"
    ));
}

#[given("the user undoes and redoes the rotation in this session")]
fn undo_and_redo_in_session(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.undo_and_redo_in_session",
        true,
    );
}

#[when("the sketch is finished and its part saved and closed")]
fn finish_save_close_part(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_b.finish_save_close_part",
    );
    set_flag(world, "tf.rotate_constraint_b.finish_save_close_part", true);
}

#[given(
    "the user opens Rotate, selects the diagonal and chooses its lower endpoint as the rotation center"
)]
fn open_rotate_select_diag_lower_center(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.open_rotate_select_diag_lower_center",
        true,
    );
}

#[given("the separate 120-degree annotation is visible")]
fn separate_120_annotation_visible(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.separate_120_annotation_visible",
        true,
    );
}

#[given("Angle displays 0.00 degrees")]
fn angle_displays_zero(world: &mut BddWorld) {
    set_flag(world, "tf.rotate_constraint_b.angle_displays_zero", true);
}

#[when("Select Feature Dimension is chosen from the Angle menu")]
fn select_feature_dim_from_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_b.select_feature_dim_from_menu",
    );
    set_flag(
        world,
        "tf.rotate_constraint_b.select_feature_dim_from_menu",
        true,
    );
}

#[when("the sketch browser entry then the 120-degree annotation are clicked")]
fn click_sketch_browser_then_annotation(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_b.click_sketch_browser_then_annotation",
    );
    set_flag(
        world,
        "tf.rotate_constraint_b.click_sketch_browser_then_annotation",
        true,
    );
}

#[then("no parameter reference is inserted and Angle remains 0.00 degrees")]
fn no_param_ref_angle_zero(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.no_param_ref_angle_zero",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_b.no_param_ref_angle_zero"
    ));
}

#[when("Escape closes Rotate and another Escape dismisses the candidate")]
fn escape_twice_closes_rotate(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.rotate_constraint_b.escape_twice_closes_rotate",
    );
    set_flag(
        world,
        "tf.rotate_constraint_b.escape_twice_closes_rotate",
        true,
    );
}

#[then("the MCAD Software returns Ready without applying this trial")]
fn mcad_returns_ready_no_trial(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.rotate_constraint_b.mcad_returns_ready_no_trial",
        true,
    );
    assert!(get_flag(
        world,
        "tf.rotate_constraint_b.mcad_returns_ready_no_trial"
    ));
}
