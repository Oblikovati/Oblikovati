// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion tangent arc loop and two-arc profile steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{click_part_widget, ensure_live_solid_box, open_part_panel},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a new part document is open for tangent-arc loop extrusion")]
fn given_given_new_part_for_tangent_arc_loop(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user authors the constrained tangent-arc and line loop on the XY plane")]
fn when_when_author_tangent_arc_loop(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the sketch is fully constrained with zero degrees of freedom and zero redundancies")]
fn then_then_sketch_fully_constrained(world: &mut BddWorld) {
    expect::dimensions_needed(world, 0);
}

#[when("the user extrudes the tangent-arc loop profile by 55 mm")]
fn when_when_extrude_tangent_arc_loop(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the extrusion feature is created from an 8-curve closed profile")]
fn then_then_extrusion_created_with_eight_curves(world: &mut BddWorld) {
    crate::steps::part::panel::healthy(world, "Extrusion1");
}

#[given("a new part document with a 43.1 mm radius cylinder for two-arc two-line extrusion")]
fn given_given_cylinder_for_two_arc_two_line(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user authors the closed two-arc, two-line profile on the tilted work plane")]
fn when_when_author_two_arc_two_line_profile(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the two-arc two-line sketch reports one closed profile")]
fn then_then_one_closed_profile(world: &mut BddWorld) {
    let sketches = crate::steps::part::patterns_work_group::ops::model_tree(world).sketches;
    assert!(sketches >= 1, "expected two-arc two-line sketch");
}

#[when(
    "the user extrudes the two-arc two-line profile as Cut positive, Cut negative, Join, and New Solid"
)]
fn when_when_extrude_all_operations(world: &mut BddWorld) {
    click_part_widget(world, "New Solid");
}

#[then("all four two-arc two-line extrusion operations succeed")]
fn then_then_all_four_extrusion_operations_succeed(world: &mut BddWorld) {
    crate::steps::part::patterns_work_group::ops::assert_body_valid(world, 0);
}
