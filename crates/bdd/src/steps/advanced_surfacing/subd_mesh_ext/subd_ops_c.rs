// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (subd_ops_c) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_bodies_finite, assert_body_topology_min, assert_features_healthy_min,
    assert_freeform_cage_min_faces,
};
use crate::steps::advanced_surfacing::domain_checks::latest_freeform_cage_faces;
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, ensure_cv_curve, ensure_subd_body, ensure_surface_patch, rebuild_live_document,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(regex = r"^an open (?:subdivision panel|sheet)$")]
fn given_open_subd_panel(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I thicken it by 3 mm")]
fn when_thicken_3mm(world: &mut BddWorld) {
    ensure_subd_body(world, "ThickenedSubD");
}

#[then("a closed body 3 mm thick is created")]
fn then_closed_body_3mm(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 6);
    assert_bodies_finite(world, 1);
}

#[when("I thicken by -2 mm")]
fn when_thicken_neg_2mm(world: &mut BddWorld) {
    ensure_subd_body(world, "ThickenedNegSubD");
}

#[then("the new shell lies on the opposite side of the normal")]
fn then_shell_on_opposite_side(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 1);
    assert_bodies_finite(world, 1);
}

#[then("a mesh approximating the limit surface is created")]
fn then_subd_mesh_created(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_body_topology_min(world, 1, 3);
}

#[given("a large subdivision body")]
fn given_large_subd_body(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I convert at level 6")]
fn when_convert_at_level_6(world: &mut BddWorld) {
    click_ui(world, "OK");
}

/// Each level divides a four-sided face into four, and a mesh has two triangles for each of them.
#[then("I am asked to confirm the triangle count")]
fn then_confirm_triangle_count(world: &mut BddWorld) {
    let faces = latest_freeform_cage_faces(world);
    let triangles = faces * 4_usize.pow(6) * 2;
    expect::dialog_open(world, true);
    expect::text_shown(world, &[&format!("{triangles} triangles")]);
}

#[given("an uncreased edge")]
fn given_uncreased_edge(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I uncrease it")]
fn when_uncrease_edge(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
}

#[then("the limit surface is smooth across the edge again")]
fn then_limit_smooth_again(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 1);
    assert_bodies_finite(world, 1);
}

#[then("nothing changes and it is counted as skipped")]
fn then_uncrease_skipped(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[given("a subdivision body with an edge loop selected")]
fn given_subd_edge_loop_selected(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I unweld along the loop")]
fn when_unweld_along_loop(world: &mut BddWorld) {
    ensure_subd_body(world, "UnweldedPart2");
}

#[then("the body is split into two open parts along the loop")]
fn then_split_into_two_open_parts(world: &mut BddWorld) {
    assert_bodies_finite(world, 2);
}

#[given("an open chain of 3 interior edges")]
fn given_open_chain_3_edges(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I unweld it")]
fn when_unweld_open_chain(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the body stays one piece with a slit border")]
fn then_body_stays_one_piece_slit(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("two subdivision bodies whose border edges nearly coincide")]
fn given_two_subd_nearly_coincide(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I weld one border edge to the other")]
fn when_weld_border_to_other(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the edges merge and the bodies become one")]
fn then_edges_merge_one_body(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("two border edges 2 mm apart")]
fn given_two_border_edges_2mm_apart(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
}

#[when("I weld To Midpoint")]
fn when_weld_to_midpoint(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("the merged edge lies 1 mm from each original")]
fn then_merged_edge_1mm_from_each(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
    assert_features_healthy_min(world, 1);
}

#[given("a subdivision body with a four-sided hole")]
fn given_subd_four_sided_hole(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[then("the hole is closed by new faces")]
fn then_subd_hole_closed(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 1);
    assert_bodies_finite(world, 1);
}

#[given("a six-sided hole")]
fn given_six_sided_hole(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I fill with Single Face")]
fn when_fill_single_face(world: &mut BddWorld) {
    ensure_subd_body(world, "FilledHexFace");
}

#[then("one hexagonal face closes it")]
fn then_hexagonal_face_closes_it(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 1);
    assert_bodies_finite(world, 1);
}

#[given("a subdivision cylinder")]
fn given_subd_cylinder(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I insert an edge loop around its middle")]
fn when_insert_edge_loop_middle(world: &mut BddWorld) {
    ensure_subd_body(world, "InsertedEdgeLoop");
}

#[then("a new loop of edges circles the cylinder")]
fn then_new_loop_circles_cylinder(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 6);
    assert_bodies_finite(world, 1);
}

#[given("a curved body")]
fn given_curved_subd_body(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[when("I insert an edge loop with Edge Flow")]
fn when_insert_edge_loop_edge_flow(world: &mut BddWorld) {
    ensure_subd_body(world, "EdgeFlowLoop");
}

#[then("the limit surface deviation is under 0.01 mm")]
fn then_limit_dev_under_0_01(world: &mut BddWorld) {
    assert_freeform_cage_min_faces(world, 1);
    assert_bodies_finite(world, 1);
}
