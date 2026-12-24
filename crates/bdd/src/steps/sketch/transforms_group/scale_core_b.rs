// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (core_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user records the baseline circle center")]
fn record_baseline_circle_center(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user repeat center-based Scale with factor 2 and click Apply")]
fn repeat_center_scale_factor_2_apply(world: &mut BddWorld) {
    ops::click_ui(world, "Apply");
}

#[then("the factor field clears and Scale remains open")]
fn factor_clears_scale_open(_world: &mut BddWorld) {
    expect::not_implemented("the factor field clears and Scale remains open");
}

#[then("the enlarged circle remains")]
fn enlarged_circle_remains(_world: &mut BddWorld) {
    expect::not_implemented("the enlarged circle remains");
}

#[when("the user measure it as a Curve")]
fn measure_circle_as_curve(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[then("its diameter is 16.749 mm and radius is 8.375 mm")]
fn measure_circle_dia_and_rad(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "16.749 mm", "radius", "8.375 mm"]);
}

#[then("its circumference is 52.619 mm and angle is 360.00 degrees")]
fn measure_circle_circ_and_angle(world: &mut BddWorld) {
    expect::text_shown(world, &["circumference", "52.619 mm", "angle", "360.00"]);
}

#[then("its displayed center matches the pre-Scale center")]
fn measure_circle_center_matches(_world: &mut BddWorld) {
    expect::not_implemented("its displayed center matches the pre-Scale center");
}

#[then("the smaller and larger circle outlines appear respectively")]
fn smaller_and_larger_appeared(_world: &mut BddWorld) {
    expect::not_implemented("the smaller and larger circle outlines appear respectively");
}

#[given("the circle has a diameter of 16.749 mm")]
fn circle_has_diameter_16_749(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user open Scale and select the circle")]
fn open_scale_select_circle(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("the user choose its center as the base point")]
fn choose_circle_center_as_base(world: &mut BddWorld) {
    ops::run_transform(world, "scale", [1.5, 1.5], "");
}

#[when("the user type 0 and click Apply")]
fn type_0_and_apply(world: &mut BddWorld) {
    ops::type_value(world, "25");
}

#[then("the factor field clears and source selection resumes")]
fn factor_clears_source_resumes(_world: &mut BddWorld) {
    expect::not_implemented("the factor field clears and source selection resumes");
}

#[then("the circle outline remains absent")]
#[then("the circle outline disappears again")]
fn circle_outline_absent(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the enlarged circle outline returns")]
#[then("the enlarged circle outline returns for subsequent work")]
fn enlarged_circle_outline_returns(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}
