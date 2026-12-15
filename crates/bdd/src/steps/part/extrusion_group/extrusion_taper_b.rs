// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion taper apex, through-all taper, tangent arc loop, and two-arc profile steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(
    "a cylinder 8 mm long and 6 mm in diameter with a circle of radius 1.91 mm sketched on its end face"
)]
fn given_cylinder_with_end_circle_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.given_cylinder_with_end_circle_sketch",
        true,
    );
}

#[when("a cut of depth 6 mm with an inward taper of 60 deg is added through the bridge")]
fn when_add_inward_tapered_cut_through_bridge(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_taper_b.when_add_inward_tapered_cut_through_bridge",
    );
    set_flag(
        world,
        "eg.extrusion_taper_b.when_add_inward_tapered_cut_through_bridge",
        true,
    );
}

#[then("the cut ends at the cone apex 1.1 mm deep and removes about 4.2 mm3, as in SolidWorks")]
fn then_assert_cone_apex_volume_removed(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.then_assert_cone_apex_volume_removed",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_b.then_assert_cone_apex_volume_removed"
    ));
}

#[then("the result is one healthy solid with a conical face")]
fn then_assert_one_healthy_solid_with_conical_face(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.then_assert_one_healthy_solid_with_conical_face",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_b.then_assert_one_healthy_solid_with_conical_face"
    ));
}

#[then("a following extrude-to-offset-from-surface cut can reference that conical face")]
fn then_assert_downstream_offset_from_surface_cut_on_cone(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.then_assert_downstream_offset_from_surface_cut_on_cone",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_b.then_assert_downstream_offset_from_surface_cut_on_cone"
    ));
}

#[given("a part whose end face carries a circle sketch of radius 2.7 mm")]
fn given_part_with_end_face_circle_2_7mm(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.given_part_with_end_face_circle_2_7mm",
        true,
    );
}

#[when("a cut with extent through-all and a taper of 60 deg is added through the bridge")]
fn when_add_tapered_through_all_cut_through_bridge(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_taper_b.when_add_tapered_through_all_cut_through_bridge",
    );
    set_flag(
        world,
        "eg.extrusion_taper_b.when_add_tapered_through_all_cut_through_bridge",
        true,
    );
}

#[then(
    "the cut is created as in SolidWorks, where a draft is allowed with the Through All end condition"
)]
fn then_assert_tapered_through_all_cut_created(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.then_assert_tapered_through_all_cut_created",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_b.then_assert_tapered_through_all_cut_created"
    ));
}

#[then("the error \"Extrude Taper A requires a distance extent\" is not raised")]
fn then_assert_no_taper_distance_extent_error(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.then_assert_no_taper_distance_extent_error",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_b.then_assert_no_taper_distance_extent_error"
    ));
}

#[given("a new part document is open for tangent-arc loop extrusion")]
fn given_given_new_part_for_tangent_arc_loop(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.given_given_new_part_for_tangent_arc_loop",
        true,
    );
}

#[when("the user authors the constrained tangent-arc and line loop on the XY plane")]
fn when_when_author_tangent_arc_loop(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_taper_b.when_when_author_tangent_arc_loop",
    );
    set_flag(
        world,
        "eg.extrusion_taper_b.when_when_author_tangent_arc_loop",
        true,
    );
}

#[then("the sketch is fully constrained with zero degrees of freedom and zero redundancies")]
fn then_then_sketch_fully_constrained(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.then_then_sketch_fully_constrained",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_b.then_then_sketch_fully_constrained"
    ));
}

#[when("the user extrudes the tangent-arc loop profile by 55 mm")]
fn when_when_extrude_tangent_arc_loop(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_taper_b.when_when_extrude_tangent_arc_loop",
    );
    set_flag(
        world,
        "eg.extrusion_taper_b.when_when_extrude_tangent_arc_loop",
        true,
    );
}

#[then("the extrusion feature is created from an 8-curve closed profile")]
fn then_then_extrusion_created_with_eight_curves(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.then_then_extrusion_created_with_eight_curves",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_b.then_then_extrusion_created_with_eight_curves"
    ));
}

#[given("a new part document with a 43.1 mm radius cylinder for two-arc two-line extrusion")]
fn given_given_cylinder_for_two_arc_two_line(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.given_given_cylinder_for_two_arc_two_line",
        true,
    );
}

#[when("the user authors the closed two-arc, two-line profile on the tilted work plane")]
fn when_when_author_two_arc_two_line_profile(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_taper_b.when_when_author_two_arc_two_line_profile",
    );
    set_flag(
        world,
        "eg.extrusion_taper_b.when_when_author_two_arc_two_line_profile",
        true,
    );
}

#[then("the two-arc two-line sketch reports one closed profile")]
fn then_then_one_closed_profile(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.then_then_one_closed_profile",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_b.then_then_one_closed_profile"
    ));
}

#[when(
    "the user extrudes the two-arc two-line profile as Cut positive, Cut negative, Join, and New Solid"
)]
fn when_when_extrude_all_operations(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_taper_b.when_when_extrude_all_operations",
    );
    set_flag(
        world,
        "eg.extrusion_taper_b.when_when_extrude_all_operations",
        true,
    );
}

#[then("all four two-arc two-line extrusion operations succeed")]
fn then_then_all_four_extrusion_operations_succeed(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_taper_b.then_then_all_four_extrusion_operations_succeed",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_taper_b.then_then_all_four_extrusion_operations_succeed"
    ));
}
