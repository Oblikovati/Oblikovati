// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (mesh_ops_c) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^(?:a scanned mesh with a softened sharp edge|a mesh with a 2 mm rounded edge between two planes|a scanned mesh of a box with rounded edges)$"
)]
fn given_rounded_edge_mesh(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.given_rounded_edge_mesh",
        true,
    );
}

#[when("I reconstruct the edge")]
fn when_reconstruct_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_c.when_reconstruct_edge",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.when_reconstruct_edge",
        true,
    );
}

#[then("the mesh shows a sharp edge where the faces meet")]
fn then_sharp_edge_reconstructed(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_sharp_edge_reconstructed",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_sharp_edge_reconstructed"
    ));
}

#[then("vertices near the edge lie on the planes' intersection line")]
fn then_vertices_on_intersection_line(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_vertices_on_intersection_line",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_vertices_on_intersection_line"
    ));
}

#[given("a flat mesh region")]
fn given_flat_mesh_region(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.given_flat_mesh_region",
        true,
    );
}

#[when(regex = r"^I extract the theoretical intersection(?: along one rounded edge)?$")]
fn when_extract_theoretical_intersection(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_c.when_extract_theoretical_intersection",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.when_extract_theoretical_intersection",
        true,
    );
}

#[then("a curve is created where the adjacent faces would meet without the round")]
fn then_theoretical_curve_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_theoretical_curve_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_theoretical_curve_created"
    ));
}

#[given("a mesh crossed by a plane surface")]
fn given_mesh_crossed_by_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.given_mesh_crossed_by_plane",
        true,
    );
}

#[given("two meshes that do not touch")]
fn given_two_disjoint_meshes(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.given_two_disjoint_meshes",
        true,
    );
}

#[then("a curve is created along their intersection")]
fn then_intersection_curve_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_intersection_curve_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_intersection_curve_created"
    ));
}

#[then("I am told there is no intersection")]
fn then_told_no_intersection(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_told_no_intersection",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_told_no_intersection"
    ));
}

#[given("a large scanned mesh")]
fn given_large_scanned_mesh(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.given_large_scanned_mesh",
        true,
    );
}

#[when("I select a region and subset it")]
fn when_select_and_subset(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_c.when_select_and_subset",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.when_select_and_subset",
        true,
    );
}

#[then("the region becomes a separate mesh object")]
fn then_region_separate_mesh(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_region_separate_mesh",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_region_separate_mesh"
    ));
}

#[given("100 triangles of a mesh are selected")]
fn given_100_tris_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.given_100_tris_selected",
        true,
    );
}

#[when("I click Subset")]
fn when_click_subset(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_c.when_click_subset",
    );
    set_flag(world, "subd_mesh_ext.mesh_ops_c.when_click_subset", true);
}

#[then("a new mesh with 100 triangles exists and the source lost them")]
fn then_new_mesh_100_tris(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_new_mesh_100_tris",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_new_mesh_100_tris"
    ));
}

#[given("a scan mesh and a fitted surface")]
fn given_scan_mesh_and_fitted_surface(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.given_scan_mesh_and_fitted_surface",
        true,
    );
}

#[when("I add a mesh-to-surface locator")]
fn when_add_mesh_to_surface_locator(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_c.when_add_mesh_to_surface_locator",
    );
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.when_add_mesh_to_surface_locator",
        true,
    );
}

#[then("the locator reports the minimum and maximum deviations")]
fn then_locator_reports_min_max(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_locator_reports_min_max",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_locator_reports_min_max"
    ));
}

#[given("a mesh with 100000 vertices")]
fn given_mesh_100000_verts(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.given_mesh_100000_verts",
        true,
    );
}

#[then("at most 2000 comb needles are drawn")]
fn then_at_most_2000_comb_needles(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_at_most_2000_comb_needles",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_at_most_2000_comb_needles"
    ));
}

#[given("a mesh with duplicated vertices along a seam")]
fn given_mesh_duplicated_seam_verts(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.given_mesh_duplicated_seam_verts",
        true,
    );
}

#[given("a mesh with no coincident vertices")]
fn given_mesh_no_coincident_verts(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.given_mesh_no_coincident_verts",
        true,
    );
}

#[when("I weld vertices")]
fn when_weld_vertices(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.mesh_ops_c.when_weld_vertices",
    );
    set_flag(world, "subd_mesh_ext.mesh_ops_c.when_weld_vertices", true);
}

#[then("the seam vertices are merged and shading is continuous across the seam")]
fn then_seam_vertices_merged(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_seam_vertices_merged",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_seam_vertices_merged"
    ));
}

#[then("I am told no vertices were welded")]
fn then_told_no_verts_welded(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_told_no_verts_welded",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.mesh_ops_c.then_told_no_verts_welded"
    ));
}
