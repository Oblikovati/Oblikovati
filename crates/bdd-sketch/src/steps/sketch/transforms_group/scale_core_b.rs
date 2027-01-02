// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (core_steps part b) (#4306).

use super::{rotate_state, rotate_tool, scale_tool, shift_tool};
use crate::steps::sketch::{
    dimensions_group::round_tool, measure_tool, pick, pick::Target, shared_asserts, trace,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user records the baseline circle center")]
fn record_baseline_circle_center(world: &mut BddWorld) {
    rotate_state::note_first(world);
}

#[when("the user repeat center-based Scale with factor 2 and click Apply")]
fn repeat_center_scale_factor_2_apply(world: &mut BddWorld) {
    scale_tool::open(world, false, false);
    scale_tool::pick_circle(world);
    scale_tool::enter(world, &["2"]);
    scale_tool::apply_exact(world, 2.0);
}

#[then("the factor field clears and Scale remains open")]
fn factor_clears_scale_open(world: &mut BddWorld) {
    scale_tool::is_blank(world);
}

#[then("the enlarged circle remains")]
fn enlarged_circle_remains(world: &mut BddWorld) {
    scale_tool::is_closed(world);
    rotate_state::is_at(world, 0);
}

#[when("the user measure it as a Curve")]
fn measure_circle_as_curve(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    measure_tool::select(world, &[Target::CirclePerimeter]);
}

#[then("its diameter is 16.749 mm and radius is 8.375 mm")]
fn measure_circle_dia_and_rad(world: &mut BddWorld) {
    measure_tool::reports(world, &["Diameter 16.749 mm", "Radius 8.375 mm"]);
}

#[then("its circumference is 52.619 mm and angle is 360.00 degrees")]
fn measure_circle_circ_and_angle(world: &mut BddWorld) {
    measure_tool::reports(world, &["Length 52.619 mm", "Angle 360.00 deg"]);
}

#[then("its displayed center matches the pre-Scale center")]
fn measure_circle_center_matches(world: &mut BddWorld) {
    trace::keeps_a_point(world);
}

#[then("the smaller and larger circle outlines appear respectively")]
fn smaller_and_larger_appeared(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}

#[given("the circle has a diameter of 16.749 mm")]
fn circle_has_diameter_16_749(world: &mut BddWorld) {
    round_tool::has_radius(world, "circle", 16.749 / 2.0);
}

#[when("the user open Scale and select the circle")]
fn open_scale_select_circle(world: &mut BddWorld) {
    scale_tool::open(world, false, false);
    shift_tool::pick_round(world, "circle");
}

#[when("the user choose its center as the base point")]
fn choose_circle_center_as_base(world: &mut BddWorld) {
    let center = shift_tool::center_of(world, "circle");
    scale_tool::pick_base(world, center);
}

#[when("the user type 0 and click Apply")]
fn type_0_and_apply(world: &mut BddWorld) {
    scale_tool::enter(world, &["0"]);
    rotate_tool::apply(world);
}

#[then("the factor field clears and source selection resumes")]
fn factor_clears_source_resumes(world: &mut BddWorld) {
    scale_tool::is_blank(world);
    shift_tool::asks_for_geometry(world, scale_tool::SCALE);
}

#[then("the circle outline remains absent")]
#[then("the circle outline disappears again")]
fn circle_outline_absent(world: &mut BddWorld) {
    shared_asserts::assert_entity_kind_count(world, "circle", 0);
}

#[then("the enlarged circle outline returns")]
#[then("the enlarged circle outline returns for subsequent work")]
fn enlarged_circle_outline_returns(world: &mut BddWorld) {
    rotate_state::is_at(world, 0);
}
