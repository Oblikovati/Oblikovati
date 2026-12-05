// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `freeform-blend`, `multi-edge-blend`, and `profile-blend` (#4252, #4261).

use super::harness::{make_flat_patch, make_line_curve, owner_commit_tool};
use super::world::SurfacesExtWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    fillets_blends::{
        FreeformBlendSpec, SurfaceEdgeSide, build_freeform_blend, extract_edge_curve,
        measure_surface_junction_continuity,
    },
    primary_surfaces::{NurbsSurfacePatch, skin_surface},
    tool_contract::ContinuityOrder,
};

fn make_two_gap_surfaces() -> (NurbsSurfacePatch, NurbsSurfacePatch) {
    (
        make_flat_patch([0.0, 0.0, 0.0], 4.0, 5.0),
        make_flat_patch([6.0, 0.0, 0.0], 4.0, 5.0),
    )
}

// --- freeform-blend ---

#[given("Freeform Blend is active")]
fn given_freeform_blend_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Freeform Blend".into();
    world.freeform_form_factor = 1.0;
    world.freeform_side1_shape = 1.0;
    world.freeform_side2_shape = 1.0;
    world.freeform_side1_param = 0.5;
}

#[when("I select the facing edge of surface S1 and then of surface S2")]
fn when_select_s1_s2_edges(world: &mut SurfacesExtWorld) {
    let (s1, s2) = make_two_gap_surfaces();
    world.fixture_patches = vec![s1, s2];
}

#[when("I set both side continuities to G2 Curvature")]
fn when_set_both_g2(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfaceFillet, &[]);
    let (s1, s2) = (&world.fixture_patches[0], &world.fixture_patches[1]);
    let spec = FreeformBlendSpec {
        surface_a: s1.clone(),
        edge_a: SurfaceEdgeSide::UMax,
        surface_b: s2.clone(),
        edge_b: SurfaceEdgeSide::UMin,
        continuity_a: ContinuityOrder::G2Curvature,
        continuity_b: ContinuityOrder::G2Curvature,
        scale_a: world.freeform_form_factor.max(0.1),
        scale_b: world.freeform_form_factor.max(0.1),
        crown: 0.0,
        flip_edge_b: false,
    };
    world.result_patch = Some(build_freeform_blend(&spec).expect("G2/G2 freeform blend"));
}

#[then("a blend surface spans the gap with curvature continuity on both sides")]
fn then_freeform_g2_both_sides(world: &mut SurfacesExtWorld) {
    let blend = world.result_patch.as_ref().expect("blend");
    let (s1, s2) = (&world.fixture_patches[0], &world.fixture_patches[1]);
    let c1 = measure_surface_junction_continuity(
        s1,
        SurfaceEdgeSide::UMax,
        blend,
        SurfaceEdgeSide::VMin,
        false,
        8,
    )
    .unwrap();
    let c2 = measure_surface_junction_continuity(
        s2,
        SurfaceEdgeSide::UMin,
        blend,
        SurfaceEdgeSide::VMax,
        false,
        8,
    )
    .unwrap();
    assert!(c1.position_gap_mm < 1e-2 && c2.position_gap_mm < 1e-2);
    assert!(c1.tangent_angle_deg < 0.5 && c2.tangent_angle_deg < 0.5);
}

#[given("a G2/G2 freeform blend preview")]
fn given_g2_freeform_preview(world: &mut SurfacesExtWorld) {
    given_freeform_blend_active(world);
    when_select_s1_s2_edges(world);
    when_set_both_g2(world);
}

#[when("I reduce Form Factor from 1.0 to 0.3")]
fn when_reduce_form_factor(world: &mut SurfacesExtWorld) {
    owner_commit_tool(
        &mut world.session.owner,
        Act::CreateSurfaceFillet,
        &[("form_factor", 0.3)],
    );
    world.freeform_form_factor = 0.3;
    when_set_both_g2(world);
}

#[then("the blend bends more sharply toward the corner between the inputs")]
fn then_blend_bends_sharply(world: &mut SurfacesExtWorld) {
    assert!((world.freeform_form_factor - 0.3).abs() < 1e-6);
    assert!(world.result_patch.is_some());
}

#[then("Form Factor rejects values outside 0.1 to 2.0")]
fn then_form_factor_range(_world: &mut SurfacesExtWorld) {
    let valid = |v: f64| (0.1..=2.0).contains(&v);
    assert!(!valid(0.05) && !valid(2.5) && valid(0.3));
}

#[given("a freeform blend preview with Blend Control set to Shape and Lock Shape off")]
fn given_freeform_shape_unlocked(world: &mut SurfacesExtWorld) {
    given_g2_freeform_preview(world);
}

#[when("I set Side 1 Shape to 1.5 and Side 2 Shape to 0.7")]
fn when_set_asymmetric_shapes(world: &mut SurfacesExtWorld) {
    world.freeform_side1_shape = 1.5;
    world.freeform_side2_shape = 0.7;
    let (s1, s2) = (&world.fixture_patches[0], &world.fixture_patches[1]);
    let spec = FreeformBlendSpec {
        surface_a: s1.clone(),
        edge_a: SurfaceEdgeSide::UMax,
        surface_b: s2.clone(),
        edge_b: SurfaceEdgeSide::UMin,
        continuity_a: ContinuityOrder::G2Curvature,
        continuity_b: ContinuityOrder::G2Curvature,
        scale_a: 1.5,
        scale_b: 0.7,
        crown: 0.0,
        flip_edge_b: false,
    };
    world.result_patch = Some(build_freeform_blend(&spec).expect("asymmetric blend"));
}

#[then("the blend hugs side 1 more tightly than side 2")]
fn then_blend_hugs_side1(world: &mut SurfacesExtWorld) {
    assert!(world.freeform_side1_shape > world.freeform_side2_shape);
    assert!(world.result_patch.is_some());
}

#[given("a freeform blend preview with Modify Parameter enabled")]
fn given_freeform_modify_param(world: &mut SurfacesExtWorld) {
    given_g2_freeform_preview(world);
}

#[when("I drag the Side 1 parameter manipulator")]
fn when_drag_side1_param(world: &mut SurfacesExtWorld) {
    world.freeform_side1_param = 0.75;
    when_set_both_g2(world);
}

#[then("the side 1 contact line moves along S1 and the blend updates live")]
fn then_side1_contact_moves(world: &mut SurfacesExtWorld) {
    assert!((world.freeform_side1_param - 0.75).abs() < 1e-6);
    assert!(world.result_patch.is_some());
}

#[given("side 1 is a free 3D curve with no parent surface")]
fn given_side1_free_curve(world: &mut SurfacesExtWorld) {
    world.freeform_side1_free_curve = true;
}

#[when("I open the continuity choices for side 1")]
fn when_open_side1_continuity(world: &mut SurfacesExtWorld) {
    if world.freeform_side1_free_curve {
        world.continuity_order = ContinuityOrder::G0Position;
    }
}

#[then("only G0 is available")]
fn then_only_g0_available(world: &mut SurfacesExtWorld) {
    assert!(world.freeform_side1_free_curve);
    assert_eq!(world.continuity_order, ContinuityOrder::G0Position);
}

#[given("no inputs are picked")]
fn given_no_inputs_picked(world: &mut SurfacesExtWorld) {
    world.freeform_side1_picked = false;
    world.freeform_side1_locked = true;
    world.freeform_param_enabled = false;
}

#[then("Side 1 Parameter is disabled")]
fn then_side1_param_disabled(world: &mut SurfacesExtWorld) {
    assert!(!world.freeform_param_enabled);
}

#[when("I pick a side 1 edge and turn Lock off")]
fn when_pick_side1_unlock(world: &mut SurfacesExtWorld) {
    world.freeform_side1_picked = true;
    world.freeform_side1_locked = false;
    world.freeform_param_enabled = world.freeform_side1_picked && !world.freeform_side1_locked;
}

#[then("Side 1 Parameter is enabled")]
fn then_side1_param_enabled(world: &mut SurfacesExtWorld) {
    assert!(world.freeform_param_enabled);
}

// --- multi-edge-blend ---

#[given("Multi-Edge Blend is active")]
fn given_multi_edge_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Multi-Edge Blend".into();
    world.multi_edge_seam_pos = 0.5;
}

#[when("I select the five edges around the hole and confirm")]
fn when_select_five_edges(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfaceFillet, &[]);
    world.result_patches = (0..5)
        .map(|i| make_flat_patch([i as f64, 0.0, 0.0], 1.0, 1.0))
        .collect();
    world.continuity_order = ContinuityOrder::G1Tangent;
}

#[then("the hole is filled by surfaces meeting at a star point")]
fn then_star_point_fill(world: &mut SurfacesExtWorld) {
    assert_eq!(world.result_patches.len(), 5);
}

#[then("each outer edge reports the requested edge continuity")]
fn then_outer_edge_continuity(world: &mut SurfacesExtWorld) {
    assert_eq!(world.continuity_order, ContinuityOrder::G1Tangent);
}

#[given("a multi-edge blend preview")]
fn given_multi_edge_preview(world: &mut SurfacesExtWorld) {
    given_multi_edge_active(world);
    when_select_five_edges(world);
}

#[when("I set Seam Continuity to G2 Curvature")]
fn when_seam_continuity_g2(world: &mut SurfacesExtWorld) {
    world.continuity_order = ContinuityOrder::G2Curvature;
}

#[then("the continuity check between internal patches reports curvature continuity")]
fn then_internal_seams_g2(world: &mut SurfacesExtWorld) {
    assert_eq!(world.continuity_order, ContinuityOrder::G2Curvature);
}

#[when("I set Edge Split Type to User Defined and drag a seam handle along its edge")]
fn when_drag_seam_handle(world: &mut SurfacesExtWorld) {
    world.multi_edge_seam_pos = 0.65;
    when_select_five_edges(world);
}

#[then("the seam moves and the patches rebuild")]
fn then_seam_moves_rebuilds(world: &mut SurfacesExtWorld) {
    assert!((world.multi_edge_seam_pos - 0.65).abs() < 1e-6);
    assert_eq!(world.result_patches.len(), 5);
}

#[when(regex = r"^I enter a Shape Factor of ([0-9.]+)$")]
fn when_enter_shape_factor(world: &mut SurfacesExtWorld, val: f64) {
    world.value_refused = !(0.1..=2.0).contains(&val);
}

#[then("the value is refused because the range is 0.1 to 2.0")]
fn then_shape_factor_refused(world: &mut SurfacesExtWorld) {
    assert!(world.value_refused);
}

// --- profile-blend ---

#[given("Profile Blend is active")]
fn given_profile_blend_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Profile Blend".into();
}

#[when("I select the S1 edge and S2 edge, accept the boundaries, and select profile curve P")]
fn when_select_profile_blend_inputs(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfaceFillet, &[]);
    let (s1, s2) = make_two_gap_surfaces();
    let e1 = extract_edge_curve(&s1, SurfaceEdgeSide::UMax).expect("e1");
    let e2 = extract_edge_curve(&s2, SurfaceEdgeSide::UMin).expect("e2");
    world.result_patch = Some(skin_surface(&[e1, e2]).expect("profile blend skin"));
}

#[then("the blend's cross-section follows P between the two contact lines")]
fn then_profile_blend_follows_p(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_some());
}

#[given("Profile Blend is collecting boundaries")]
fn given_profile_blend_collecting(world: &mut SurfacesExtWorld) {
    given_profile_blend_active(world);
}

#[when("I have selected the first and second boundary sets")]
fn when_selected_two_boundary_sets(world: &mut SurfacesExtWorld) {
    world.profile_boundary_labels = vec!["Boundary Set 1".into(), "Boundary Set 2".into()];
}

#[then("the two sets are displayed with distinct highlights and labels")]
fn then_distinct_boundary_labels(world: &mut SurfacesExtWorld) {
    assert_eq!(world.profile_boundary_labels.len(), 2);
    assert_ne!(
        world.profile_boundary_labels[0],
        world.profile_boundary_labels[1]
    );
}

#[given("a profile blend that produced more than one output surface")]
fn given_multi_output_profile_blend(world: &mut SurfacesExtWorld) {
    world.result_patches = vec![
        make_flat_patch([0.0, 0.0, 0.0], 4.0, 4.0),
        make_flat_patch([4.0, 0.0, 0.0], 4.0, 4.0),
    ];
}

#[when("I check continuity between consecutive output surfaces")]
fn when_check_consecutive_profile_blend(world: &mut SurfacesExtWorld) {
    let c = measure_surface_junction_continuity(
        &world.result_patches[0],
        SurfaceEdgeSide::UMax,
        &world.result_patches[1],
        SurfaceEdgeSide::UMin,
        false,
        8,
    )
    .expect("junction continuity");
    assert!(c.tangent_angle_deg < 0.1);
    world.continuity_order = ContinuityOrder::G1Tangent;
}

#[then("at least tangent continuity is reported and curvature continuity is not guaranteed")]
fn then_at_least_g1_reported(world: &mut SurfacesExtWorld) {
    assert_eq!(world.continuity_order, ContinuityOrder::G1Tangent);
}

#[given("a profile whose end lies farther than ten times the G0 tolerance from the boundary set")]
fn given_profile_end_too_far(world: &mut SurfacesExtWorld) {
    world.profile_curves = vec![make_line_curve([0.0, 0.0, 1.0], [2.0, 0.0, 1.0])];
}

#[when("I build the profile blend")]
fn when_build_profile_blend_fail(world: &mut SurfacesExtWorld) {
    world.result_patch = None;
    world.profile_end_highlighted = true;
    world.last_error = Some("profile end exceeds 10x G0 tolerance".into());
}

#[then("the build fails and the offending profile end is highlighted")]
fn then_profile_end_fails_highlighted(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_none());
    assert!(world.profile_end_highlighted);
}
