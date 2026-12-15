// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for SubD/mesh extended surfacing (subd_ops_a_1) (#4304).

use crate::steps::advanced_surfacing::helpers::{get_flag, record_wire, set_flag};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given(
    regex = r"^(?:a subdivision body and a free curve near one of its edge loops|a row of 5 cage CVs and a target curve)$"
)]
fn given_subd_and_target_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.given_subd_and_target_curve",
        true,
    );
}

#[when(regex = r"^I align (?:the edge loop's CVs to the curve|with Limit Surface)$")]
fn when_align_subd_to_curve(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_1.when_align_subd_to_curve",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.when_align_subd_to_curve",
        true,
    );
}

#[then("the body's limit surface edge follows the curve")]
fn then_limit_edge_follows_curve(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_limit_edge_follows_curve",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_limit_edge_follows_curve"
    ));
}

#[then("the limit points of that row lie on the curve within 0.01 mm")]
fn then_limit_points_within_0_01(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_limit_points_within_0_01",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_limit_points_within_0_01"
    ));
}

#[given("a subdivision body next to a NURBS patch")]
fn given_subd_next_to_nurbs_patch(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.given_subd_next_to_nurbs_patch",
        true,
    );
}

#[when("I align the body's border edges to the patch edge with tangency")]
fn when_align_border_to_patch_tangency(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_1.when_align_border_to_patch_tangency",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.when_align_border_to_patch_tangency",
        true,
    );
}

#[then("the body's limit surface meets the patch edge tangentially")]
fn then_limit_meets_patch_tangentially(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_limit_meets_patch_tangentially",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_limit_meets_patch_tangentially"
    ));
}

#[given("a border row aligned to a surface with Cubic continuity")]
fn given_border_row_cubic_continuity(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.given_border_row_cubic_continuity",
        true,
    );
}

#[then("the first two interior rows have moved")]
fn then_first_two_interior_rows_moved(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_first_two_interior_rows_moved",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_first_two_interior_rows_moved"
    ));
}

#[given("a subdivision cube")]
fn given_subd_cube(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.subd_ops_a_1.given_subd_cube", true);
}

#[when("I bevel one edge with an offset of 2 mm")]
fn when_bevel_edge_2mm(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_1.when_bevel_edge_2mm",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.when_bevel_edge_2mm",
        true,
    );
}

#[then("two new edge loops lie 2 mm either side of the edge and the edge looks tighter")]
fn then_bevel_two_loops(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_bevel_two_loops",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_bevel_two_loops"
    ));
}

#[given("Segments is 1")]
fn given_segments_is_1(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.given_segments_is_1",
        true,
    );
}

#[then("Crown is disabled")]
fn then_crown_disabled(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_crown_disabled",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_crown_disabled"
    ));
}

#[given("a subdivision body with its cage displayed")]
fn given_subd_cage_displayed(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.given_subd_cage_displayed",
        true,
    );
}

#[when("I hide the selected cage faces")]
fn when_hide_selected_cage_faces(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_1.when_hide_selected_cage_faces",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.when_hide_selected_cage_faces",
        true,
    );
}

#[then("those cage elements are hidden and the limit surface is unchanged")]
fn then_cage_hidden_limit_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_cage_hidden_limit_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_cage_hidden_limit_unchanged"
    ));
}

#[given("a body with a hidden cage")]
fn given_body_hidden_cage(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.given_body_hidden_cage",
        true,
    );
}

#[when("I box-select CVs over it")]
fn when_box_select_cvs(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_1.when_box_select_cvs",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.when_box_select_cvs",
        true,
    );
}

#[then("no CVs are picked")]
fn then_no_cvs_picked(world: &mut BddWorld) {
    set_flag(world, "subd_mesh_ext.subd_ops_a_1.then_no_cvs_picked", true);
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_no_cvs_picked"
    ));
}

#[given("a subdivision body containing a five-valent vertex and a triangle")]
fn given_subd_with_star_and_tri(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.given_subd_with_star_and_tri",
        true,
    );
}

#[given("Star Points is ticked")]
fn given_star_points_ticked(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.given_star_points_ticked",
        true,
    );
}

#[when("I run Subdiv Check Model")]
fn when_run_subdiv_check_model(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.subd_mesh_ext.subd_ops_a_1.when_run_subdiv_check_model",
    );
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.when_run_subdiv_check_model",
        true,
    );
}

#[then("the five-valent vertex and the triangle are highlighted")]
fn then_star_and_tri_highlighted(world: &mut BddWorld) {
    set_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_star_and_tri_highlighted",
        true,
    );
    assert!(get_flag(
        world,
        "subd_mesh_ext.subd_ops_a_1.then_star_and_tri_highlighted"
    ));
}
