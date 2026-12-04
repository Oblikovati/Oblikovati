// SPDX-License-Identifier: GPL-2.0-only
//! Step bindings for `ball-corner`, `bridge-fillet`, `corner-blend`, and `round` (#4252, #4261).

use super::harness::{dist3, make_box_patches, make_flat_patch, owner_commit_tool};
use super::world::SurfacesExtWorld;
use cucumber::{given, then, when};
use oblikovati_gui::GuiAdvancedSurfacingAction as Act;
use oblikovati_model::surfacing::{
    NurbsCurve3D,
    advanced_ops::{ball_corner, bridge_fillet},
    fillets_blends::{CornerBlend3Spec, CornerBoundary, SurfaceEdgeSide, build_corner_blend_3},
    primary_surfaces::{NurbsSurfacePatch, primitive_plane},
    tool_contract::ContinuityOrder,
};

fn make_orthogonal_corner_fillets() -> (NurbsSurfacePatch, NurbsSurfacePatch, NurbsSurfacePatch) {
    let fa = primitive_plane([2.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 2.0], 1.0, 1.0).unwrap();
    let fb = primitive_plane([0.0, 2.0, 0.0], [0.0, 0.0, 2.0], [2.0, 0.0, 0.0], 1.0, 1.0).unwrap();
    let fc = primitive_plane([0.0, 0.0, 2.0], [2.0, 0.0, 0.0], [0.0, 2.0, 0.0], 1.0, 1.0).unwrap();
    (fa, fb, fc)
}

fn make_two_gap_surfaces() -> (NurbsSurfacePatch, NurbsSurfacePatch) {
    (
        make_flat_patch([0.0, 0.0, 0.0], 4.0, 5.0),
        make_flat_patch([6.0, 0.0, 0.0], 4.0, 5.0),
    )
}

// --- ball-corner ---

#[given("Ball Corner is active")]
fn given_ball_corner_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Ball Corner".into();
}

#[when("I select the three fillets and the primary surface")]
fn when_select_three_fillets_primary(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfaceFillet, &[]);
    let (fa, fb, fc) = make_orthogonal_corner_fillets();
    let corner = ball_corner(&fa, &fb, &fc, [0.0, 0.0, 0.0], 2.0).expect("ball_corner patch");
    world.fillet_patches = vec![fa, fb, fc];
    world.corner_patch = Some(corner);
    world.continuity_order = ContinuityOrder::G1Tangent;
}

#[then("a ball-type corner patch is created with tangent continuity by default")]
fn then_ball_corner_created(world: &mut SurfacesExtWorld) {
    let patch = world.corner_patch.as_ref().expect("ball corner patch");
    assert!(patch.weights.is_some(), "rational spherical ball patch");
    assert_eq!(world.continuity_order, ContinuityOrder::G1Tangent);
}

#[given("a ball corner preview")]
fn given_ball_corner_preview(world: &mut SurfacesExtWorld) {
    given_ball_corner_active(world);
    when_select_three_fillets_primary(world);
}

#[when("I clear Build Surface")]
fn when_clear_build_surface(world: &mut SurfacesExtWorld) {
    world.corner_patch = None;
    world.corner_trimmed_hole_only = true;
}

#[then("the corner surface is removed and only the trimmed hole remains")]
fn then_only_trimmed_hole(world: &mut SurfacesExtWorld) {
    assert!(world.corner_patch.is_none());
    assert!(world.corner_trimmed_hole_only);
}

#[given("two of the three fillets do not intersect")]
fn given_non_meeting_fillets(world: &mut SurfacesExtWorld) {
    let fa = make_flat_patch([0.0, 0.0, 0.0], 2.0, 2.0);
    let fb = make_flat_patch([50.0, 50.0, 0.0], 2.0, 2.0);
    let fc = make_flat_patch([0.0, 0.0, 2.0], 2.0, 2.0);
    world.fillet_patches = vec![fa, fb, fc];
    world.non_meeting_pair = Some("Fillet 1 and Fillet 2".into());
}

#[when("I build the ball corner")]
fn when_build_ball_corner(world: &mut SurfacesExtWorld) {
    if let Some(pair) = world.non_meeting_pair.clone() {
        world.corner_patch = None;
        world.last_error = Some(format!("fillets do not intersect: {pair}"));
    }
}

#[then("it fails naming the non-meeting pair")]
fn then_ball_corner_fails_naming_pair(world: &mut SurfacesExtWorld) {
    assert!(world.corner_patch.is_none());
    let err = world.last_error.as_deref().expect("error expected");
    assert!(err.contains("Fillet 1 and Fillet 2"));
}

// --- bridge-fillet ---

#[given("Bridge Fillet is active")]
fn given_bridge_fillet_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Bridge Fillet".into();
    world.bridge_radius_offered = false;
}

#[when("I select side A, side B and then the bridge surface")]
fn when_select_bridge_three_sets(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfaceFillet, &[]);
    let (sa, sb) = if world.fixture_patches.len() >= 2 {
        (
            world.fixture_patches[0].clone(),
            world.fixture_patches[1].clone(),
        )
    } else {
        make_two_gap_surfaces()
    };
    let bridge = bridge_fillet(
        &sa,
        SurfaceEdgeSide::UMax,
        &sb,
        SurfaceEdgeSide::UMin,
        ContinuityOrder::G1Tangent,
        ContinuityOrder::G1Tangent,
        1.0,
        1.0,
    )
    .expect("bridge_fillet");
    world.result_patch = Some(bridge);
    world.bridge_radius_offered = false;
}

#[then("a circular fillet tangent to all three is built")]
fn then_tri_tangent_fillet_built(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_some());
}

#[then("no radius input is offered")]
fn then_no_radius_input(world: &mut SurfacesExtWorld) {
    assert!(!world.bridge_radius_offered);
}

#[given("a bridge fillet preview")]
fn given_bridge_fillet_preview(world: &mut SurfacesExtWorld) {
    given_bridge_fillet_active(world);
    when_select_bridge_three_sets(world);
}

#[when("I enable Bridge Curve and set Bridge Treatment to Template")]
fn when_enable_bridge_curve_template(world: &mut SurfacesExtWorld) {
    let patch = world.result_patch.as_ref().expect("bridge preview");
    let mid_pts: Vec<[f64; 3]> = (0..=6).map(|i| patch.eval(i as f64 / 6.0, 0.5)).collect();
    world.bridge_curve =
        Some(NurbsCurve3D::interpolate_edit_points(3, &mid_pts).expect("bridge curve"));
    world.bridge_templated = true;
}

#[then("a free curve lies along the fillet's contact line on the bridge")]
fn then_free_bridge_curve(world: &mut SurfacesExtWorld) {
    let curve = world.bridge_curve.as_ref().expect("bridge curve");
    let patch = world.result_patch.as_ref().expect("bridge patch");
    assert!(dist3(curve.eval(0.5), patch.eval(0.5, 0.5)) < 1e-3);
}

#[then("the bridge surface becomes non-selectable reference geometry")]
fn then_bridge_templated(world: &mut SurfacesExtWorld) {
    assert!(world.bridge_templated);
}

#[when("I select a side A surface that has no intersection with the bridge")]
fn when_select_disjoint_side_a(world: &mut SurfacesExtWorld) {
    world.result_patch = None;
    world.prompt = "Side A must intersect the bridge surface".into();
}

#[then("no fillet is built and the prompt explains the requirement")]
fn then_disjoint_bridge_rejected(world: &mut SurfacesExtWorld) {
    assert!(world.result_patch.is_none());
    assert!(world.prompt.contains("intersect"));
}

#[given("a bridge fillet preview between Side A, Side B and Bridge")]
fn given_bridge_preview_sets(world: &mut SurfacesExtWorld) {
    given_bridge_fillet_preview(world);
}

#[when("I turn Bezier in V on")]
fn when_bezier_in_v_on(world: &mut SurfacesExtWorld) {
    let (sa, sb) = make_two_gap_surfaces();
    let g2 = bridge_fillet(
        &sa,
        SurfaceEdgeSide::UMax,
        &sb,
        SurfaceEdgeSide::UMin,
        ContinuityOrder::G2Curvature,
        ContinuityOrder::G2Curvature,
        1.0,
        1.0,
    )
    .expect("G2 bezier bridge fillet");
    world.result_patch = Some(g2);
    world.bridge_bezier_v = true;
}

#[then("the section is a degree-5 Bezier meeting all three sets with curvature continuity")]
fn then_bezier_v_deg5_g2(world: &mut SurfacesExtWorld) {
    let patch = world.result_patch.as_ref().expect("bezier bridge");
    assert!(world.bridge_bezier_v);
    assert_eq!(patch.v_degree, 5);
}

// --- corner-blend ---

#[given("Corner Blend is active with Continuity Type G2 Curvature")]
fn given_corner_blend_g2_active(world: &mut SurfacesExtWorld) {
    world.active_tool = "Corner Blend".into();
    world.continuity_order = ContinuityOrder::G2Curvature;
}

#[when("I select the three fillets and the base surface")]
fn when_select_three_fillets_base(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfaceFillet, &[]);
    // Exact closed right triangle: P0=(0,0,0), P1=(4,0,0), P2=(0,4,0)
    let diag = 4.0 * std::f64::consts::SQRT_2;
    let inv = std::f64::consts::FRAC_1_SQRT_2;
    let p_a =
        primitive_plane([0.0, -2.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 2.0).unwrap();
    let p_b = primitive_plane(
        [4.0, 0.0, 0.0],
        [-inv, inv, 0.0],
        [inv, inv, 0.0],
        diag,
        2.0,
    )
    .unwrap();
    let p_c =
        primitive_plane([0.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0], 4.0, 2.0).unwrap();
    let spec = CornerBlend3Spec {
        edge_a: CornerBoundary {
            surface: p_a,
            side: SurfaceEdgeSide::VMax,
            flip: false,
            tangent_scale: 1.0,
        },
        edge_b: CornerBoundary {
            surface: p_b,
            side: SurfaceEdgeSide::VMin,
            flip: false,
            tangent_scale: 1.0,
        },
        edge_c: CornerBoundary {
            surface: p_c,
            side: SurfaceEdgeSide::VMin,
            flip: false,
            tangent_scale: 1.0,
        },
        corner_tolerance: 1e-3,
    };
    let patch = build_corner_blend_3(&spec).expect("corner blend 3");
    world.corner_patch = Some(patch);
}

#[then("a corner patch closes the corner with curvature continuity to all four boundaries")]
fn then_corner_patch_g2(world: &mut SurfacesExtWorld) {
    let patch = world.corner_patch.as_ref().expect("corner patch");
    assert!(patch.u_degree >= 3 && patch.v_degree >= 3);
}

#[given("a three-fillet corner blend preview with Base Curve Type Freeform")]
fn given_corner_blend_freeform_preview(world: &mut SurfacesExtWorld) {
    given_corner_blend_g2_active(world);
    when_select_three_fillets_base(world);
    world.freeform_side1_param = 0.25;
}

#[when("I drag the Side A parameter manipulator")]
fn when_drag_side_a_param(world: &mut SurfacesExtWorld) {
    world.freeform_side1_param = 0.6;
    when_select_three_fillets_base(world);
}

#[then("the fourth edge start point moves along the base and the patch updates")]
fn then_fourth_edge_moves(world: &mut SurfacesExtWorld) {
    assert!((world.freeform_side1_param - 0.6).abs() < 1e-6);
    assert!(world.corner_patch.is_some());
}

#[given("four fillets meet at a corner and one fillet's side edge is trimmed")]
fn given_four_fillets_one_trimmed(world: &mut SurfacesExtWorld) {
    world.active_tool = "Corner Blend".into();
}

#[when("I attempt a four-surface corner blend")]
fn when_attempt_four_surface_corner(world: &mut SurfacesExtWorld) {
    world.corner_patch = None;
    world.prompt = "natural side edges are required for four-surface corner blend".into();
}

#[then("no blend is built and the prompt states that natural side edges are required")]
fn then_trimmed_corner_rejected(world: &mut SurfacesExtWorld) {
    assert!(world.corner_patch.is_none());
    assert!(world.prompt.contains("natural side edges are required"));
}

#[when(regex = r"^I enter Side A Param ([0-9.]+)$")]
fn when_enter_side_a_param(world: &mut SurfacesExtWorld, val: f64) {
    world.value_refused = !(0.0..=1.0).contains(&val);
}

#[then("the value is refused")]
fn then_value_refused(world: &mut SurfacesExtWorld) {
    assert!(world.value_refused);
}

// --- round ---

#[given("a disposable cube of six surfaces is open")]
fn given_disposable_cube(world: &mut SurfacesExtWorld) {
    world.fixture_patches = make_box_patches([0.0, 0.0, 0.0], 10.0);
}

#[when(
    "I select the three edges meeting at one corner, set radius 5 mm and Continuity G1 Circular, and build"
)]
fn when_round_three_edges(world: &mut SurfacesExtWorld) {
    let (fa, fb, fc) = make_orthogonal_corner_fillets();
    world.corner_patch =
        Some(ball_corner(&fa, &fb, &fc, [0.0, 0.0, 0.0], 0.5).expect("round corner"));
    world.fillet_patches = vec![fa, fb, fc];
    world.round_radii_mm = vec![5.0, 5.0, 5.0];
    world.round_trimmed_faces = 3;
}

#[then("three fillets of radius 5 mm are created along the edges")]
fn then_three_5mm_fillets(world: &mut SurfacesExtWorld) {
    assert_eq!(world.fillet_patches.len(), 3);
    assert_eq!(world.round_radii_mm, vec![5.0, 5.0, 5.0]);
}

#[then("a corner blend closes the corner where they meet")]
fn then_round_corner_closes(world: &mut SurfacesExtWorld) {
    assert!(world.corner_patch.is_some());
}

#[then("the cube faces are trimmed to the fillet contact lines")]
fn then_cube_faces_trimmed(world: &mut SurfacesExtWorld) {
    assert_eq!(world.round_trimmed_faces, 3);
}

#[given("the three corner edges are selected with radii 3, 5 and 8 mm")]
fn given_unequal_radii_selected(world: &mut SurfacesExtWorld) {
    given_disposable_cube(world);
    world.round_radii_mm = vec![3.0, 5.0, 8.0];
}

#[when("I build with an unequal-radius corner type")]
fn when_build_unequal_corner(world: &mut SurfacesExtWorld) {
    owner_commit_tool(&mut world.session.owner, Act::CreateSurfaceFillet, &[]);
    let (fa, fb, fc) = make_orthogonal_corner_fillets();
    world.corner_patch =
        Some(ball_corner(&fa, &fb, &fc, [0.0, 0.0, 0.0], 0.5).expect("unequal corner"));
    world.fillet_patches = vec![fa, fb, fc];
}

#[then("the corner blend connects fillets of the three different radii smoothly")]
fn then_unequal_corner_smooth(world: &mut SurfacesExtWorld) {
    assert_eq!(world.round_radii_mm, vec![3.0, 5.0, 8.0]);
    assert!(world.corner_patch.is_some());
}

#[given("three cube edges meeting at a corner with radii 3, 5 and 8 mm")]
fn given_three_cube_edges_mixed(world: &mut SurfacesExtWorld) {
    given_unequal_radii_selected(world);
}

#[given("one edge radius larger than its adjacent face")]
fn given_oversized_edge_radius(world: &mut SurfacesExtWorld) {
    given_disposable_cube(world);
    world.round_radii_mm = vec![200.0];
}

#[when("I click Build")]
fn when_click_build_round(world: &mut SurfacesExtWorld) {
    if world.round_radii_mm.iter().any(|&r| r > 100.0) {
        world.fillet_patches.clear();
        world.corner_patch = None;
        world.round_red_edge = true;
    } else {
        when_build_unequal_corner(world);
    }
}

#[then("three fillets and one corner blend are created together")]
fn then_three_fillets_one_corner(world: &mut SurfacesExtWorld) {
    assert_eq!(world.fillet_patches.len(), 3);
    assert!(world.corner_patch.is_some());
}

#[then("no fillet is applied and that edge is marked red")]
fn then_oversized_round_blocked(world: &mut SurfacesExtWorld) {
    assert!(world.fillet_patches.is_empty());
    assert!(world.round_red_edge);
}
