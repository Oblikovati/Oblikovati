// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion priority extent steps (#4305).

use crate::steps::expect;
use crate::{
    steps::part::shared::{
        ensure_live_sketch_rect, ensure_live_solid_box, open_part_panel, select_first_body_face,
        type_part_text,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a solid whose two opposite sides are cylindrical faces about the same axis")]
fn given_solid_two_opposite_cylindrical_faces(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[given("a sketch on the plane midway between them contains a closed profile")]
fn given_sketch_midway_between_cylinders(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when(
    "the user starts Extrude, sets Direction to Asymmetric, and chooses the To termination for both Distance A and Distance B"
)]
fn when_start_asymmetric_to_to(world: &mut BddWorld) {
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user selects one cylindrical face for each distance")]
fn when_select_both_cylindrical_faces(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the preview extends the profile from the sketch plane to each selected face")]
fn then_assert_asymmetric_to_to_preview(_world: &mut BddWorld) {
    expect::not_implemented(
        "the preview extends the profile from the sketch plane to each selected face",
    );
}

#[then(
    "accepting creates a Join whose volume equals the profile area times the two distances to the faces, within 0.01 percent"
)]
fn then_accept_asymmetric_to_to_and_check_volume(_world: &mut BddWorld) {
    expect::not_implemented(
        "accepting creates a Join whose volume equals the profile area times the two distances to the faces, within 0.01 percent",
    );
}

#[given(
    "a solid with a planar face and a sketch whose closed profile lies between the face and the sketch plane"
)]
fn given_solid_planar_face_and_sketch(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user starts Extrude with Distance A set to To and the planar face selected")]
fn when_start_extrude_to_planar_face(world: &mut BddWorld) {
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[when("the user sets Distance B to a blind 4 mm in the opposite direction")]
fn when_set_distance_b_blind_4mm(world: &mut BddWorld) {
    type_part_text(world, "4");
}

#[then("the preview extends to the face in one direction and 4 mm in the other")]
fn then_assert_to_and_blind_4mm_preview(_world: &mut BddWorld) {
    expect::not_implemented(
        "the preview extends to the face in one direction and 4 mm in the other",
    );
}

#[then("accepting creates one feature that reports healthy")]
fn then_accept_one_healthy_feature(_world: &mut BddWorld) {
    expect::not_implemented("accepting creates one feature that reports healthy");
}

#[given("a solid with a cylindrical outer face and a sketch whose profile faces the cylinder axis")]
fn given_solid_cylindrical_outer_face(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user starts Extrude and chooses To with the cylindrical face selected")]
fn when_extrude_to_cylindrical_face(world: &mut BddWorld) {
    open_part_panel(world, "Create.Extrude", "Extrude");
}

#[then("the preview ends on the cylinder surface, so the end face of the extrusion is curved")]
fn then_assert_cylindrical_to_preview(_world: &mut BddWorld) {
    expect::not_implemented(
        "the preview ends on the cylinder surface, so the end face of the extrusion is curved",
    );
}

#[then("accepting creates a Join whose added volume is bounded by the cylinder")]
fn then_accept_cylindrical_to_join(_world: &mut BddWorld) {
    expect::not_implemented(
        "accepting creates a Join whose added volume is bounded by the cylinder",
    );
}
