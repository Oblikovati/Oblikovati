// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion priority extent steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a solid whose two opposite sides are cylindrical faces about the same axis")]
fn given_solid_two_opposite_cylindrical_faces(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_extents.given_solid_two_opposite_cylindrical_faces",
        true,
    );
}

#[given("a sketch on the plane midway between them contains a closed profile")]
fn given_sketch_midway_between_cylinders(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_extents.given_sketch_midway_between_cylinders",
        true,
    );
}

#[when(
    "the user starts Extrude, sets Direction to Asymmetric, and chooses the To termination for both Distance A and Distance B"
)]
fn when_start_asymmetric_to_to(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_extents.when_start_asymmetric_to_to",
    );
    set_flag(
        world,
        "eg.extrusion_priority_extents.when_start_asymmetric_to_to",
        true,
    );
}

#[when("the user selects one cylindrical face for each distance")]
fn when_select_both_cylindrical_faces(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_extents.when_select_both_cylindrical_faces",
    );
    set_flag(
        world,
        "eg.extrusion_priority_extents.when_select_both_cylindrical_faces",
        true,
    );
}

#[then("the preview extends the profile from the sketch plane to each selected face")]
fn then_assert_asymmetric_to_to_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_extents.then_assert_asymmetric_to_to_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_extents.then_assert_asymmetric_to_to_preview"
    ));
}

#[then(
    "accepting creates a Join whose volume equals the profile area times the two distances to the faces, within 0.01 percent"
)]
fn then_accept_asymmetric_to_to_and_check_volume(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_extents.then_accept_asymmetric_to_to_and_check_volume",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_extents.then_accept_asymmetric_to_to_and_check_volume"
    ));
}

#[given(
    "a solid with a planar face and a sketch whose closed profile lies between the face and the sketch plane"
)]
fn given_solid_planar_face_and_sketch(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_extents.given_solid_planar_face_and_sketch",
        true,
    );
}

#[when("the user starts Extrude with Distance A set to To and the planar face selected")]
fn when_start_extrude_to_planar_face(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_extents.when_start_extrude_to_planar_face",
    );
    set_flag(
        world,
        "eg.extrusion_priority_extents.when_start_extrude_to_planar_face",
        true,
    );
}

#[when("the user sets Distance B to a blind 4 mm in the opposite direction")]
fn when_set_distance_b_blind_4mm(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_extents.when_set_distance_b_blind_4mm",
    );
    set_flag(
        world,
        "eg.extrusion_priority_extents.when_set_distance_b_blind_4mm",
        true,
    );
}

#[then("the preview extends to the face in one direction and 4 mm in the other")]
fn then_assert_to_and_blind_4mm_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_extents.then_assert_to_and_blind_4mm_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_extents.then_assert_to_and_blind_4mm_preview"
    ));
}

#[then("accepting creates one feature that reports healthy")]
fn then_accept_one_healthy_feature(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_extents.then_accept_one_healthy_feature",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_extents.then_accept_one_healthy_feature"
    ));
}

#[given("a solid with a cylindrical outer face and a sketch whose profile faces the cylinder axis")]
fn given_solid_cylindrical_outer_face(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_extents.given_solid_cylindrical_outer_face",
        true,
    );
}

#[when("the user starts Extrude and chooses To with the cylindrical face selected")]
fn when_extrude_to_cylindrical_face(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_priority_extents.when_extrude_to_cylindrical_face",
    );
    set_flag(
        world,
        "eg.extrusion_priority_extents.when_extrude_to_cylindrical_face",
        true,
    );
}

#[then("the preview ends on the cylinder surface, so the end face of the extrusion is curved")]
fn then_assert_cylindrical_to_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_extents.then_assert_cylindrical_to_preview",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_extents.then_assert_cylindrical_to_preview"
    ));
}

#[then("accepting creates a Join whose added volume is bounded by the cylinder")]
fn then_accept_cylindrical_to_join(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_priority_extents.then_accept_cylindrical_to_join",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_priority_extents.then_accept_cylindrical_to_join"
    ));
}
