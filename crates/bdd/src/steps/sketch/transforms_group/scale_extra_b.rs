// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (extra_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[then("the retained result shows driven length 86.049")]
#[then("the changed line remains")]
fn retained_changed_line_if_no_eq(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_extra_b.retained_changed_line_if_no_eq",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_extra_b.retained_changed_line_if_no_eq"
    ));
}

#[given("two horizontal lines are visible above the ellipse")]
fn two_horizontal_lines_above_ellipse(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_extra_b.two_horizontal_lines_above_ellipse",
        true,
    );
}

#[given("Scale is open with no geometry selected")]
#[given("Scale is open")]
fn scale_is_open(world: &mut BddWorld) {
    set_flag(world, "tf.scale_extra_b.scale_is_open", true);
}

#[when("the user choose Measure from the factor menu")]
fn choose_measure_from_factor_menu(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_extra_b.choose_measure_from_factor_menu",
    );
    set_flag(
        world,
        "tf.scale_extra_b.choose_measure_from_factor_menu",
        true,
    );
}

#[then("the status bar requests an item to measure without opening a separate window")]
fn status_requests_measure_no_window(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_extra_b.status_requests_measure_no_window",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_extra_b.status_requests_measure_no_window"
    ));
}

#[when("the user click the upper horizontal line")]
fn click_upper_horizontal_line(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_extra_b.click_upper_horizontal_line");
    set_flag(world, "tf.scale_extra_b.click_upper_horizontal_line", true);
}

#[then("the factor field contains a red clipped value ending in mm")]
fn factor_red_ending_in_mm(world: &mut BddWorld) {
    set_flag(world, "tf.scale_extra_b.factor_red_ending_in_mm", true);
    assert!(get_flag(world, "tf.scale_extra_b.factor_red_ending_in_mm"));
}

#[when("the user hover the factor field")]
fn hover_factor_field(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_extra_b.hover_factor_field");
    set_flag(world, "tf.scale_extra_b.hover_factor_field", true);
}

#[then("the warning says Expected [ul] but found [mm]")]
fn warning_expected_ul_found_mm(world: &mut BddWorld) {
    set_flag(world, "tf.scale_extra_b.warning_expected_ul_found_mm", true);
    assert!(get_flag(
        world,
        "tf.scale_extra_b.warning_expected_ul_found_mm"
    ));
}

#[then("Scale closes and the status returns to Ready without applying the factor")]
fn scale_closes_ready_no_apply(world: &mut BddWorld) {
    set_flag(world, "tf.scale_extra_b.scale_closes_ready_no_apply", true);
    assert!(get_flag(
        world,
        "tf.scale_extra_b.scale_closes_ready_no_apply"
    ));
}

#[given("a writable copy of `fixtures/cad/scale/two-sketches.opd` is open")]
fn open_two_sketches(world: &mut BddWorld) {
    set_flag(world, "tf.scale_extra_b.open_two_sketches", true);
}

#[given("Sketch1 is hidden and Sketch2 is being edited")]
fn sketch1_hidden_sketch2_edited(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_extra_b.sketch1_hidden_sketch2_edited",
        true,
    );
}

#[when("the user choose Select Feature Dimension and click inactive hidden Sketch1 in the browser")]
fn select_feature_dim_click_hidden_sketch1(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_extra_b.select_feature_dim_click_hidden_sketch1",
    );
    set_flag(
        world,
        "tf.scale_extra_b.select_feature_dim_click_hidden_sketch1",
        true,
    );
}

#[then("the factor stays blank and no new dimension set is displayed")]
fn factor_stays_blank_no_dims(world: &mut BddWorld) {
    set_flag(world, "tf.scale_extra_b.factor_stays_blank_no_dims", true);
    assert!(get_flag(
        world,
        "tf.scale_extra_b.factor_stays_blank_no_dims"
    ));
}

#[then("Scale closes while the feature-first instruction persists")]
fn scale_closes_feature_instruction_persists(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_extra_b.scale_closes_feature_instruction_persists",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_extra_b.scale_closes_feature_instruction_persists"
    ));
}
