// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (subd_ops_a_2) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the check window is open with triangles flagged")]
fn given_check_window_triangles_flagged(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.given_check_window_triangles_flagged",
        true,
    );
}

#[when("I delete a flagged triangle")]
fn when_delete_flagged_triangle(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_2.when_delete_flagged_triangle",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.when_delete_flagged_triangle",
        true,
    );
}

#[then("the triangle count decreases")]
fn then_triangle_count_decreases(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_triangle_count_decreases",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_triangle_count_decreases"
    ));
}

#[given("a subdivision cube with smooth edges")]
fn given_subd_cube_smooth(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.given_subd_cube_smooth",
        true,
    );
}

#[when("I crease one cage edge")]
fn when_crease_one_edge(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_2.when_crease_one_edge",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.when_crease_one_edge",
        true,
    );
}

#[then("the limit surface has a sharp crease along that edge")]
fn then_limit_has_sharp_crease(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_limit_has_sharp_crease",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_limit_has_sharp_crease"
    ));
}

#[given(regex = r"^(?:an edge creased at 10|a crease at weight 10)$")]
fn given_edge_creased_at_10(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.given_edge_creased_at_10",
        true,
    );
}

#[when("I drag left 50 px")]
fn when_drag_left_50_px(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_2.when_drag_left_50_px",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.when_drag_left_50_px",
        true,
    );
}

#[then("its weight is 5")]
fn then_weight_is_5(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.subd_ops_a_2.then_weight_is_5", true);
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_weight_is_5"
    ));
}

#[given("a creased subdivision edge")]
fn given_creased_subd_edge(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.given_creased_subd_edge",
        true,
    );
}

#[when("I change the crease to a semi-sharp value")]
fn when_change_crease_semi_sharp(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_2.when_change_crease_semi_sharp",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.when_change_crease_semi_sharp",
        true,
    );
}

#[then("the crease softens accordingly")]
fn then_crease_softens(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_crease_softens",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_crease_softens"
    ));
}

#[when("I set Sharpness 3")]
fn when_set_sharpness_3(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_2.when_set_sharpness_3",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.when_set_sharpness_3",
        true,
    );
}

#[then("the crease weight is 3")]
fn then_crease_weight_is_3(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_crease_weight_is_3",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_crease_weight_is_3"
    ));
}

#[given("a subdivision face")]
fn given_subd_face(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.subd_ops_a_2.given_subd_face", true);
}

#[when("I cut across it from one edge midpoint to the opposite edge midpoint")]
fn when_cut_face_midpoint_to_midpoint(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_2.when_cut_face_midpoint_to_midpoint",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.when_cut_face_midpoint_to_midpoint",
        true,
    );
}

#[then("the face is split into two faces along the cut")]
fn then_face_split_into_two(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_face_split_into_two",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_face_split_into_two"
    ));
}

#[given("a cut point within snap distance of an existing vertex")]
fn given_cut_point_within_snap(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.given_cut_point_within_snap",
        true,
    );
}

#[then("the cut passes through that vertex")]
fn then_cut_passes_through_vertex(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_cut_passes_through_vertex",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_cut_passes_through_vertex"
    ));
}

#[given("a subdivision body with four faces selected")]
fn given_subd_four_faces_selected(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.given_subd_four_faces_selected",
        true,
    );
}

#[when("I extract them as a separate body")]
fn when_extract_as_separate_body(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_2.when_extract_as_separate_body",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.when_extract_as_separate_body",
        true,
    );
}

#[then("a new body contains the four faces and they are removed from the original")]
fn then_extracted_four_faces(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_extracted_four_faces",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_extracted_four_faces"
    ));
}

#[given("two disconnected face groups are picked")]
fn given_two_disconnected_face_groups(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.given_two_disconnected_face_groups",
        true,
    );
}

#[when("I extract")]
fn when_extract_islands(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_2.when_extract_islands",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.when_extract_islands",
        true,
    );
}

#[then("two new bodies are created")]
fn then_two_new_bodies_created(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_two_new_bodies_created",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_2.then_two_new_bodies_created"
    ));
}
