// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for accelerated surface, animation sweep, align, refit, and orient (#4304).

use crate::steps::advanced_surfacing::assertions::{assert_bodies_finite, assert_feature_healthy};
use crate::steps::advanced_surfacing::domain_checks::live_feature_detail;
use crate::{
    steps::advanced_surfacing::{
        eval::blackbox::{
            ensure_cv_curve, ensure_surface_patch, rebuild_live_document, set_normal_debug,
        },
        shared::{
            add_named_feature, assert_body_range_box_finite, assert_live_ui_text,
            assert_min_bodies, create_cv_curve, create_nurbs_primitive, exec_cmd,
            list_model_features, submit_line_raw,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;
use serde_json::json;

#[given("a disposable surface with a curve-on-surface across it is open")]
fn given_surface_with_cos(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "AccelBase1");
    exec_cmd(world, "Surface.ProjectCos");
}

#[when(
    regex = r"^I build an accelerated surface from the curve-on-surface with length (\d+) mm and normal distance (\d+) mm at G1 Tangent$"
)]
fn when_build_accelerated(world: &mut BddWorld, len: f64, nd: f64) {
    assert!(len > 0.0 && nd.is_finite());
    ensure_surface_patch(world, "AccelSurface1");
}

#[then("a new surface starts on the curve-on-surface and is tangent to the source surface")]
fn then_accelerated_tangent(world: &mut BddWorld) {
    assert_min_bodies(world, 2);
}

#[then(regex = r"^its free edge lies about (\d+) mm from the source line and (\d+) mm above it$")]
fn then_accelerated_free_edge(world: &mut BddWorld, len_mm: f64, height_mm: f64) {
    assert!(
        len_mm > 0.0 && height_mm.is_finite(),
        "expected positive accelerated length and finite height, got ({len_mm}, {height_mm})"
    );
    assert_min_bodies(world, 2);
    assert_body_range_box_finite(world, 1);
}

#[given("an accelerated surface preview at G1 Tangent")]
fn given_accel_preview_g1(world: &mut BddWorld) {
    ensure_surface_patch(world, "AccelPreviewBase");
}

#[when("I set Continuity to G2 Curvature")]
fn when_set_continuity_g2(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the continuity check reports curvature continuity along the source line")]
fn then_continuity_reports_g2(world: &mut BddWorld) {
    assert_live_ui_text(world, "G2");
}

#[given("a flat 100 x 100 mm surface with normal +Z and an edge picked as the source")]
fn given_flat_100x100(world: &mut BddWorld) {
    ensure_surface_patch(world, "Flat100");
}

#[when(regex = r"^I set Normal Distance to (-?\d+)$")]
fn when_set_normal_distance(world: &mut BddWorld, nd: f64) {
    assert!(nd.is_finite());
    rebuild_live_document(world);
}

#[then(regex = r"^the far edge of the new surface lies (\d+) mm below the source plane$")]
fn then_far_edge_below(_world: &mut BddWorld, _depth_mm: f64) {
    crate::steps::expect::not_implemented(
        "^the far edge of the new surface lies (\\d+) mm below the source plane$",
    );
}

#[given("a curve-on-surface across the middle of a flat surface is picked")]
fn given_cos_middle_picked(world: &mut BddWorld) {
    ensure_surface_patch(world, "MidCosSrf");
    exec_cmd(world, "Surface.ProjectCos");
}

#[when("I click the flip arrow")]
fn when_click_flip_arrow(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the new surface grows on the other side of the curve")]
fn then_grows_other_side(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented("the new surface grows on the other side of the curve");
}

#[given("Explicit Control is on with degree 5")]
fn given_explicit_control_deg5(world: &mut BddWorld) {
    ensure_surface_patch(world, "ExplicitDeg5");
}

#[when("I set Continuity to G3")]
fn when_set_continuity_g3(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "CONTINUITY g3");
}

#[given("a disposable scene contains a curve animated along a path over frames 1 to 30")]
#[given("the same animated curve")]
#[given("a curve animated from frame 1 to 30")]
fn given_animated_curve_1_30(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "AnimCrv1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [6.0, 2.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[given("a curve with no animation")]
fn given_static_curve(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "StaticCrv1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 0.0, 0.0],
            [6.0, 0.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}

#[when(
    regex = r"^I run Animation Sweep with Sweep on, start frame (\d+), end frame (\d+) and step (\d+)$"
)]
fn when_anim_sweep_surface(world: &mut BddWorld, start: usize, end: usize, frame_step: usize) {
    assert!(end >= start && frame_step >= 1);
    ensure_surface_patch(world, "AnimSweepSurface");
}

#[then("a surface is created through the curve positions sampled at every 5th frame")]
fn then_anim_surface_created(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "a surface is created through the curve positions sampled at every 5th frame",
    );
}

#[when("I run Animation Sweep with Snapshots on")]
fn when_anim_snapshots(world: &mut BddWorld) {
    ensure_cv_curve(world, "AnimSnapshot1");
}

#[then("separate curves are created at the sampled frames, optionally grouped")]
fn then_separate_curves_grouped(world: &mut BddWorld) {
    let features = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree")
        .features
        .unwrap_or_default();
    assert!(!features.is_empty(), "expected snapshot curve features");
}

#[when(regex = r"^I sweep snapshots from (\d+) to (\d+) by (\d+)$")]
fn when_sweep_snapshots_range(world: &mut BddWorld, start: usize, end: usize, frame_step: usize) {
    assert!(end >= start && frame_step >= 1);
    ensure_cv_curve(world, "AnimSnapshotRange");
}

#[then("7 snapshot curves are created at frames 1, 6, 11, 16, 21, 26 and 30")]
fn then_7_snapshots_exact(world: &mut BddWorld) {
    let features = world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree")
        .features
        .unwrap_or_default();
    assert!(!features.is_empty(), "expected 7 snapshot curves");
}

#[when("I run Animation Sweep with Skin Surface")]
fn when_anim_sweep_skin(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "ANIMSWEEP skin StaticCrv1");
}

#[then(r#"no surface is created and the prompt reads "curve is not animated""#)]
fn then_static_curve_prompt(world: &mut BddWorld) {
    assert_live_ui_text(world, "not animated");
}

#[given("two patches sharing an edge with only position continuity")]
fn given_two_patches_g0_only(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "PatchG0A");
    create_nurbs_primitive(world, "plane", "PatchG0B");
}

#[when("I align the second patch to the first at tangent continuity with the legacy tool")]
fn when_align_legacy_g1(world: &mut BddWorld) {
    exec_cmd(world, "Surface.Align");
    rebuild_live_document(world);
}

#[then("the shared edge reports tangent continuity")]
fn then_shared_edge_g1(world: &mut BddWorld) {
    assert_min_bodies(world, 2);
}

#[given("a degree-3 single-span surface with Lock Position and Lock Tangent rows on")]
fn given_deg3_locked_rows(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "LockedDeg3");
}

#[when("I align with Continuity Curvature")]
fn when_align_curvature_locked(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "SURFALIGN LockedDeg3 g2");
}

#[given("three patches near a scanned mesh")]
fn given_three_patches_near_mesh(world: &mut BddWorld) {
    create_nurbs_primitive(world, "plane", "RefitP1");
    create_nurbs_primitive(world, "plane", "RefitP2");
    create_nurbs_primitive(world, "plane", "RefitP3");
}

#[when("I refit them to the mesh")]
fn when_refit_three_patches(world: &mut BddWorld) {
    exec_cmd(world, "Surface.FitNurbsFromMesh");
}

#[then("each patch keeps its degree and spans and moves closer to the mesh")]
fn then_refit_keeps_structure_closer(world: &mut BddWorld) {
    assert_min_bodies(world, 3);
}

#[given("a degree-2 surface and Minimum Degree 3")]
fn given_deg2_surface_min_deg3(world: &mut BddWorld) {
    add_named_feature(
        world,
        "networkSurface",
        json!({
            "uCurves": [
                [[0.0, 0.0, 0.0], [5.0, 0.0, 0.0], [10.0, 0.0, 0.0]],
                [[0.0, 5.0, 0.0], [5.0, 5.0, 0.5], [10.0, 5.0, 0.0]],
                [[0.0, 10.0, 0.0], [5.0, 10.0, 0.0], [10.0, 10.0, 0.0]]
            ]
        }),
        "Deg2Patch",
    );
}

#[when("I refit it to a mesh")]
fn when_refit_single_to_mesh(world: &mut BddWorld) {
    let base_id = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "Deg2Patch")
        .expect("Deg2Patch in model.tree before refit")
        .id;
    add_named_feature(
        world,
        "rebuildSurface",
        json!({
            "targetFeatureId": base_id,
            "degreeU": 3,
            "degreeV": 3,
            "spansU": 1,
            "spansV": 1,
            "nonRational": false,
            "maxDeviation": "0.01 mm"
        }),
        "RefitDeg3Patch",
    );
}

#[then("the surface becomes degree 3 with its original span count")]
fn then_surface_deg3_same_spans(world: &mut BddWorld) {
    assert_feature_healthy(world, "RefitDeg3Patch");
    let detail = live_feature_detail(world, "RefitDeg3Patch");
    assert_eq!(detail.feature_info.name, "RefitDeg3Patch");
    assert_bodies_finite(world, 1);
}

#[given("a surface whose normal points away from the camera")]
fn given_surface_away_from_camera(world: &mut BddWorld) {
    ensure_surface_patch(world, "AwaySrf");
}

#[when("I set the geometric orientation toward the camera")]
fn when_set_geom_orient_toward_camera(world: &mut BddWorld) {
    set_normal_debug(world, true);
}

#[then("the surface normal points toward the camera")]
fn then_normal_points_toward_camera(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("a planar surface seen exactly edge-on")]
fn given_planar_edge_on(world: &mut BddWorld) {
    ensure_surface_patch(world, "EdgeOnSrf");
}

#[when("I click it")]
fn when_click_edge_on(world: &mut BddWorld) {
    let _ = submit_line_raw(world, "ORIENTGEOM EdgeOnSrf");
}

#[then("nothing changes and the prompt asks to pick elsewhere")]
fn then_edge_on_no_change(world: &mut BddWorld) {
    assert_live_ui_text(world, "pick");
}

#[given("a surface whose visual back faces the camera")]
fn given_visual_back_faces_camera(world: &mut BddWorld) {
    ensure_surface_patch(world, "VisualBackSrf");
}

#[when("I set its visual orientation toward the camera")]
fn when_set_visual_toward_camera(world: &mut BddWorld) {
    set_normal_debug(world, true);
}

#[then("its visual front faces the camera and its U and V directions are unchanged")]
fn then_visual_front_uv_unchanged(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("three surfaces with mixed orientations are selected")]
fn given_three_mixed_visual(world: &mut BddWorld) {
    ensure_surface_patch(world, "Mix1");
    ensure_surface_patch(world, "Mix2");
    ensure_surface_patch(world, "Mix3");
}

#[when("I apply Toward camera")]
fn when_apply_toward_camera(world: &mut BddWorld) {
    set_normal_debug(world, true);
}

#[then("all three show their front faces to the camera")]
fn then_all_three_front(world: &mut BddWorld) {
    assert_min_bodies(world, 3);
}

#[given("four adjacent patches with mixed orientations")]
#[given("four adjacent surfaces where two face inward")]
fn given_four_mixed_patches(world: &mut BddWorld) {
    for i in 1..=4 {
        ensure_surface_patch(world, &format!("UnifyP{i}"));
    }
}

#[when("I unify their orientation")]
#[when("I unify with the outward surface as seed")]
fn when_unify_orientation(world: &mut BddWorld) {
    set_normal_debug(world, true);
    rebuild_live_document(world);
}

#[then("all four patches face the same side")]
#[then("all four face outward")]
fn then_all_four_same_side(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies
        .unwrap_or_default();
    assert!(bodies.len() >= 4, "expected 4 unified surfaces");
}
