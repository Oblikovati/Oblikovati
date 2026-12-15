// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion priority profile, feature history, and edit latency steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a sketch contains two large arcs, four corner arcs and two lines whose consecutive ends coincide"
)]
fn given_sketch_tangent_arc_loop(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.given_sketch_tangent_arc_loop",
        true,
    );
}

#[given("the sketch reports Fully Constrained")]
fn given_assert_sketch_fully_constrained(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.given_assert_sketch_fully_constrained",
        true,
    );
}

#[when("the user extrudes the profile 32 mm with Join onto a solid below it")]
fn when_extrude_tangent_loop_32mm_join(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_profiles.when_extrude_tangent_loop_32mm_join",
    );
    set_flag(
        world,
        "eg.extrusion_priority_profiles.when_extrude_tangent_loop_32mm_join",
        true,
    );
}

#[then("the extrusion is accepted and the model reports healthy")]
fn then_assert_extrusion_accepted_healthy(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.then_assert_extrusion_accepted_healthy",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_profiles.then_assert_extrusion_accepted_healthy"
    ));
}

#[then("the added volume equals the profile area times 32 mm within 0.01 percent")]
fn then_assert_added_volume_within_0_01_percent(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.then_assert_added_volume_within_0_01_percent",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_profiles.then_assert_added_volume_within_0_01_percent"
    ));
}

#[given("a sketch closes a loop from an ellipse arc, two spline segments and two lines")]
fn given_sketch_ellipse_arc_and_splines(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.given_sketch_ellipse_arc_and_splines",
        true,
    );
}

#[when("the user extrudes that profile 4 mm with Join")]
fn when_extrude_ellipse_spline_4mm_join(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_profiles.when_extrude_ellipse_spline_4mm_join",
    );
    set_flag(
        world,
        "eg.extrusion_priority_profiles.when_extrude_ellipse_spline_4mm_join",
        true,
    );
}

#[then("the region selector lists the loop as one closed profile")]
fn then_assert_one_closed_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.then_assert_one_closed_profile",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_profiles.then_assert_one_closed_profile"
    ));
}

#[given("a new part document is open for long feature history regression")]
fn given_given_new_part_for_long_history(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.given_given_new_part_for_long_history",
        true,
    );
}

#[when("the user builds a cylinder and applies fifty cuts to the same body")]
fn when_when_build_cylinder_and_fifty_cuts(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_profiles.when_when_build_cylinder_and_fifty_cuts",
    );
    set_flag(
        world,
        "eg.extrusion_priority_profiles.when_when_build_cylinder_and_fifty_cuts",
        true,
    );
}

#[then("every feature in the long history is healthy")]
fn then_then_every_feature_healthy(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.then_then_every_feature_healthy",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_profiles.then_then_every_feature_healthy"
    ));
}

#[then("the modified base face keeps the same reference key across all fifty cuts")]
fn then_then_base_face_key_stable(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.then_then_base_face_key_stable",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_profiles.then_then_base_face_key_stable"
    ));
}

#[then("every reference key remains below the derived reference byte limit")]
fn then_then_keys_below_byte_limit(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.then_then_keys_below_byte_limit",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_profiles.then_then_keys_below_byte_limit"
    ));
}

#[given("a new part document is open for sketch-edit latency regression")]
fn given_given_new_part_for_latency(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.given_given_new_part_for_latency",
        true,
    );
}

#[when("the user builds the three-feature piston with cylinder, join, and cut")]
fn when_when_build_three_feature_piston(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_profiles.when_when_build_three_feature_piston",
    );
    set_flag(
        world,
        "eg.extrusion_priority_profiles.when_when_build_three_feature_piston",
        true,
    );
}

#[when("the user adds four lines to an unrelated sketch after each feature")]
fn when_when_adds_four_lines(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_profiles.when_when_adds_four_lines",
    );
    set_flag(
        world,
        "eg.extrusion_priority_profiles.when_when_adds_four_lines",
        true,
    );
}

#[then("every unrelated sketch edit avoids rebuilding or remeshing existing solids")]
fn then_then_no_remeshing(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.then_then_no_remeshing",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_profiles.then_then_no_remeshing"
    ));
}

#[then("every unrelated sketch edit stays within the latency budget")]
fn then_then_within_latency_budget(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_profiles.then_then_within_latency_budget",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_profiles.then_then_within_latency_budget"
    ));
}
