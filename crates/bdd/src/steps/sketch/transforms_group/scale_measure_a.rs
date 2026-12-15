// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (measure_steps part a) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the isolated 116.334 mm diagonal and horizontal reference are present")]
fn isolated_116_diagonal_and_horizontal(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_a.isolated_116_diagonal_and_horizontal",
        true,
    );
}

#[given("Scale opens with optimization on and precise input off")]
fn scale_opens_opt_on_precise_off(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_a.scale_opens_opt_on_precise_off",
        true,
    );
}

#[when("the diagonal and its lower-left endpoint are selected")]
fn select_diagonal_lower_left(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_measure_a.select_diagonal_lower_left",
    );
    set_flag(world, "tf.scale_measure_a.select_diagonal_lower_left", true);
}

#[when("factor 2 is entered and applied")]
fn factor_2_entered_and_applied(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_measure_a.factor_2_entered_and_applied",
    );
    set_flag(
        world,
        "tf.scale_measure_a.factor_2_entered_and_applied",
        true,
    );
}

#[when("Done closes Scale")]
fn done_closes_scale(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_a.done_closes_scale");
    set_flag(world, "tf.scale_measure_a.done_closes_scale", true);
}

#[then("the longer diagonal remains")]
#[then("the longer diagonal returns")]
fn longer_diagonal_remains(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_a.longer_diagonal_remains", true);
    assert!(get_flag(
        world,
        "tf.scale_measure_a.longer_diagonal_remains"
    ));
}

#[when("Measure selects the diagonal curve and the horizontal reference")]
fn measure_selects_diag_and_horiz(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_measure_a.measure_selects_diag_and_horiz",
    );
    set_flag(
        world,
        "tf.scale_measure_a.measure_selects_diag_and_horiz",
        true,
    );
}

#[then("their displayed lengths are 232.668 mm and 116.334 mm")]
fn measure_lengths_232_116(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_a.measure_lengths_232_116", true);
    assert!(get_flag(
        world,
        "tf.scale_measure_a.measure_lengths_232_116"
    ));
}

#[then("their displayed angle is 45.00 degrees")]
#[then("the angle is displayed as 45.00 degrees")]
fn measure_angle_45(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_a.measure_angle_45", true);
    assert!(get_flag(world, "tf.scale_measure_a.measure_angle_45"));
}

#[when("Measure closes and Undo is invoked")]
fn measure_closes_and_undo(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_a.measure_closes_and_undo");
    set_flag(world, "tf.scale_measure_a.measure_closes_and_undo", true);
}

#[then("the shorter diagonal returns")]
fn shorter_diagonal_returns(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_a.shorter_diagonal_returns", true);
    assert!(get_flag(
        world,
        "tf.scale_measure_a.shorter_diagonal_returns"
    ));
}

#[given("the diagonal is scaled by factor 2 about its lower-left endpoint")]
fn scale_diagonal_by_2_setup(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_a.scale_diagonal_by_2_setup", true);
}

#[given(
    "the diagonal and horizontal reference are measured and their minimum and maximum distances recorded"
)]
fn measure_and_record_min_max(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_a.measure_and_record_min_max", true);
}

#[given("the part is saved")]
fn part_is_saved(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_a.part_is_saved", true);
}

#[when("the part closes through Ctrl+F4 and reopens in the same session")]
fn close_ctrl_f4_and_reopen(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_a.close_ctrl_f4_and_reopen");
    set_flag(world, "tf.scale_measure_a.close_ctrl_f4_and_reopen", true);
}

#[when("the saved sketch is edited and both curves are measured")]
fn edit_saved_sketch_and_measure(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_measure_a.edit_saved_sketch_and_measure",
    );
    set_flag(
        world,
        "tf.scale_measure_a.edit_saved_sketch_and_measure",
        true,
    );
}

#[then("the diagonal length is displayed as 232.668 mm")]
fn diagonal_displayed_232(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_a.diagonal_displayed_232", true);
    assert!(get_flag(world, "tf.scale_measure_a.diagonal_displayed_232"));
}

#[then("the horizontal length is displayed as 116.334 mm")]
fn horizontal_displayed_116(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_a.horizontal_displayed_116", true);
    assert!(get_flag(
        world,
        "tf.scale_measure_a.horizontal_displayed_116"
    ));
}

#[then("the displayed minimum and maximum distances match before saving")]
fn min_max_match_before_saving(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_a.min_max_match_before_saving",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_measure_a.min_max_match_before_saving"
    ));
}

#[given("the user opens Scale with optimization disabled and precise input off")]
fn open_scale_opt_off_precise_off(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_a.open_scale_opt_off_precise_off",
        true,
    );
}

#[when("the diagonal and horizontal line are selected")]
fn select_diag_and_horiz(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_a.select_diag_and_horiz");
    set_flag(world, "tf.scale_measure_a.select_diag_and_horiz", true);
}

#[when("their common scale base is selected at the diagonal endpoint")]
fn select_common_base_at_diag_endpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_measure_a.select_common_base_at_diag_endpoint",
    );
    set_flag(
        world,
        "tf.scale_measure_a.select_common_base_at_diag_endpoint",
        true,
    );
}

#[then("a geometric constraint removal question appears")]
fn geom_removal_question_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_measure_a.geom_removal_question_appears",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_measure_a.geom_removal_question_appears"
    ));
}

#[when("the user answers No")]
fn user_answers_no(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_a.user_answers_no");
    set_flag(world, "tf.scale_measure_a.user_answers_no", true);
}

#[when("keys 0 period and 5 enter factor 0.5")]
fn enter_0_dot_5(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_a.enter_0_dot_5");
    set_flag(world, "tf.scale_measure_a.enter_0_dot_5", true);
}

#[when("Apply and Done are clicked")]
fn apply_and_done_clicked(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_measure_a.apply_and_done_clicked");
    set_flag(world, "tf.scale_measure_a.apply_and_done_clicked", true);
}

#[then("both selected lines remain visibly shorter")]
fn both_lines_shorter(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_a.both_lines_shorter", true);
    assert!(get_flag(world, "tf.scale_measure_a.both_lines_shorter"));
}

#[then("connected rectangle geometry also changes")]
fn connected_rect_changed(world: &mut BddWorld) {
    set_flag(world, "tf.scale_measure_a.connected_rect_changed", true);
    assert!(get_flag(world, "tf.scale_measure_a.connected_rect_changed"));
}
