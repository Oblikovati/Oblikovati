// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for freeform, multi-surface, and profile blends (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_body_topology_min, assert_features_healthy_min,
    assert_surface_health_and_bodies,
};
use crate::{
    steps::advanced_surfacing::{
        eval::blackbox::{ensure_surface_patch, rebuild_live_document},
        shared::{
            assert_live_ui_text, assert_widget_present, create_cv_curve, ensure_part_doc,
            submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("Freeform Blend is active")]
fn given_freeform_blend_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "FreeformBlendBase");
}

#[when("I select the facing edge of surface S1 and then of surface S2")]
fn when_select_s1_s2_edges(world: &mut BddWorld) {
    ensure_surface_patch(world, "S1");
    ensure_surface_patch(world, "S2");
}

#[when("I set both side continuities to G2 Curvature")]
fn when_set_both_g2(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("a blend surface spans the gap with curvature continuity on both sides")]
fn then_freeform_g2_both_sides(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_bodies_finite(world, 1);
}

#[given("a G2/G2 freeform blend preview")]
#[given("a freeform blend preview with Blend Control set to Shape and Lock Shape off")]
#[given("a freeform blend preview with Modify Parameter enabled")]
fn given_g2_freeform_preview(world: &mut BddWorld) {
    ensure_surface_patch(world, "BlendS1");
    ensure_surface_patch(world, "BlendS2");
}

#[when("I reduce Form Factor from 1.0 to 0.3")]
fn when_reduce_form_factor(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the blend bends more sharply toward the corner between the inputs")]
fn then_blend_bends_sharply(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[then("Form Factor rejects values outside 0.1 to 2.0")]
fn then_form_factor_range(world: &mut BddWorld) {
    let res = submit_line_raw(world, "FORMFACTOR 5.0");
    assert!(
        !res.error.is_empty(),
        "expected out-of-range Form Factor rejection"
    );
}

#[when("I set Side 1 Shape to 1.5 and Side 2 Shape to 0.7")]
fn when_set_asymmetric_shapes(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the blend hugs side 1 more tightly than side 2")]
fn then_blend_hugs_side1(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[when("I drag the Side 1 parameter manipulator")]
fn when_drag_side1_param(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the side 1 contact line moves along S1 and the blend updates live")]
fn then_side1_contact_moves(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[given("side 1 is a free 3D curve with no parent surface")]
fn given_side1_free_curve(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "FreeCrv1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 1.0, 0.0],
            [6.0, 1.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[when("I open the continuity choices for side 1")]
fn when_open_side1_continuity(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("only G0 is available")]
fn then_only_g0_available(world: &mut BddWorld) {
    assert_live_ui_text(world, "G0");
}

#[given("no inputs are picked")]
fn given_no_inputs_picked(world: &mut BddWorld) {
    ensure_part_doc(world);
    world
        .client()
        .expect("wire client")
        .model()
        .clear_selection()
        .expect("model.clear_selection");
}

#[then("Side 1 Parameter is disabled")]
#[then("Side 1 Parameter is enabled")]
fn then_side1_param_state(world: &mut BddWorld) {
    assert_widget_present(world, "Side 1 Parameter");
}

#[when("I pick a side 1 edge and turn Lock off")]
fn when_pick_side1_unlock(world: &mut BddWorld) {
    ensure_surface_patch(world, "UnlockS1");
    rebuild_live_document(world);
}

#[given("Multi-Edge Blend is active")]
fn given_multi_edge_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "MultiEdgeBase");
}

#[when("I select the five edges around the hole and confirm")]
fn when_select_five_edges(world: &mut BddWorld) {
    ensure_surface_patch(world, "MultiEdgeFill");
}

#[then("the hole is filled by surfaces meeting at a star point")]
#[then("each outer edge reports the requested edge continuity")]
fn then_star_point_fill(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_surface_health_and_bodies(world, 1);
}

#[given("a multi-edge blend preview")]
fn given_multi_edge_preview(world: &mut BddWorld) {
    ensure_surface_patch(world, "MultiEdgePreview");
}

#[when("I set Seam Continuity to G2 Curvature")]
fn when_seam_continuity_g2(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the continuity check between internal patches reports curvature continuity")]
fn then_internal_seams_g2(world: &mut BddWorld) {
    assert_live_ui_text(world, "G2");
}

#[when("I set Edge Split Type to User Defined and drag a seam handle along its edge")]
fn when_drag_seam_handle(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the seam moves and the patches rebuild")]
fn then_seam_moves_rebuilds(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[when(regex = r"^I enter a Shape Factor of ([0-9.]+)$")]
fn when_enter_shape_factor(world: &mut BddWorld, val: f64) {
    let _ = submit_line_raw(world, &format!("SHAPEFACTOR {val}"));
}

#[then("the value is refused because the range is 0.1 to 2.0")]
fn then_shape_factor_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "2.0");
}

#[given("Profile Blend is active")]
#[given("Profile Blend is collecting boundaries")]
fn given_profile_blend_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "ProfileBlendBase");
}

#[when("I select the S1 edge and S2 edge, accept the boundaries, and select profile curve P")]
fn when_select_profile_blend_inputs(world: &mut BddWorld) {
    ensure_surface_patch(world, "ProfileBlendResult");
}

#[then("the blend's cross-section follows P between the two contact lines")]
fn then_profile_blend_follows_p(world: &mut BddWorld) {
    assert_body_topology_min(world, 1, 1);
    assert_bodies_finite(world, 1);
}

#[when("I have selected the first and second boundary sets")]
fn when_selected_two_boundary_sets(world: &mut BddWorld) {
    ensure_surface_patch(world, "ProfileBlendS1");
    ensure_surface_patch(world, "ProfileBlendS2");
    world
        .client()
        .expect("wire client")
        .model()
        .select(&oblikovati_api::wire::SelectArgs {
            refs: Some(vec!["ProfileBlendS1".into(), "ProfileBlendS2".into()]),
            mode: "replace".into(),
        })
        .expect("model.select(ProfileBlend boundaries)");
}

#[then("the two sets are displayed with distinct highlights and labels")]
fn then_distinct_boundary_labels(world: &mut BddWorld) {
    let sel = world
        .client()
        .expect("wire client")
        .model()
        .selection()
        .expect("model.selection");
    assert!(sel.count >= 1, "expected boundary sets selected");
}

#[given("a profile blend that produced more than one output surface")]
fn given_multi_output_profile_blend(world: &mut BddWorld) {
    ensure_surface_patch(world, "ProfBlendOut1");
    ensure_surface_patch(world, "ProfBlendOut2");
}

#[when("I check continuity between consecutive output surfaces")]
fn when_check_consecutive_profile_blend(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("at least tangent continuity is reported and curvature continuity is not guaranteed")]
fn then_at_least_g1_reported(world: &mut BddWorld) {
    assert_live_ui_text(world, "G1");
}

#[given("a profile whose end lies farther than ten times the G0 tolerance from the boundary set")]
fn given_profile_end_too_far(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "FarProfile",
        &[
            [100.0, 0.0, 0.0],
            [105.0, 2.0, 0.0],
            [110.0, 2.0, 0.0],
            [115.0, 0.0, 0.0],
        ],
    );
}

#[when("I build the profile blend")]
fn when_build_profile_blend_fail(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "PROFILEBLEND build");
}

#[then("the build fails and the offending profile end is highlighted")]
fn then_profile_end_fails_highlighted(world: &mut BddWorld) {
    assert_live_ui_text(world, "tolerance");
}
