// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD and mesh surfacing tools (#4304).

use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_part_doc, ensure_subd_body, ensure_surface_patch, type_ui_text,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a mesh with a small hole")]
fn given_mesh_with_small_hole(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[then("the hole is closed by new triangles")]
fn then_hole_closed_by_new_triangles(_world: &mut BddWorld) {
    expect::not_implemented("the hole is closed by new triangles");
}

#[given("holes with 100 and 200 border edges and Maximum Hole Size 150")]
fn given_holes_100_and_200_with_max_150(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I click Fill All")]
fn when_click_fill_all(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("only the 100-edge hole is filled")]
fn then_only_100_edge_hole_filled(_world: &mut BddWorld) {
    expect::not_implemented("only the 100-edge hole is filled");
}

#[given("a mesh with 1,000,000 triangles")]
fn given_mesh_with_1m_triangles(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I reduce it to 10 percent")]
fn when_reduce_to_10_percent(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("the mesh has about 100,000 triangles and its shape is preserved within tolerance")]
fn then_mesh_about_100k_and_shape_preserved(_world: &mut BddWorld) {
    expect::not_implemented(
        "the mesh has about 100,000 triangles and its shape is preserved within tolerance",
    );
}

#[when("I reduce it to 20 percent")]
fn when_reduce_to_20_percent(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("its boundary loop shape deviates less than the deviation limit")]
fn then_boundary_loop_deviates_within_limit(_world: &mut BddWorld) {
    expect::not_implemented("its boundary loop shape deviates less than the deviation limit");
}

#[given("a noisy scanned mesh region")]
fn given_noisy_scanned_mesh_region(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I smooth it with two iterations")]
fn when_smooth_two_iterations(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("the region's noise is visibly reduced")]
fn then_noise_visibly_reduced(_world: &mut BddWorld) {
    expect::not_implemented("the region's noise is visibly reduced");
}

#[given("Iterations 5")]
fn given_iterations_5(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I click Smooth twice")]
fn when_click_smooth_twice(world: &mut BddWorld) {
    ensure_surface_patch(world, "SurfacingAction");
}

#[then("10 iterations have been applied")]
fn then_10_iterations_applied(_world: &mut BddWorld) {
    expect::not_implemented("10 iterations have been applied");
}

#[given("two subdivision bodies with open border loops facing each other")]
fn given_two_subd_bodies_with_open_loops(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I bridge the two loops")]
fn when_bridge_the_two_loops(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("new faces connect the loops into one body")]
fn then_new_faces_connect_into_one_body(_world: &mut BddWorld) {
    expect::not_implemented("new faces connect the loops into one body");
}

#[given("I pick interior edges")]
fn given_pick_interior_edges(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[then("the bridge is refused")]
fn then_bridge_is_refused(_world: &mut BddWorld) {
    expect::not_implemented("the bridge is refused");
}

#[given("a subdivision plane with one face selected")]
fn given_subd_plane_with_face_selected(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I extrude the face by 10 mm")]
fn when_extrude_face_by_10_mm(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("a new box-like protrusion 10 mm high is created on that face")]
fn then_box_protrusion_10_mm_created(_world: &mut BddWorld) {
    expect::not_implemented("a new box-like protrusion 10 mm high is created on that face");
}

#[given("a picked face")]
fn given_a_picked_face(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I extrude and type 10")]
fn when_extrude_and_type_10(world: &mut BddWorld) {
    type_ui_text(world, "Surfacing");
}

#[then("the face moves 10 mm along its normal with new side faces")]
fn then_face_moves_10_mm_along_normal(_world: &mut BddWorld) {
    expect::not_implemented("the face moves 10 mm along its normal with new side faces");
}
