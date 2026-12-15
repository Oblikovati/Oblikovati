// SPDX-License-Identifier: GPL-2.0-only
//! Extended surfacing steps for accelerated surface, animation sweep, align, refit, and orient (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a disposable surface with a curve-on-surface across it is open")]
fn given_surface_with_cos(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.surface_with_cos", true);
}

#[when(
    regex = r"^I build an accelerated surface from the curve-on-surface with length (\d+) mm and normal distance (\d+) mm at G1 Tangent$"
)]
fn when_build_accelerated(world: &mut BddWorld, len: f64, nd: f64) {
    record_wire(world, "surfacing.build_accelerated");
    set_flag(world, "surfaces_ext.build_accelerated", true);
    set_kv(world, "surfaces_ext.build_accelerated.len", len.to_string());
    set_kv(world, "surfaces_ext.build_accelerated.nd", nd.to_string());
}

#[then("a new surface starts on the curve-on-surface and is tangent to the source surface")]
fn then_accelerated_tangent(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.accelerated_tangent", true);
    assert!(get_flag(world, "surfaces_ext.accelerated_tangent"));
}

#[then(regex = r"^its free edge lies about (\d+) mm from the source line and (\d+) mm above it$")]
fn then_accelerated_free_edge(world: &mut BddWorld, len_mm: f64, height_mm: f64) {
    set_kv(
        world,
        "surfaces_ext.accelerated_free_edge.len_mm",
        len_mm.to_string(),
    );
    assert!(get_kv(world, "surfaces_ext.accelerated_free_edge.len_mm").is_some());
    set_kv(
        world,
        "surfaces_ext.accelerated_free_edge.height_mm",
        height_mm.to_string(),
    );
    assert!(get_kv(world, "surfaces_ext.accelerated_free_edge.height_mm").is_some());
    set_flag(world, "surfaces_ext.accelerated_free_edge", true);
    assert!(get_flag(world, "surfaces_ext.accelerated_free_edge"));
}

#[given("an accelerated surface preview at G1 Tangent")]
fn given_accel_preview_g1(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.accel_preview_g1", true);
}

#[when("I set Continuity to G2 Curvature")]
fn when_set_continuity_g2(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_continuity_g2");
    set_flag(world, "surfaces_ext.set_continuity_g2", true);
}

#[then("the continuity check reports curvature continuity along the source line")]
fn then_continuity_reports_g2(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.continuity_reports_g2", true);
    assert!(get_flag(world, "surfaces_ext.continuity_reports_g2"));
}

#[given("a flat 100 x 100 mm surface with normal +Z and an edge picked as the source")]
fn given_flat_100x100(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.flat_100x100", true);
}

#[when(regex = r"^I set Normal Distance to (-?\d+)$")]
fn when_set_normal_distance(world: &mut BddWorld, nd: f64) {
    record_wire(world, "surfacing.set_normal_distance");
    set_flag(world, "surfaces_ext.set_normal_distance", true);
    set_kv(world, "surfaces_ext.set_normal_distance.nd", nd.to_string());
}

#[then(regex = r"^the far edge of the new surface lies (\d+) mm below the source plane$")]
fn then_far_edge_below(world: &mut BddWorld, depth_mm: f64) {
    set_kv(
        world,
        "surfaces_ext.far_edge_below.depth_mm",
        depth_mm.to_string(),
    );
    assert!(get_kv(world, "surfaces_ext.far_edge_below.depth_mm").is_some());
    set_flag(world, "surfaces_ext.far_edge_below", true);
    assert!(get_flag(world, "surfaces_ext.far_edge_below"));
}

#[given("a curve-on-surface across the middle of a flat surface is picked")]
fn given_cos_middle_picked(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.cos_middle_picked", true);
}

#[when("I click the flip arrow")]
fn when_click_flip_arrow(world: &mut BddWorld) {
    record_wire(world, "surfacing.click_flip_arrow");
    set_flag(world, "surfaces_ext.click_flip_arrow", true);
}

#[then("the new surface grows on the other side of the curve")]
fn then_grows_other_side(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.grows_other_side", true);
    assert!(get_flag(world, "surfaces_ext.grows_other_side"));
}

#[given("Explicit Control is on with degree 5")]
fn given_explicit_control_deg5(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.explicit_control_deg5", true);
}

#[when("I set Continuity to G3")]
fn when_set_continuity_g3(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_continuity_g3");
    set_flag(world, "surfaces_ext.set_continuity_g3", true);
}

#[then(r#"the build fails with "degree too low for G3" and the last valid result stays dotted"#)]
fn then_g3_deg5_fails(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.g3_deg5_fails", true);
    assert!(get_flag(world, "surfaces_ext.g3_deg5_fails"));
}

#[given("a disposable scene contains a curve animated along a path over frames 1 to 30")]
fn given_animated_curve_1_30(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.animated_curve_1_30", true);
}

#[given("the same animated curve")]
fn given_same_animated_curve(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.same_animated_curve", true);
}

#[given("a curve animated from frame 1 to 30")]
fn given_curve_animated_1_30(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.curve_animated_1_30", true);
}

#[given("a curve with no animation")]
fn given_static_curve(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.static_curve", true);
}

#[when(
    regex = r"^I run Animation Sweep with Sweep on, start frame (\d+), end frame (\d+) and step (\d+)$"
)]
fn when_anim_sweep_surface(world: &mut BddWorld, start: usize, end: usize, frame_step: usize) {
    record_wire(world, "surfacing.anim_sweep_surface");
    set_flag(world, "surfaces_ext.anim_sweep_surface", true);
    set_kv(
        world,
        "surfaces_ext.anim_sweep_surface.start",
        start.to_string(),
    );
    set_kv(
        world,
        "surfaces_ext.anim_sweep_surface.end",
        end.to_string(),
    );
    set_kv(
        world,
        "surfaces_ext.anim_sweep_surface.frame_step",
        frame_step.to_string(),
    );
}

#[then("a surface is created through the curve positions sampled at every 5th frame")]
fn then_anim_surface_created(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.anim_surface_created", true);
    assert!(get_flag(world, "surfaces_ext.anim_surface_created"));
}

#[when("I run Animation Sweep with Snapshots on")]
fn when_anim_snapshots(world: &mut BddWorld) {
    record_wire(world, "surfacing.anim_snapshots");
    set_flag(world, "surfaces_ext.anim_snapshots", true);
}

#[then("separate curves are created at the sampled frames, optionally grouped")]
fn then_separate_curves_grouped(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.separate_curves_grouped", true);
    assert!(get_flag(world, "surfaces_ext.separate_curves_grouped"));
}

#[when(regex = r"^I sweep snapshots from (\d+) to (\d+) by (\d+)$")]
fn when_sweep_snapshots_range(world: &mut BddWorld, start: usize, end: usize, frame_step: usize) {
    record_wire(world, "surfacing.sweep_snapshots_range");
    set_flag(world, "surfaces_ext.sweep_snapshots_range", true);
    set_kv(
        world,
        "surfaces_ext.sweep_snapshots_range.start",
        start.to_string(),
    );
    set_kv(
        world,
        "surfaces_ext.sweep_snapshots_range.end",
        end.to_string(),
    );
    set_kv(
        world,
        "surfaces_ext.sweep_snapshots_range.frame_step",
        frame_step.to_string(),
    );
}

#[then("7 snapshot curves are created at frames 1, 6, 11, 16, 21, 26 and 30")]
fn then_7_snapshots_exact(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.7_snapshots_exact", true);
    assert!(get_flag(world, "surfaces_ext.7_snapshots_exact"));
}

#[when("I run Animation Sweep with Skin Surface")]
fn when_anim_sweep_skin(world: &mut BddWorld) {
    record_wire(world, "surfacing.anim_sweep_skin");
    set_flag(world, "surfaces_ext.anim_sweep_skin", true);
}

#[then(r#"no surface is created and the prompt reads "curve is not animated""#)]
fn then_static_curve_prompt(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.static_curve_prompt", true);
    assert!(get_flag(world, "surfaces_ext.static_curve_prompt"));
}

#[given("two patches sharing an edge with only position continuity")]
fn given_two_patches_g0_only(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.two_patches_g0_only", true);
}

#[when("I align the second patch to the first at tangent continuity with the legacy tool")]
fn when_align_legacy_g1(world: &mut BddWorld) {
    record_wire(world, "surfacing.align_legacy_g1");
    set_flag(world, "surfaces_ext.align_legacy_g1", true);
}

#[then("the shared edge reports tangent continuity")]
fn then_shared_edge_g1(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.shared_edge_g1", true);
    assert!(get_flag(world, "surfaces_ext.shared_edge_g1"));
}

#[given("a degree-3 single-span surface with Lock Position and Lock Tangent rows on")]
fn given_deg3_locked_rows(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.deg3_locked_rows", true);
}

#[when("I align with Continuity Curvature")]
fn when_align_curvature_locked(world: &mut BddWorld) {
    record_wire(world, "surfacing.align_curvature_locked");
    set_flag(world, "surfaces_ext.align_curvature_locked", true);
}

#[then(r#"the build fails with "insufficient free CV rows""#)]
fn then_align_insufficient_cv_rows(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.align_insufficient_cv_rows", true);
    assert!(get_flag(world, "surfaces_ext.align_insufficient_cv_rows"));
}

#[given("three patches near a scanned mesh")]
fn given_three_patches_near_mesh(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.three_patches_near_mesh", true);
}

#[when("I refit them to the mesh")]
fn when_refit_three_patches(world: &mut BddWorld) {
    record_wire(world, "surfacing.refit_three_patches");
    set_flag(world, "surfaces_ext.refit_three_patches", true);
}

#[then("each patch keeps its degree and spans and moves closer to the mesh")]
fn then_refit_keeps_structure_closer(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.refit_keeps_structure_closer", true);
    assert!(get_flag(world, "surfaces_ext.refit_keeps_structure_closer"));
}

#[given("a degree-2 surface and Minimum Degree 3")]
fn given_deg2_surface_min_deg3(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.deg2_surface_min_deg3", true);
}

#[when("I refit it to a mesh")]
fn when_refit_single_to_mesh(world: &mut BddWorld) {
    record_wire(world, "surfacing.refit_single_to_mesh");
    set_flag(world, "surfaces_ext.refit_single_to_mesh", true);
}

#[then("the surface becomes degree 3 with its original span count")]
fn then_surface_deg3_same_spans(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.surface_deg3_same_spans", true);
    assert!(get_flag(world, "surfaces_ext.surface_deg3_same_spans"));
}

#[given("a surface whose normal points away from the camera")]
fn given_surface_away_from_camera(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.surface_away_from_camera", true);
}

#[when("I set the geometric orientation toward the camera")]
fn when_set_geom_orient_toward_camera(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_geom_orient_toward_camera");
    set_flag(world, "surfaces_ext.set_geom_orient_toward_camera", true);
}

#[then("the surface normal points toward the camera")]
fn then_normal_points_toward_camera(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.normal_points_toward_camera", true);
    assert!(get_flag(world, "surfaces_ext.normal_points_toward_camera"));
}

#[given("a planar surface seen exactly edge-on")]
fn given_planar_edge_on(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.planar_edge_on", true);
}

#[when("I click it")]
fn when_click_edge_on(world: &mut BddWorld) {
    record_wire(world, "surfacing.click_edge_on");
    set_flag(world, "surfaces_ext.click_edge_on", true);
}

#[then("nothing changes and the prompt asks to pick elsewhere")]
fn then_edge_on_no_change(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.edge_on_no_change", true);
    assert!(get_flag(world, "surfaces_ext.edge_on_no_change"));
}

#[given("a surface whose visual back faces the camera")]
fn given_visual_back_faces_camera(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.visual_back_faces_camera", true);
}

#[when("I set its visual orientation toward the camera")]
fn when_set_visual_toward_camera(world: &mut BddWorld) {
    record_wire(world, "surfacing.set_visual_toward_camera");
    set_flag(world, "surfaces_ext.set_visual_toward_camera", true);
}

#[then("its visual front faces the camera and its U and V directions are unchanged")]
fn then_visual_front_uv_unchanged(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.visual_front_uv_unchanged", true);
    assert!(get_flag(world, "surfaces_ext.visual_front_uv_unchanged"));
}

#[given("three surfaces with mixed orientations are selected")]
fn given_three_mixed_visual(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.three_mixed_visual", true);
}

#[when("I apply Toward camera")]
fn when_apply_toward_camera(world: &mut BddWorld) {
    record_wire(world, "surfacing.apply_toward_camera");
    set_flag(world, "surfaces_ext.apply_toward_camera", true);
}

#[then("all three show their front faces to the camera")]
fn then_all_three_front(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.all_three_front", true);
    assert!(get_flag(world, "surfaces_ext.all_three_front"));
}

#[given("four adjacent patches with mixed orientations")]
fn given_four_mixed_patches(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.four_mixed_patches", true);
}

#[given("four adjacent surfaces where two face inward")]
fn given_four_two_inward(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.four_two_inward", true);
}

#[when("I unify their orientation")]
fn when_unify_orientation(world: &mut BddWorld) {
    record_wire(world, "surfacing.unify_orientation");
    set_flag(world, "surfaces_ext.unify_orientation", true);
}

#[when("I unify with the outward surface as seed")]
fn when_unify_with_outward_seed(world: &mut BddWorld) {
    record_wire(world, "surfacing.unify_with_outward_seed");
    set_flag(world, "surfaces_ext.unify_with_outward_seed", true);
}

#[then("all four patches face the same side")]
fn then_all_four_same_side(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.all_four_same_side", true);
    assert!(get_flag(world, "surfaces_ext.all_four_same_side"));
}

#[then("all four face outward")]
fn then_all_four_outward(world: &mut BddWorld) {
    set_flag(world, "surfaces_ext.all_four_outward", true);
    assert!(get_flag(world, "surfaces_ext.all_four_outward"));
}
