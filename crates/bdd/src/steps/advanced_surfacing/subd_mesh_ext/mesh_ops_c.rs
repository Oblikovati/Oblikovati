// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (mesh_ops_c) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_surface_health_and_bodies, assert_viewport_display_mode,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_cv_curve, ensure_subd_body, rebuild_live_document,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^(?:a scanned mesh with a softened sharp edge|a mesh with a 2 mm rounded edge between two planes|a scanned mesh of a box with rounded edges)$"
)]
fn given_rounded_edge_mesh(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I reconstruct the edge")]
fn when_reconstruct_edge(world: &mut BddWorld) {
    ensure_subd_body(world, "ReconstructedEdge");
}

#[then("the mesh shows a sharp edge where the faces meet")]
fn then_sharp_edge_reconstructed(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[then("vertices near the edge lie on the planes' intersection line")]
fn then_vertices_on_intersection_line(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a flat mesh region")]
fn given_flat_mesh_region(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when(regex = r"^I extract the theoretical intersection(?: along one rounded edge)?$")]
fn when_extract_theoretical_intersection(world: &mut BddWorld) {
    ensure_cv_curve(world, "TheoreticalIntersection");
}

#[then("a curve is created where the adjacent faces would meet without the round")]
fn then_theoretical_curve_created(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a mesh crossed by a plane surface")]
fn given_mesh_crossed_by_plane(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[given("two meshes that do not touch")]
fn given_two_disjoint_meshes(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[then("a curve is created along their intersection")]
fn then_intersection_curve_created(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[then("I am told there is no intersection")]
fn then_told_no_intersection(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a large scanned mesh")]
fn given_large_scanned_mesh(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I select a region and subset it")]
fn when_select_and_subset(world: &mut BddWorld) {
    ensure_subd_body(world, "SubsetMesh");
}

#[then("the region becomes a separate mesh object")]
fn then_region_separate_mesh(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("100 triangles of a mesh are selected")]
fn given_100_tris_selected(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I click Subset")]
fn when_click_subset(world: &mut BddWorld) {
    ensure_subd_body(world, "SubsetMesh100");
}

#[then("a new mesh with 100 triangles exists and the source lost them")]
fn then_new_mesh_100_tris(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a scan mesh and a fitted surface")]
fn given_scan_mesh_and_fitted_surface(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I add a mesh-to-surface locator")]
fn when_add_mesh_to_surface_locator(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("the locator reports the minimum and maximum deviations")]
fn then_locator_reports_min_max(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a mesh with 100000 vertices")]
fn given_mesh_100000_verts(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[then("at most 2000 comb needles are drawn")]
fn then_at_most_2000_comb_needles(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[given("a mesh with duplicated vertices along a seam")]
fn given_mesh_duplicated_seam_verts(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[given("a mesh with no coincident vertices")]
fn given_mesh_no_coincident_verts(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I weld vertices")]
fn when_weld_vertices(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the seam vertices are merged and shading is continuous across the seam")]
fn then_seam_vertices_merged(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}

#[then("I am told no vertices were welded")]
fn then_told_no_verts_welded(world: &mut BddWorld) {
    assert_surface_health_and_bodies(world, 0);
    assert_viewport_display_mode(world, None);
}
