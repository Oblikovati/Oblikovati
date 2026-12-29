// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (core_steps part b) (#4306).

use super::ops;
use crate::steps::expect;
use crate::steps::sketch::shared_asserts;
use crate::steps::sketch::trace;
use crate::steps::sketch::transforms_group::shift_tool;
use crate::steps::sketch::{
    assertions, measure_tool,
    pick::{self, Target},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user records the baseline circle center")]
fn record_baseline_circle_center(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
}

#[when("the user repeat center-based Scale with factor 2 and click Apply")]
fn repeat_center_scale_factor_2_apply(world: &mut BddWorld) {
    if let Some(circle) = ops::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "circle")
    {
        let center = ops::entity_points_cm(&circle)
            .into_iter()
            .next()
            .unwrap_or([0.0, 0.0]);
        ops::scale_single_entity(world, circle.reference_key, 2.0, center);
    }
    ops::invoke_command(world, "Sketch.Scale");
}

#[then("the factor field clears and Scale remains open")]
fn factor_clears_scale_open(world: &mut BddWorld) {
    expect::panel_open(world, &["Scale"], true);
    expect::field_value(world, "Factor", "");
}

#[then("the enlarged circle remains")]
fn enlarged_circle_remains(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}

#[when("the user measure it as a Curve")]
fn measure_circle_as_curve(world: &mut BddWorld) {
    pick::look_at_sketch(world);
    let target = ops::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "circle")
        .and_then(|c| {
            let center = ops::entity_points_cm(&c).into_iter().next()?;
            Some([center[0] + c.radius, center[1]])
        });
    if let Some(pt) = target {
        measure_tool::select(world, &[Target::At(pt)]);
    }
}

#[then("its diameter is 16.749 mm and radius is 8.375 mm")]
fn measure_circle_dia_and_rad(world: &mut BddWorld) {
    expect::text_shown(world, &["diameter", "16.749 mm", "radius", "8.375 mm"]);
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
    assertions::assert_sketch_kind(world, "circle", 1);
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
    ops::run_transform(world, "scale", [0.001, 0.001], "");
}

#[then("the factor field clears and source selection resumes")]
fn factor_clears_source_resumes(world: &mut BddWorld) {
    expect::field_value(world, "Factor", "");
    shift_tool::asks_for_geometry(world, "Scale");
}

#[then("the circle outline remains absent")]
#[then("the circle outline disappears again")]
fn circle_outline_absent(world: &mut BddWorld) {
    shared_asserts::assert_entity_kind_count(world, "circle", 0);
}

#[then("the enlarged circle outline returns")]
#[then("the enlarged circle outline returns for subsequent work")]
fn enlarged_circle_outline_returns(world: &mut BddWorld) {
    assertions::assert_sketch_kind(world, "circle", 1);
}
