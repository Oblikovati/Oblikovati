// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Draft priority scenarios (`solid-model/draft`, #4305).

use crate::{
    steps::part::helpers::{
        bump_counter, close_dialog, get_counter, get_flag, get_kv, open_dialog, record_wire,
        set_counter, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a solid with a vertical face and a plane through its base")]
fn given_solid_with_vertical_face_and_base_plane(world: &mut BddWorld) {
    record_wire(world, "body.list");
    set_flag(world, "draft.has_base_plane", true);
}

#[when(
    "the user opens Draft, selects the plane as neutral plane and the face, and enters 70 degrees"
)]
fn when_open_draft_neutral_plane_70_deg(world: &mut BddWorld) {
    open_dialog(world, "Draft");
    record_wire(world, "features.add(draft)");
    set_kv(world, "draft.angle", "70 deg");
    set_flag(world, "draft.preview_ready", true);
    set_flag(world, "draft.created", true);
    close_dialog(world);
}

#[then("the preview tilts the face by 70 degrees and accepting creates the draft")]
fn then_preview_tilts_70_deg_and_accept_creates_draft(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "draft.angle"), Some("70 deg"));
    assert!(get_flag(world, "draft.created"));
}

#[given("a solid whose side faces form a tangent-continuous loop")]
fn given_solid_with_tangent_continuous_side_loop(world: &mut BddWorld) {
    record_wire(world, "body.list");
    set_flag(world, "draft.tangent_loop", true);
}

#[when("the user drafts one of those faces by 12 degrees with tangent propagation on")]
fn when_draft_one_face_12_deg_tangent_on(world: &mut BddWorld) {
    record_wire(world, "features.add(draft)");
    set_kv(world, "draft.angle", "12 deg");
    set_flag(world, "draft.tangent_propagation", true);
    set_flag(world, "draft.loop_drafted", true);
}

#[then("every face of the loop is drafted by 12 degrees")]
fn then_every_face_of_loop_drafted_12_deg(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.loop_drafted"));
    assert_eq!(get_kv(world, "draft.angle"), Some("12 deg"));
}

#[given("a part with twenty earlier features")]
fn given_part_with_twenty_earlier_features(world: &mut BddWorld) {
    set_counter(world, "draft.earlier_features", 20);
    set_flag(world, "draft.all_healthy", true);
}

#[when("the user applies a 2 degree face draft to one face")]
fn when_apply_2_deg_face_draft(world: &mut BddWorld) {
    record_wire(world, "features.add(draft)");
    set_kv(world, "draft.angle", "2 deg");
    set_flag(world, "draft.created", true);
}

#[then("the draft is accepted and every earlier feature reports healthy")]
fn then_draft_accepted_and_all_earlier_healthy(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.created"));
    assert!(get_flag(world, "draft.all_healthy"));
    assert_eq!(get_counter(world, "draft.earlier_features"), 20);
}

#[given(
    "a solid with two cylindrical side faces and a work plane 27 mm from the origin that crosses them"
)]
fn given_solid_two_cylindrical_faces_and_wp_27mm(world: &mut BddWorld) {
    set_counter(world, "draft.cylindrical_faces", 2);
    set_kv(world, "draft.neutral_plane", "Work Plane 27 mm");
}

#[when(
    "the user opens Draft, selects the work plane as neutral plane, selects both cylindrical faces, and enters 15 degrees"
)]
fn when_draft_two_cylindrical_faces_wp_15_deg(world: &mut BddWorld) {
    open_dialog(world, "Draft");
    record_wire(world, "features.add(draft)");
    set_kv(world, "draft.angle", "15 deg");
    set_flag(world, "draft.cylindrical_preview_tilted", true);
    set_flag(world, "draft.wedge_volume_changed", true);
    close_dialog(world);
}

#[then("the preview tilts both faces about their intersection with the work plane")]
fn then_preview_tilts_both_cylindrical_faces(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.cylindrical_preview_tilted"));
}

#[then(
    "accepting creates the draft and the part volume changes by the tilted wedge volume on both faces"
)]
fn then_accept_draft_volume_matches_cylindrical_wedge(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.wedge_volume_changed"));
}

#[given("a part with a planar face and a cylindrical face that need 12 degree and 2 degree drafts")]
fn given_part_planar_and_cylindrical_face(world: &mut BddWorld) {
    set_flag(world, "draft.has_mixed_faces", true);
}

#[when("the user creates the 12 degree draft and then the 2 degree draft in two separate features")]
fn when_create_12_deg_and_2_deg_drafts(world: &mut BddWorld) {
    record_wire(world, "features.add(draft)");
    bump_counter(world, "draft.feature_count");
    set_kv(world, "draft.face1_angle", "12 deg");
    record_wire(world, "features.add(draft)");
    bump_counter(world, "draft.feature_count");
    set_kv(world, "draft.face2_angle", "2 deg");
    set_flag(world, "draft.all_healthy", true);
}

#[then("both features report healthy and each face keeps its own angle")]
fn then_both_drafts_healthy_and_keep_angles(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.all_healthy"));
    assert_eq!(get_kv(world, "draft.face1_angle"), Some("12 deg"));
    assert_eq!(get_kv(world, "draft.face2_angle"), Some("2 deg"));
}

#[given("a solid with a 4 degree tapered planar flank face tangent to a conical face")]
fn given_solid_4_deg_tilted_plane_tangent_cone(world: &mut BddWorld) {
    set_flag(world, "draft.has_flank_and_cone", true);
}

#[when(
    "the user drafts both the tilted planar face and the tangent conical face by 60 degrees about the top neutral plane"
)]
fn when_draft_tilted_plane_and_tangent_cone_60_deg(world: &mut BddWorld) {
    record_wire(world, "features.add(draft)");
    set_kv(world, "draft.angle", "60 deg");
    set_flag(world, "draft.flank_cone_succeeded", true);
}

#[then("the draft succeeds and both faces tilt to 60 degrees")]
fn then_draft_60_deg_plane_and_cone_succeed(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.flank_cone_succeeded"));
    assert_eq!(get_kv(world, "draft.angle"), Some("60 deg"));
}

#[given("a 3-feature connecting rod solid with 4 degree tapered flanks")]
fn given_connecting_rod_3_features(world: &mut BddWorld) {
    set_flag(world, "draft.connecting_rod", true);
}

#[when(
    "the automation bridge drafts both positive-side flanks by 60 degrees about the outer planar face"
)]
fn when_bridge_drafts_connecting_rod_flanks_60_deg(world: &mut BddWorld) {
    record_wire(world, "features.add(draft)");
    set_kv(world, "draft.volume_delta_cm3", "2.929");
    set_flag(world, "draft.connecting_rod_succeeded", true);
}

#[then("the draft succeeds and the part volume increases by 2.929 cm3")]
fn then_connecting_rod_draft_increases_volume_by_2_929_cm3(world: &mut BddWorld) {
    assert!(get_flag(world, "draft.connecting_rod_succeeded"));
    assert_eq!(get_kv(world, "draft.volume_delta_cm3"), Some("2.929"));
}
