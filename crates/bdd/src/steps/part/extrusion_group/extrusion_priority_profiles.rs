// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion priority profile, feature history, and edit latency steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a sketch contains two large arcs, four corner arcs and two lines whose consecutive ends coincide"
)]
fn given_sketch_tangent_arc_loop(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the sketch reports Fully Constrained")]
fn given_assert_sketch_fully_constrained(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the user extrudes the profile 32 mm with Join onto a solid below it")]
fn when_extrude_tangent_loop_32mm_join(world: &mut BddWorld) {
    click_part_widget(world, "Join");
}

#[then("the extrusion is accepted and the model reports healthy")]
fn then_assert_extrusion_accepted_healthy(_world: &mut BddWorld) {
    expect::not_implemented("the extrusion is accepted and the model reports healthy");
}

#[then("the added volume equals the profile area times 32 mm within 0.01 percent")]
fn then_assert_added_volume_within_0_01_percent(_world: &mut BddWorld) {
    expect::not_implemented(
        "the added volume equals the profile area times 32 mm within 0.01 percent",
    );
}

#[given("a sketch closes a loop from an ellipse arc, two spline segments and two lines")]
fn given_sketch_ellipse_arc_and_splines(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the user extrudes that profile 4 mm with Join")]
fn when_extrude_ellipse_spline_4mm_join(world: &mut BddWorld) {
    click_part_widget(world, "Join");
}

#[then("the region selector lists the loop as one closed profile")]
fn then_assert_one_closed_profile(_world: &mut BddWorld) {
    expect::not_implemented("the region selector lists the loop as one closed profile");
}

#[given("a new part document is open for long feature history regression")]
fn given_given_new_part_for_long_history(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user builds a cylinder and applies fifty cuts to the same body")]
fn when_when_build_cylinder_and_fifty_cuts(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("every feature in the long history is healthy")]
fn then_then_every_feature_healthy(_world: &mut BddWorld) {
    expect::not_implemented("every feature in the long history is healthy");
}

#[then("the modified base face keeps the same reference key across all fifty cuts")]
fn then_then_base_face_key_stable(_world: &mut BddWorld) {
    expect::not_implemented(
        "the modified base face keeps the same reference key across all fifty cuts",
    );
}

#[then("every reference key remains below the derived reference byte limit")]
fn then_then_keys_below_byte_limit(_world: &mut BddWorld) {
    expect::not_implemented("every reference key remains below the derived reference byte limit");
}

#[given("a new part document is open for sketch-edit latency regression")]
fn given_given_new_part_for_latency(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user builds the three-feature piston with cylinder, join, and cut")]
fn when_when_build_three_feature_piston(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[when("the user adds four lines to an unrelated sketch after each feature")]
fn when_when_adds_four_lines(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("every unrelated sketch edit avoids rebuilding or remeshing existing solids")]
fn then_then_no_remeshing(_world: &mut BddWorld) {
    expect::not_implemented(
        "every unrelated sketch edit avoids rebuilding or remeshing existing solids",
    );
}

#[then("every unrelated sketch edit stays within the latency budget")]
fn then_then_within_latency_budget(_world: &mut BddWorld) {
    expect::not_implemented("every unrelated sketch edit stays within the latency budget");
}
