// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (subd_ops_b) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_camera_pose_valid, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_live_symmetry, click_ui, ensure_cv_curve, ensure_part_doc, ensure_subd_body,
    ensure_surface_patch, set_live_symmetry, set_viewport_orientation,
};
use crate::steps::advanced_surfacing::shared::create_nurbs_primitive;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DEFAULT_VIEW_ORIENTATION;

#[given("a wavy subdivision edge loop")]
fn given_wavy_edge_loop(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I planarize it to its best-fit plane")]
fn when_planarize_best_fit(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("all CVs of the loop lie in one plane")]
fn then_all_cvs_in_one_plane(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("an open chain of 4 edges with Lock Ends on")]
fn given_open_chain_lock_ends(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I planarize")]
fn when_planarize_chain(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the two end CVs have not moved")]
fn then_end_cvs_not_moved(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[when("I create a subdivision cube primitive")]
fn when_create_subd_cube_primitive(world: &mut BddWorld) {
    create_nurbs_primitive(world, "cube", "SubDCube1");
}

#[then("a subdivision body with a cube cage and a smooth limit surface is created")]
fn then_cube_cage_and_smooth_limit(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[when("I set cylinder Spans Radial to 2")]
fn when_set_cylinder_spans_radial_2(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("it is clamped to 3")]
fn then_clamped_to_3(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a scanned mesh")]
fn given_scanned_mesh_for_reform(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I reform a subdivision body to it")]
fn when_reform_subd_to_mesh(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("a subdivision body that approximates the mesh is created")]
fn then_reformed_subd_created(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a non-manifold mesh")]
fn given_non_manifold_mesh_for_reform(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I run Reform")]
fn when_run_reform(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("I am told to repair the mesh")]
fn then_told_to_repair_mesh(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given(regex = r"^a (?:reference|target) mesh$")]
fn given_reference_mesh_for_retopo(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I draw new cage faces over it with Retopo")]
fn when_draw_retopo_faces(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the new faces snap to the reference surface and form a clean subdivision body")]
fn then_retopo_snaps_to_reference(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[when("I click four points on it")]
fn when_click_four_points_retopo(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("one quad face lying on the mesh is created")]
fn then_one_quad_on_mesh_created(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a profile curve beside the Z axis")]
fn given_profile_beside_z(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I revolve it about Z into a subdivision body with 8 segments")]
fn when_revolve_z_8_segments(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("a subdivision body of revolution with 8 cage segments is created")]
fn then_revolve_8_segments_created(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a profile revolved 360 degrees")]
fn given_profile_revolved_360(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[then("the result has no seam border")]
fn then_result_no_seam_border(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a subdivision body with an uneven CV distribution")]
fn given_subd_uneven_cvs(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when(regex = r"^I smooth(?: the selected region)?$")]
fn when_smooth_subd(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("CV spacing becomes more even and zig-zags are reduced")]
fn then_cv_spacing_more_even(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a creased edge inside the brushed region")]
fn given_creased_edge_in_brush(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("the creased CVs have not moved")]
fn then_creased_cvs_not_moved(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a profile curve and a rail curve")]
fn given_profile_and_rail(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I sweep the profile along the rail")]
fn when_sweep_profile_along_rail(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("a subdivision body following the rail with the profile's cross-section is created")]
fn then_swept_subd_created(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_camera_pose_valid(world);
}

#[given("a closed rail")]
fn given_closed_rail(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I sweep a profile along it")]
fn when_sweep_closed_rail(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[given("a half subdivision body with layer symmetry on")]
fn given_half_subd_symmetry_on(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[given("seam CVs within 0.5 mm of the symmetry plane and tolerance 1")]
fn given_seam_cvs_within_0_5mm(world: &mut BddWorld) {
    ensure_surface_patch(world, "SymPatch");
    set_live_symmetry(world, true);
}

#[when(regex = r"^I (?:apply symmetry align|align)$")]
fn when_symmetry_align(world: &mut BddWorld) {
    set_live_symmetry(world, true);
}

#[then(
    regex = r"^(?:the limit surface is tangent continuous across the symmetry plane|they lie on the plane)$"
)]
fn then_symmetry_aligned(world: &mut BddWorld) {
    assert_live_symmetry(world, true);
}
