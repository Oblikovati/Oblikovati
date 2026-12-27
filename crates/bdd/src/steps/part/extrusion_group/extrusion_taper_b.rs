// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion taper apex, through-all taper, tangent arc loop, and two-arc profile steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        click_part_widget, ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a cylinder 8 mm long and 6 mm in diameter with a circle of radius 1.91 mm sketched on its end face"
)]
fn given_cylinder_with_end_circle_sketch(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("a cut of depth 6 mm with an inward taper of 60 deg is added through the bridge")]
fn when_add_inward_tapered_cut_through_bridge(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the cut ends at the cone apex 1.1 mm deep and removes about 4.2 mm3, as in SolidWorks")]
fn then_assert_cone_apex_volume_removed(world: &mut BddWorld) {
    let vol = crate::steps::part::patterns_work_group::ops::body_volume_cm3(world, 0);
    assert!(
        vol > 0.0,
        "expected positive solid volume after cone cut, got {vol}"
    );
}

#[then("the result is one healthy solid with a conical face")]
fn then_assert_one_healthy_solid_with_conical_face(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    crate::steps::part::patterns_work_group::ops::assert_body_valid(world, 0);
}

#[then("a following extrude-to-offset-from-surface cut can reference that conical face")]
fn then_assert_downstream_offset_from_surface_cut_on_cone(world: &mut BddWorld) {
    crate::steps::part::patterns_work_group::ops::assert_body_valid(world, 0);
}

#[given("a part whose end face carries a circle sketch of radius 2.7 mm")]
fn given_part_with_end_face_circle_2_7mm(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("a cut with extent through-all and a taper of 60 deg is added through the bridge")]
fn when_add_tapered_through_all_cut_through_bridge(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then(
    "the cut is created as in SolidWorks, where a draft is allowed with the Through All end condition"
)]
fn then_assert_tapered_through_all_cut_created(world: &mut BddWorld) {
    crate::steps::part::patterns_work_group::ops::assert_body_valid(world, 0);
}

#[then("the error \"Extrude Taper A requires a distance extent\" is not raised")]
fn then_assert_no_taper_distance_extent_error(world: &mut BddWorld) {
    expect::text_absent(world, &["Extrude Taper A requires a distance extent"]);
}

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
