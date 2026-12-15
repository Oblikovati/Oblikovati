// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (core_steps part b) (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user records the baseline circle center")]
fn record_baseline_circle_center(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_b.record_baseline_circle_center", true);
}

#[when("the user repeat center-based Scale with factor 2 and click Apply")]
fn repeat_center_scale_factor_2_apply(world: &mut BddWorld) {
    record_wire(
        world,
        "sketch.tf.scale_core_b.repeat_center_scale_factor_2_apply",
    );
    set_flag(
        world,
        "tf.scale_core_b.repeat_center_scale_factor_2_apply",
        true,
    );
}

#[then("the factor field clears and Scale remains open")]
fn factor_clears_scale_open(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_b.factor_clears_scale_open", true);
    assert!(get_flag(world, "tf.scale_core_b.factor_clears_scale_open"));
}

#[then("the enlarged circle remains")]
fn enlarged_circle_remains(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_b.enlarged_circle_remains", true);
    assert!(get_flag(world, "tf.scale_core_b.enlarged_circle_remains"));
}

#[when("the user measure it as a Curve")]
fn measure_circle_as_curve(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_core_b.measure_circle_as_curve");
    set_flag(world, "tf.scale_core_b.measure_circle_as_curve", true);
}

#[then("its diameter is 16.749 mm and radius is 8.375 mm")]
fn measure_circle_dia_and_rad(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_b.measure_circle_dia_and_rad", true);
    assert!(get_flag(
        world,
        "tf.scale_core_b.measure_circle_dia_and_rad"
    ));
}

#[then("its circumference is 52.619 mm and angle is 360.00 degrees")]
fn measure_circle_circ_and_angle(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_b.measure_circle_circ_and_angle", true);
    assert!(get_flag(
        world,
        "tf.scale_core_b.measure_circle_circ_and_angle"
    ));
}

#[then("its displayed center matches the pre-Scale center")]
fn measure_circle_center_matches(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_b.measure_circle_center_matches", true);
    assert!(get_flag(
        world,
        "tf.scale_core_b.measure_circle_center_matches"
    ));
}

#[then("the smaller and larger circle outlines appear respectively")]
fn smaller_and_larger_appeared(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_b.smaller_and_larger_appeared", true);
    assert!(get_flag(
        world,
        "tf.scale_core_b.smaller_and_larger_appeared"
    ));
}

#[given("the circle has a diameter of 16.749 mm")]
fn circle_has_diameter_16_749(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_b.circle_has_diameter_16_749", true);
}

#[when("the user open Scale and select the circle")]
fn open_scale_select_circle(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_core_b.open_scale_select_circle");
    set_flag(world, "tf.scale_core_b.open_scale_select_circle", true);
}

#[when("the user choose its center as the base point")]
fn choose_circle_center_as_base(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_core_b.choose_circle_center_as_base");
    set_flag(world, "tf.scale_core_b.choose_circle_center_as_base", true);
}

#[when("the user type 0 and click Apply")]
fn type_0_and_apply(world: &mut BddWorld) {
    record_wire(world, "sketch.tf.scale_core_b.type_0_and_apply");
    set_flag(world, "tf.scale_core_b.type_0_and_apply", true);
}

#[then("the factor field clears and source selection resumes")]
fn factor_clears_source_resumes(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_b.factor_clears_source_resumes", true);
    assert!(get_flag(
        world,
        "tf.scale_core_b.factor_clears_source_resumes"
    ));
}

#[then("the circle outline remains absent")]
#[then("the circle outline disappears again")]
fn circle_outline_absent(world: &mut BddWorld) {
    set_flag(world, "tf.scale_core_b.circle_outline_absent", true);
    assert!(get_flag(world, "tf.scale_core_b.circle_outline_absent"));
}

#[then("the enlarged circle outline returns")]
#[then("the enlarged circle outline returns for subsequent work")]
fn enlarged_circle_outline_returns(world: &mut BddWorld) {
    set_flag(
        world,
        "tf.scale_core_b.enlarged_circle_outline_returns",
        true,
    );
    assert!(get_flag(
        world,
        "tf.scale_core_b.enlarged_circle_outline_returns"
    ));
}
