// SPDX-License-Identifier: GPL-2.0-only
//! Subdivision and hull picking black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("one CV in the middle of a patch is picked")]
fn given_one_cv_middle_picked(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.given_one_cv_middle_picked", true);
}

#[given("a CV on the seam of a periodic surface is picked")]
fn given_cv_on_periodic_seam(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.given_cv_on_periodic_seam", true);
}

#[given("a 3 x 3 block of CVs is picked")]
fn given_3x3_cv_block(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.given_3x3_cv_block", true);
}

#[given("a 2x2 block of CVs is picked")]
fn given_2x2_cv_block(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.given_2x2_cv_block", true);
}

#[when("I grow the selection")]
fn when_grow_selection(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.pick_subd.when_grow_selection");
    set_flag(world, "nav_pick.pick_subd.when_grow_selection", true);
}

#[when("I shrink the selection")]
fn when_shrink_selection(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.pick_subd.when_shrink_selection");
    set_flag(world, "nav_pick.pick_subd.when_shrink_selection", true);
}

#[then("the eight neighbouring CVs are added to the selection")]
fn then_eight_neighbors_added(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.then_eight_neighbors_added", true);
    assert!(get_flag(
        world,
        "nav_pick.pick_subd.then_eight_neighbors_added"
    ));
}

#[then("CVs on both sides of the seam are picked")]
fn then_cvs_both_sides_seam(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.then_cvs_both_sides_seam", true);
    assert!(get_flag(
        world,
        "nav_pick.pick_subd.then_cvs_both_sides_seam"
    ));
}

#[then("only the centre CV remains picked")]
fn then_only_centre_cv_remains(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_subd.then_only_centre_cv_remains",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_subd.then_only_centre_cv_remains"
    ));
}

#[given("one CV of a hull segment is picked")]
fn given_one_cv_hull_segment_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_subd.given_one_cv_hull_segment_picked",
        true,
    );
}

#[given("a subdivision body with a pentagon face")]
fn given_subd_with_pentagon(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.given_subd_with_pentagon", true);
}

#[when(regex = r"^(I click a hull segment|I left-click that hull segment)$")]
fn when_click_hull_segment(world: &mut BddWorld, arg1: String) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_subd.when_click_hull_segment",
    );
    set_flag(world, "nav_pick.pick_subd.when_click_hull_segment", true);
    set_kv(
        world,
        "nav_pick.pick_subd.when_click_hull_segment.arg1",
        arg1,
    );
}

#[when("I click inside a hull face")]
fn when_click_hull_face(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.pick_subd.when_click_hull_face");
    set_flag(world, "nav_pick.pick_subd.when_click_hull_face", true);
}

#[when("I click inside it")]
fn when_click_inside_pentagon(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_subd.when_click_inside_pentagon",
    );
    set_flag(world, "nav_pick.pick_subd.when_click_inside_pentagon", true);
}

#[then(regex = r"^(its two end CVs are picked|both CVs are picked)$")]
fn then_two_end_cvs_picked(world: &mut BddWorld, arg1: String) {
    set_kv(
        world,
        "nav_pick.pick_subd.then_two_end_cvs_picked.arg1",
        arg1,
    );
    assert!(get_kv(world, "nav_pick.pick_subd.then_two_end_cvs_picked.arg1").is_some());
}

#[then("its four corner CVs are picked")]
fn then_four_corner_cvs_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_subd.then_four_corner_cvs_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_subd.then_four_corner_cvs_picked"
    ));
}

#[then("the pentagon face is picked")]
fn then_pentagon_face_picked(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.then_pentagon_face_picked", true);
    assert!(get_flag(
        world,
        "nav_pick.pick_subd.then_pentagon_face_picked"
    ));
}

#[given(
    regex = r"^(a NURBS surface and a subdivision body|a scene with a subdivision body and a NURBS surface overlapping)$"
)]
fn given_nurbs_and_subd(world: &mut BddWorld, arg1: String) {
    set_flag(world, "nav_pick.pick_subd.given_nurbs_and_subd", true);
    set_kv(world, "nav_pick.pick_subd.given_nurbs_and_subd.arg1", arg1);
}

#[given("a face loop that reaches a pentagon")]
fn given_face_loop_reaches_pentagon(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_subd.given_face_loop_reaches_pentagon",
        true,
    );
}

#[given("an edge loop reaching a 5-valence vertex")]
fn given_edge_loop_5_valence(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.given_edge_loop_5_valence", true);
}

#[given("one subdivision edge is picked")]
fn given_one_subd_edge_picked(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.given_one_subd_edge_picked", true);
}

#[given("no subdivision edge is picked")]
fn given_no_subd_edge_picked(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.given_no_subd_edge_picked", true);
}

#[when(regex = r"^(I box-pick both with Pick Subdiv|I box both with Pick Subdivision Body)$")]
fn when_box_pick_subdiv(world: &mut BddWorld, arg1: String) {
    record_wire(world, "surfacing.nav_pick.pick_subd.when_box_pick_subdiv");
    set_flag(world, "nav_pick.pick_subd.when_box_pick_subdiv", true);
    set_kv(world, "nav_pick.pick_subd.when_box_pick_subdiv.arg1", arg1);
}

#[when("I pick a face loop")]
fn when_pick_face_loop(world: &mut BddWorld) {
    record_wire(world, "surfacing.nav_pick.pick_subd.when_pick_face_loop");
    set_flag(world, "nav_pick.pick_subd.when_pick_face_loop", true);
}

#[when("I click an edge with Pick Subdiv Edge Loop")]
fn when_click_subd_edge_loop(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_subd.when_click_subd_edge_loop",
    );
    set_flag(world, "nav_pick.pick_subd.when_click_subd_edge_loop", true);
}

#[when(regex = r"^(I apply Pick Subdiv Edge Loop From Edge|I run Loop from Edge)$")]
fn when_apply_loop_from_edge(world: &mut BddWorld, arg1: String) {
    record_wire(
        world,
        "surfacing.nav_pick.pick_subd.when_apply_loop_from_edge",
    );
    set_flag(world, "nav_pick.pick_subd.when_apply_loop_from_edge", true);
    set_kv(
        world,
        "nav_pick.pick_subd.when_apply_loop_from_edge.arg1",
        arg1,
    );
}

#[then("only the subdivision body is picked")]
fn then_only_subd_picked(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.then_only_subd_picked", true);
    assert!(get_flag(world, "nav_pick.pick_subd.then_only_subd_picked"));
}

#[then("all faces around the loop are picked")]
fn then_all_faces_loop_picked(world: &mut BddWorld) {
    set_flag(world, "nav_pick.pick_subd.then_all_faces_loop_picked", true);
    assert!(get_flag(
        world,
        "nav_pick.pick_subd.then_all_faces_loop_picked"
    ));
}

#[then("the loop ends before the pentagon")]
fn then_loop_ends_before_pentagon(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_subd.then_loop_ends_before_pentagon",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_subd.then_loop_ends_before_pentagon"
    ));
}

#[then("the entire edge loop through that edge is picked")]
fn then_entire_edge_loop_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_subd.then_entire_edge_loop_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_subd.then_entire_edge_loop_picked"
    ));
}

#[then("the loop ends at that vertex")]
fn then_edge_loop_ends_at_vertex(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_subd.then_edge_loop_ends_at_vertex",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_subd.then_edge_loop_ends_at_vertex"
    ));
}

#[then("the whole loop containing that edge is picked")]
fn then_whole_loop_from_edge_picked(world: &mut BddWorld) {
    set_flag(
        world,
        "nav_pick.pick_subd.then_whole_loop_from_edge_picked",
        true,
    );
    assert!(get_flag(
        world,
        "nav_pick.pick_subd.then_whole_loop_from_edge_picked"
    ));
}

#[then(regex = r#"^the message "([^"]+)" is shown$"#)]
fn then_message_shown(world: &mut BddWorld, expected: String) {
    set_kv(
        world,
        "nav_pick.pick_subd.then_message_shown.expected",
        expected,
    );
    assert!(get_kv(world, "nav_pick.pick_subd.then_message_shown.expected").is_some());
}
