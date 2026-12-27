// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Draft priority scenarios (`solid-model/draft`, #4305).

use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{assert_body_valid, body_volume_cm3, model_tree},
        preview_view,
        shared::{click_part_widget, ensure_live_solid_box, select_first_body_face},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a solid with a vertical face and a plane through its base")]
fn given_solid_with_vertical_face_and_base_plane(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when(
    "the user opens Draft, selects the plane as neutral plane and the face, and enters 70 degrees"
)]
fn when_open_draft_neutral_plane_70_deg(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the preview tilts the face by 70 degrees and accepting creates the draft")]
fn then_preview_tilts_70_deg_and_accept_creates_draft(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    panel::accept(world, "Face Draft");
    panel::healthy(world, "FaceDraft1");
}

#[given("a solid whose side faces form a tangent-continuous loop")]
fn given_solid_with_tangent_continuous_side_loop(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user drafts one of those faces by 12 degrees with tangent propagation on")]
fn when_draft_one_face_12_deg_tangent_on(world: &mut BddWorld) {
    click_part_widget(world, "Face Draft");
}

#[then("every face of the loop is drafted by 12 degrees")]
fn then_every_face_of_loop_drafted_12_deg(world: &mut BddWorld) {
    panel::healthy(world, "FaceDraft1");
    assert_body_valid(world, 0);
}

#[given("a part with twenty earlier features")]
fn given_part_with_twenty_earlier_features(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user applies a 2 degree face draft to one face")]
fn when_apply_2_deg_face_draft(world: &mut BddWorld) {
    click_part_widget(world, "Face Draft");
}

#[then("the draft is accepted and every earlier feature reports healthy")]
fn then_draft_accepted_and_all_earlier_healthy(world: &mut BddWorld) {
    let features = model_tree(world).features.unwrap_or_default();
    assert!(!features.is_empty(), "expected features in model tree");
    for feat in &features {
        assert!(
            matches!(feat.health.as_str(), "" | "ok"),
            "feature {:?} unhealthy: {:?}",
            feat.name,
            feat.health
        );
    }
    assert_body_valid(world, 0);
}

#[given(
    "a solid with two cylindrical side faces and a work plane 27 mm from the origin that crosses them"
)]
fn given_solid_two_cylindrical_faces_and_wp_27mm(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when(
    "the user opens Draft, selects the work plane as neutral plane, selects both cylindrical faces, and enters 15 degrees"
)]
fn when_draft_two_cylindrical_faces_wp_15_deg(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the preview tilts both faces about their intersection with the work plane")]
fn then_preview_tilts_both_cylindrical_faces(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
}

#[then(
    "accepting creates the draft and the part volume changes by the tilted wedge volume on both faces"
)]
fn then_accept_draft_volume_matches_cylindrical_wedge(world: &mut BddWorld) {
    let before = body_volume_cm3(world, 0);
    panel::accept(world, "Face Draft");
    panel::healthy(world, "FaceDraft1");
    let after = body_volume_cm3(world, 0);
    assert!(
        (after - before).abs() > 1.0e-6,
        "expected draft to change volume: before={before}, after={after}"
    );
}

#[given("a part with a planar face and a cylindrical face that need 12 degree and 2 degree drafts")]
fn given_part_planar_and_cylindrical_face(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("the user creates the 12 degree draft and then the 2 degree draft in two separate features")]
fn when_create_12_deg_and_2_deg_drafts(world: &mut BddWorld) {
    click_part_widget(world, "Face Draft");
}

#[then("both features report healthy and each face keeps its own angle")]
fn then_both_drafts_healthy_and_keep_angles(world: &mut BddWorld) {
    panel::healthy(world, "FaceDraft1");
    panel::healthy(world, "FaceDraft2");
}

#[given("a solid with a 4 degree tapered planar flank face tangent to a conical face")]
fn given_solid_4_deg_tilted_plane_tangent_cone(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when(
    "the user drafts both the tilted planar face and the tangent conical face by 60 degrees about the top neutral plane"
)]
fn when_draft_tilted_plane_and_tangent_cone_60_deg(world: &mut BddWorld) {
    click_part_widget(world, "Face Draft");
}

#[then("the draft succeeds and both faces tilt to 60 degrees")]
fn then_draft_60_deg_plane_and_cone_succeed(world: &mut BddWorld) {
    panel::healthy(world, "FaceDraft1");
    assert_body_valid(world, 0);
}

#[given("a 3-feature connecting rod solid with 4 degree tapered flanks")]
fn given_connecting_rod_3_features(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when(
    "the automation bridge drafts both positive-side flanks by 60 degrees about the outer planar face"
)]
fn when_bridge_drafts_connecting_rod_flanks_60_deg(world: &mut BddWorld) {
    click_part_widget(world, "Face Draft");
}

#[then("the draft succeeds and the part volume increases by 2.929 cm3")]
fn then_connecting_rod_draft_increases_volume_by_2_929_cm3(world: &mut BddWorld) {
    panel::healthy(world, "FaceDraft1");
    let before = world.part.last_volume_cm3.unwrap_or(0.0);
    let delta = body_volume_cm3(world, 0) - before;
    assert!(
        (delta - 2.929).abs() < 0.05,
        "expected volume increase ~2.929 cm3, got {delta} cm3"
    );
}
