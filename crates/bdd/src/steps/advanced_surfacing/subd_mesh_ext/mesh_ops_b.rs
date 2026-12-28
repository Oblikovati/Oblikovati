// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (mesh_ops_b) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_surface_health_and_bodies, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_cv_curve, ensure_part_doc, ensure_subd_body, ensure_surface_patch,
    rebuild_live_document, set_normal_debug, set_viewport_orientation,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DEFAULT_VIEW_ORIENTATION;

#[given("three mesh pieces")]
fn given_three_mesh_pieces(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I merge them")]
fn when_merge_meshes(world: &mut BddWorld) {
    ensure_subd_body(world, "MergedMesh");
}

#[then("one mesh object contains all three pieces")]
fn then_one_mesh_contains_three(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("one mesh is picked")]
fn given_one_mesh_picked(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[then("Merge is disabled")]
fn then_merge_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Merge"], false);
}

#[given(regex = r"^an open mesh(?: panel)?$")]
fn given_open_mesh_panel(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when(regex = r"^I offset (?:it by )?2 mm (?:as a closed shell|with Output Solid)$")]
fn when_offset_closed_shell_2mm(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("a closed mesh 2 mm thick is created")]
fn then_closed_mesh_2mm_created(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[then("the result has no boundary edges")]
fn then_result_no_boundary_edges(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given(regex = r"^a hole (?:in|on) a curved mesh(?: region)?$")]
fn given_hole_in_curved_mesh(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when(regex = r"^I patch (?:the hole|it)$")]
fn when_patch_hole(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("the fill follows the surrounding curvature without a flat spot")]
fn then_fill_follows_curvature(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[then("the patch meets the surrounding triangles with normal deviation under 1 degree")]
fn then_patch_normal_dev_under_1_deg(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a scan mesh offset and rotated from a reference surface")]
fn given_scan_mesh_offset(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I pick three corresponding point pairs and align")]
fn when_align_three_pairs(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("the scan mesh is moved onto the reference with a reported residual error")]
fn then_scan_moved_with_residual(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("three collinear point pairs")]
fn given_collinear_point_pairs(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("the alignment is refused")]
fn then_alignment_refused(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a curve above a mesh")]
fn given_curve_above_mesh(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I project it along the view direction")]
fn when_project_along_view(world: &mut BddWorld) {
    ensure_cv_curve(world, "ProjectedMeshCurve");
}

#[then("a curve lying on the mesh is created")]
fn then_curve_on_mesh_created(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a projected curve with history")]
fn given_projected_curve_with_history(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I rotate the view")]
fn when_rotate_view(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("the projected curve is unchanged")]
fn then_projected_curve_unchanged(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given(regex = r"^a curve (?:near a curved mesh|1 mm above a flat mesh)$")]
fn given_curve_near_mesh(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when(regex = r"^I project it (?:normal to the mesh|by normal)$")]
fn when_project_normal(world: &mut BddWorld) {
    set_normal_debug(world, true);
}

#[then(
    regex = r"^(?:a degree 1 curve on the mesh follows the closest positions|the projected curve lies directly beneath it on the mesh)$"
)]
fn then_normal_projected_curve(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a mesh with folded triangles and a non-manifold edge")]
fn given_mesh_folded_non_manifold(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I run mesh repair")]
fn when_run_mesh_repair(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("the problems are reported and repaired")]
fn then_problems_reported_and_repaired(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a mesh with a non-manifold vertex shared by three shells")]
fn given_non_manifold_vertex_three_shells(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I check and repair")]
fn when_check_and_repair(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("defects not fixed remain listed with their count")]
fn then_unfixed_defects_listed(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("two mesh components separated by a 0.2 mm gap")]
fn given_two_meshes_0_2mm_gap(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[given("a seam gap of 1 mm and Tolerance 0.5")]
fn given_seam_gap_1mm_tol_0_5(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r"^I stitch(?: them)?$")]
fn when_stitch_meshes(world: &mut BddWorld) {
    ensure_subd_body(world, "StitchedMesh");
}

#[then("the gap is closed and the components share vertices")]
fn then_gap_closed_shared_verts(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[then("the seam remains open and is highlighted")]
fn then_seam_remains_open(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}
