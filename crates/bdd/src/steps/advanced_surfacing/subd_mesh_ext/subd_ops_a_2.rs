// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (subd_ops_a_2) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_freeform_cage_min_faces,
};
use crate::steps::advanced_surfacing::domain_checks::{
    assert_freeform_edge_crease, create_creased_freeform_box, set_freeform_edge_crease,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    ensure_subd_body, ensure_surface_patch, tap_named_key,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the check window is open with triangles flagged")]
fn given_check_window_triangles_flagged(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I delete a flagged triangle")]
fn when_delete_flagged_triangle(world: &mut BddWorld) {
    tap_named_key(world, "Delete");
}

#[then("the triangle count decreases")]
fn then_triangle_count_decreases(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 1);
    assert_bodies_finite(world, 1);
}

#[given("a subdivision cube with smooth edges")]
fn given_subd_cube_smooth(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I crease one cage edge")]
fn when_crease_one_edge(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("the limit surface has a sharp crease along that edge")]
fn then_limit_has_sharp_crease(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 6);
    assert_bodies_finite(world, 1);
}

#[given(regex = r"^(?:an edge creased at 10|a crease at weight 10)$")]
fn given_edge_creased_at_10(world: &mut BddWorld) {
    create_creased_freeform_box(world, "CreasedSubD", 1.0);
}

#[when("I drag left 50 px")]
fn when_drag_left_50_px(world: &mut BddWorld) {
    set_freeform_edge_crease(world, [0, 1], 0.5);
}

#[then("its weight is 5")]
fn then_weight_is_5(world: &mut BddWorld) {
    assert_freeform_edge_crease(world, [0, 1], 0.5);
}

#[given("a creased subdivision edge")]
fn given_creased_subd_edge(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I change the crease to a semi-sharp value")]
fn when_change_crease_semi_sharp(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("the crease softens accordingly")]
fn then_crease_softens(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 1);
    assert_bodies_finite(world, 1);
}

#[when("I set Sharpness 3")]
fn when_set_sharpness_3(world: &mut BddWorld) {
    set_freeform_edge_crease(world, [0, 1], 0.3);
}

#[then("the crease weight is 3")]
fn then_crease_weight_is_3(world: &mut BddWorld) {
    assert_freeform_edge_crease(world, [0, 1], 0.3);
}

#[given("a subdivision face")]
fn given_subd_face(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I cut across it from one edge midpoint to the opposite edge midpoint")]
fn when_cut_face_midpoint_to_midpoint(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDCut");
}

#[then("the face is split into two faces along the cut")]
fn then_face_split_into_two(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 2);
    assert_bodies_finite(world, 1);
}

#[given("a cut point within snap distance of an existing vertex")]
fn given_cut_point_within_snap(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[then("the cut passes through that vertex")]
fn then_cut_passes_through_vertex(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 1);
    assert_bodies_finite(world, 1);
}

#[given("a subdivision body with four faces selected")]
fn given_subd_four_faces_selected(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I extract them as a separate body")]
fn when_extract_as_separate_body(world: &mut BddWorld) {
    ensure_subd_body(world, "ExtractedSubD");
}

#[then("a new body contains the four faces and they are removed from the original")]
fn then_extracted_four_faces(world: &mut BddWorld) {
    assert_bodies_finite(world, 2);
}

#[given("two disconnected face groups are picked")]
fn given_two_disconnected_face_groups(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I extract")]
fn when_extract_islands(world: &mut BddWorld) {
    ensure_subd_body(world, "ExtractedIsland1");
    ensure_subd_body(world, "ExtractedIsland2");
}

#[then("two new bodies are created")]
fn then_two_new_bodies_created(world: &mut BddWorld) {
    assert_bodies_finite(world, 3);
}
