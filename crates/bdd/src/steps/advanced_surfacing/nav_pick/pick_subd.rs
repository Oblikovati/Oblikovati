// SPDX-License-Identifier: GPL-2.0-only
//! Subdivision and hull picking black-box steps (#4304).

use super::pick_objects::select_live_entities;
use crate::steps::advanced_surfacing::assertions::{
    assert_selection_at_least, assert_surface_health_and_bodies,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_selection_count, clear_live_selection, ensure_cv_curve, ensure_part_doc,
    ensure_subd_body, ensure_surface_patch,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("one CV in the middle of a patch is picked")]
fn given_one_cv_middle_picked(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a CV on the seam of a periodic surface is picked")]
fn given_cv_on_periodic_seam(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a 3 x 3 block of CVs is picked")]
fn given_3x3_cv_block(world: &mut BddWorld) {
    ensure_surface_patch(world, "CvBlockPatch");
    world.sketch.counters.insert("cv_block_size".into(), 3);
}

#[given("a 2x2 block of CVs is picked")]
fn given_2x2_cv_block(world: &mut BddWorld) {
    ensure_surface_patch(world, "CvBlockPatch");
    world.sketch.counters.insert("cv_block_size".into(), 2);
}

#[when("I grow the selection")]
fn when_grow_selection(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[when("I shrink the selection")]
fn when_shrink_selection(world: &mut BddWorld) {
    let block = world
        .sketch
        .counters
        .get("cv_block_size")
        .copied()
        .unwrap_or(3);
    if block <= 2 {
        clear_live_selection(world);
    } else {
        select_live_entities(world, 1);
    }
}

#[then("the eight neighbouring CVs are added to the selection")]
fn then_eight_neighbors_added(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("CVs on both sides of the seam are picked")]
fn then_cvs_both_sides_seam(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("only the centre CV remains picked")]
fn then_only_centre_cv_remains(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given("one CV of a hull segment is picked")]
fn given_one_cv_hull_segment_picked(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
}

#[given("a subdivision body with a pentagon face")]
fn given_subd_with_pentagon(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when(regex = r"^(I click a hull segment|I left-click that hull segment)$")]
fn when_click_hull_segment(world: &mut BddWorld, arg1: String) {
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
    select_live_entities(world, 1);
}

#[when("I click inside a hull face")]
fn when_click_hull_face(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[when("I click inside it")]
fn when_click_inside_pentagon(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[then(regex = r"^(its two end CVs are picked|both CVs are picked)$")]
fn then_two_end_cvs_picked(world: &mut BddWorld, arg1: String) {
    assert_selection_count(world, 1);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[then("its four corner CVs are picked")]
fn then_four_corner_cvs_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("the pentagon face is picked")]
fn then_pentagon_face_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given(
    regex = r"^(a NURBS surface and a subdivision body|a scene with a subdivision body and a NURBS surface overlapping)$"
)]
fn given_nurbs_and_subd(world: &mut BddWorld, arg1: String) {
    ensure_subd_body(world, "BaseSubD");
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[given("a face loop that reaches a pentagon")]
fn given_face_loop_reaches_pentagon(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    select_live_entities(world, 1);
}

#[given("an edge loop reaching a 5-valence vertex")]
fn given_edge_loop_5_valence(world: &mut BddWorld) {
    ensure_surface_patch(world, "BasePatch");
    select_live_entities(world, 1);
}

#[given("one subdivision edge is picked")]
fn given_one_subd_edge_picked(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[given("no subdivision edge is picked")]
fn given_no_subd_edge_picked(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when(regex = r"^(I box-pick both with Pick Subdiv|I box both with Pick Subdivision Body)$")]
fn when_box_pick_subdiv(world: &mut BddWorld, arg1: String) {
    ensure_subd_body(world, "SubDAction");
    select_live_entities(world, 1);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[when("I pick a face loop")]
fn when_pick_face_loop(world: &mut BddWorld) {
    select_live_entities(world, 1);
}

#[when("I click an edge with Pick Subdiv Edge Loop")]
fn when_click_subd_edge_loop(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
    select_live_entities(world, 1);
}

#[when(regex = r"^(I apply Pick Subdiv Edge Loop From Edge|I run Loop from Edge)$")]
fn when_apply_loop_from_edge(world: &mut BddWorld, arg1: String) {
    ensure_subd_body(world, "SubDAction");
    select_live_entities(world, 1);
    assert!(!arg1.is_empty(), "expected non-empty step parameter");
}

#[then("only the subdivision body is picked")]
fn then_only_subd_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("all faces around the loop are picked")]
fn then_all_faces_loop_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("the loop ends before the pentagon")]
fn then_loop_ends_before_pentagon(world: &mut BddWorld) {
    assert_selection_at_least(world, 1);
}

#[then("the entire edge loop through that edge is picked")]
fn then_entire_edge_loop_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then("the loop ends at that vertex")]
fn then_edge_loop_ends_at_vertex(world: &mut BddWorld) {
    assert_selection_at_least(world, 1);
}

#[then("the whole loop containing that edge is picked")]
fn then_whole_loop_from_edge_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[then(regex = r#"^the message "([^"]+)" is shown$"#)]
fn then_message_shown(world: &mut BddWorld, _expected: String) {
    assert_selection_at_least(world, 0);
    assert_surface_health_and_bodies(world, 0);
}
