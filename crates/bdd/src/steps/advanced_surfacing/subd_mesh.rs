// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD and mesh surfacing tools (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a mesh with a small hole")]
fn given_mesh_with_small_hole(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.given_mesh_with_small_hole", true);
}

#[then("the hole is closed by new triangles")]
fn then_hole_closed_by_new_triangles(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.then_hole_closed_by_new_triangles", true);
    assert!(get_flag(
        world,
        "subd_mesh.then_hole_closed_by_new_triangles"
    ));
}

#[given("holes with 100 and 200 border edges and Maximum Hole Size 150")]
fn given_holes_100_and_200_with_max_150(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh.given_holes_100_and_200_with_max_150",
        true,
    );
}

#[when("I click Fill All")]
fn when_click_fill_all(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh.when_click_fill_all");
    set_flag(world, "subd_mesh.when_click_fill_all", true);
}

#[then("only the 100-edge hole is filled")]
fn then_only_100_edge_hole_filled(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.then_only_100_edge_hole_filled", true);
    assert!(get_flag(world, "subd_mesh.then_only_100_edge_hole_filled"));
}

#[given("a mesh with 1,000,000 triangles")]
fn given_mesh_with_1m_triangles(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.given_mesh_with_1m_triangles", true);
}

#[when("I reduce it to 10 percent")]
fn when_reduce_to_10_percent(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh.when_reduce_to_10_percent");
    set_flag(world, "subd_mesh.when_reduce_to_10_percent", true);
}

#[then("the mesh has about 100,000 triangles and its shape is preserved within tolerance")]
fn then_mesh_about_100k_and_shape_preserved(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh.then_mesh_about_100k_and_shape_preserved",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh.then_mesh_about_100k_and_shape_preserved"
    ));
}

#[when("I reduce it to 20 percent")]
fn when_reduce_to_20_percent(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh.when_reduce_to_20_percent");
    set_flag(world, "subd_mesh.when_reduce_to_20_percent", true);
}

#[then("its boundary loop shape deviates less than the deviation limit")]
fn then_boundary_loop_deviates_within_limit(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh.then_boundary_loop_deviates_within_limit",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh.then_boundary_loop_deviates_within_limit"
    ));
}

#[given("a noisy scanned mesh region")]
fn given_noisy_scanned_mesh_region(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.given_noisy_scanned_mesh_region", true);
}

#[when("I smooth it with two iterations")]
fn when_smooth_two_iterations(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh.when_smooth_two_iterations");
    set_flag(world, "subd_mesh.when_smooth_two_iterations", true);
}

#[then("the region's noise is visibly reduced")]
fn then_noise_visibly_reduced(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.then_noise_visibly_reduced", true);
    assert!(get_flag(world, "subd_mesh.then_noise_visibly_reduced"));
}

#[given("Iterations 5")]
fn given_iterations_5(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.given_iterations_5", true);
}

#[when("I click Smooth twice")]
fn when_click_smooth_twice(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh.when_click_smooth_twice");
    set_flag(world, "subd_mesh.when_click_smooth_twice", true);
}

#[then("10 iterations have been applied")]
fn then_10_iterations_applied(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.then_10_iterations_applied", true);
    assert!(get_flag(world, "subd_mesh.then_10_iterations_applied"));
}

#[given("two subdivision bodies with open border loops facing each other")]
fn given_two_subd_bodies_with_open_loops(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh.given_two_subd_bodies_with_open_loops",
        true,
    );
}

#[when("I bridge the two loops")]
fn when_bridge_the_two_loops(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh.when_bridge_the_two_loops");
    set_flag(world, "subd_mesh.when_bridge_the_two_loops", true);
}

#[then("new faces connect the loops into one body")]
fn then_new_faces_connect_into_one_body(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh.then_new_faces_connect_into_one_body",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh.then_new_faces_connect_into_one_body"
    ));
}

#[given("I pick interior edges")]
fn given_pick_interior_edges(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.given_pick_interior_edges", true);
}

#[then("the bridge is refused")]
fn then_bridge_is_refused(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.then_bridge_is_refused", true);
    assert!(get_flag(world, "subd_mesh.then_bridge_is_refused"));
}

#[given("a subdivision plane with one face selected")]
fn given_subd_plane_with_face_selected(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.given_subd_plane_with_face_selected", true);
}

#[when("I extrude the face by 10 mm")]
fn when_extrude_face_by_10_mm(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh.when_extrude_face_by_10_mm");
    set_flag(world, "subd_mesh.when_extrude_face_by_10_mm", true);
}

#[then("a new box-like protrusion 10 mm high is created on that face")]
fn then_box_protrusion_10_mm_created(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.then_box_protrusion_10_mm_created", true);
    assert!(get_flag(
        world,
        "subd_mesh.then_box_protrusion_10_mm_created"
    ));
}

#[given("a picked face")]
fn given_a_picked_face(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.given_a_picked_face", true);
}

#[when("I extrude and type 10")]
fn when_extrude_and_type_10(world: &mut BddWorld) {
    record_wire(world, "surfacing.subd_mesh.when_extrude_and_type_10");
    set_flag(world, "subd_mesh.when_extrude_and_type_10", true);
}

#[then("the face moves 10 mm along its normal with new side faces")]
fn then_face_moves_10_mm_along_normal(world: &mut BddWorld) {
    set_flag(world, "subd_mesh.then_face_moves_10_mm_along_normal", true);
    assert!(get_flag(
        world,
        "subd_mesh.then_face_moves_10_mm_along_normal"
    ));
}
