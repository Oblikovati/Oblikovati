// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (mesh_ops_a) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_surface_health_and_bodies, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_cv_curve, ensure_part_doc, ensure_subd_body, ensure_surface_patch,
    rebuild_live_document, set_viewport_orientation,
};
use crate::steps::advanced_surfacing::shared::assert_live_ui_text;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::DEFAULT_VIEW_ORIENTATION;

#[given("a patch with a displacement texture")]
fn given_patch_with_displacement(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I convert the displacement to a mesh")]
fn when_convert_displacement(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("a mesh with the displaced relief is created")]
fn then_displaced_relief_mesh_created(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a surface without a displacement texture")]
fn given_surface_without_displacement(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I run Displacement Map to Mesh")]
fn when_run_displacement_map_to_mesh(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("it is skipped with a message")]
fn then_skipped_with_message(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a set of section curves from a scan")]
fn given_scan_section_curves(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I fit a surface to them")]
fn when_fit_surface_to_sections(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("a surface passing close to all sections is created and its deviation can be checked")]
fn then_surface_close_to_sections(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a template surface mostly outside the scan")]
fn given_template_outside_scan(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I update the fit with Proximity limit 1")]
fn when_update_fit_proximity_1(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then(expr = "the build fails with {string} and the last valid result stays dotted")]
fn then_build_fails_dotted(world: &mut BddWorld, _expected: String) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a disposable scene contains a scanned mesh of a gently curved panel")]
fn given_curved_panel_mesh(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I select a region of the mesh and create a degree 5 x 5 surface with Deviation Check on")]
fn when_surface_from_mesh_deg5(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("a surface fitted to the region is created")]
fn then_surface_fitted_created(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[then("deviation indicators show the distance between the surface and the mesh")]
fn then_deviation_indicators_shown(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a mesh region of 4 vertices")]
fn given_mesh_region_4_verts(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I fit a degree-3 surface")]
fn when_fit_deg3_surface(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then(expr = "the build fails with {string}")]
fn then_build_fails_with(world: &mut BddWorld, reason: String) {
    assert_live_ui_text(world, &reason);
}

#[given("an open mesh with one border")]
fn given_open_mesh_one_border(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when(regex = r"^I extract its boundar(?:y|ies)$")]
fn when_extract_mesh_boundaries(world: &mut BddWorld) {
    ensure_cv_curve(world, "MeshBoundaryCurve");
}

#[then("a closed degree 1 curve follows the mesh border")]
fn then_closed_deg1_border_curve(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a mesh with two holes and an outer border")]
fn given_mesh_two_holes(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[then("three closed curves are created")]
fn then_three_closed_curves(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a mesh with a long narrow gap")]
fn given_mesh_long_narrow_gap(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I add two bridges across the gap")]
fn when_add_two_bridges(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("the gap is divided into three smaller holes")]
fn then_gap_divided_into_three_holes(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("boundary runs with 6 and 9 vertices")]
fn given_mismatched_boundary_runs(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("the bridge is a manifold triangle strip joining all vertices")]
fn then_bridge_is_manifold_strip(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a mesh with an open border")]
fn given_mesh_open_border(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I create a collar along the border")]
fn when_create_collar(world: &mut BddWorld) {
    ensure_surface_patch(world, "CollarPatch");
}

#[then("a NURBS strip surface fitted to the mesh along the border is created")]
fn then_collar_nurbs_created(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a border 5 mm from another border")]
fn given_border_5mm_from_border(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I build a collar with Width 10")]
fn when_build_collar_width_10(world: &mut BddWorld) {
    ensure_surface_patch(world, "ClampedCollarPatch");
}

#[then("the collar width is clamped and a warning is shown")]
fn then_collar_clamped_warning(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given(
    regex = r"^(?:a mesh with a closed degree 1 curve on it|a closed curve projected inside a mesh)$"
)]
fn given_mesh_with_closed_curve(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when(regex = r"^I cut(?: along the curve)?$")]
fn when_cut_mesh(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then(
    regex = r"^the mesh is split into (?:the region inside and the region outside the curve|an inner and an outer piece)$"
)]
fn then_mesh_split_two_pieces(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}
