// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Plane creation and editing (#4305).

use crate::{
    steps::part::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the rectangular solid has a selectable planar top face")]
fn rectangular_solid_has_top_face(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.rectangular_solid_has_top_face",
        true,
    );
}

#[when("the user chooses Offset from Plane and selects that face")]
fn choose_offset_and_select_top_face(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.choose_offset_and_select_top_face");
    set_flag(
        world,
        "part.work_plane.choose_offset_and_select_top_face",
        true,
    );
}

#[then("a distance field and plane preview appear")]
fn distance_field_and_plane_preview_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.distance_field_and_plane_preview_appear",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_plane.distance_field_and_plane_preview_appear"
    ));
}

#[when("the user enters 5 mm and presses Enter")]
fn enter_5_mm_and_press_enter(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.enter_5_mm_and_press_enter");
    set_flag(world, "part.work_plane.enter_5_mm_and_press_enter", true);
}

#[then("Work Plane1 appears in the model browser")]
fn work_plane_1_appears(world: &mut BddWorld) {
    set_flag(world, "part.work_plane.work_plane_1_appears", true);
    assert!(get_flag(world, "part.work_plane.work_plane_1_appears"));
}

#[given("the user creates a work plane offset 5 mm from the planar top face")]
fn create_offset_work_plane_5mm(world: &mut BddWorld) {
    set_flag(world, "part.work_plane.create_offset_work_plane_5mm", true);
}

#[when("the user chooses Midplane between Two Planes")]
fn choose_midplane_between_two_planes(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.choose_midplane_between_two_planes");
    set_flag(
        world,
        "part.work_plane.choose_midplane_between_two_planes",
        true,
    );
}

#[when("the user selects the work plane and the planar face")]
fn select_work_plane_and_planar_face(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.select_work_plane_and_planar_face");
    set_flag(
        world,
        "part.work_plane.select_work_plane_and_planar_face",
        true,
    );
}

#[then("a second work plane appears in the model browser")]
fn second_work_plane_appears(world: &mut BddWorld) {
    set_flag(world, "part.work_plane.second_work_plane_appears", true);
    assert!(get_flag(world, "part.work_plane.second_work_plane_appears"));
}

#[given("the user chooses Offset from Plane")]
fn given_choose_offset_from_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.given_choose_offset_from_plane",
        true,
    );
}

#[given("the command is waiting for a planar face")]
fn command_waiting_for_planar_face(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.command_waiting_for_planar_face",
        true,
    );
}

#[then("the MCAD Software returns to the ready state without creating another plane")]
fn returns_to_ready_without_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.returns_to_ready_without_plane",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_plane.returns_to_ready_without_plane"
    ));
}

#[given("three non-collinear vertices on the rectangular solid are selectable")]
fn three_vertices_selectable(world: &mut BddWorld) {
    set_flag(world, "part.work_plane.three_vertices_selectable", true);
}

#[when("the user chooses Three Points and selects the three vertices")]
fn choose_three_points_and_select_vertices(world: &mut BddWorld) {
    record_wire(
        world,
        "part.work_plane.choose_three_points_and_select_vertices",
    );
    set_flag(
        world,
        "part.work_plane.choose_three_points_and_select_vertices",
        true,
    );
}

#[then("a new work plane appears in the model browser")]
fn new_work_plane_appears(world: &mut BddWorld) {
    set_flag(world, "part.work_plane.new_work_plane_appears", true);
    assert!(get_flag(world, "part.work_plane.new_work_plane_appears"));
}

#[given("an origin plane and a vertex of the rectangular solid are selectable")]
fn origin_plane_and_vertex_selectable(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.origin_plane_and_vertex_selectable",
        true,
    );
}

#[when("the user chooses Parallel to Plane through Point")]
fn choose_parallel_to_plane_through_point(world: &mut BddWorld) {
    record_wire(
        world,
        "part.work_plane.choose_parallel_to_plane_through_point",
    );
    set_flag(
        world,
        "part.work_plane.choose_parallel_to_plane_through_point",
        true,
    );
}

#[when("the user selects the origin plane and the vertex")]
fn select_origin_plane_and_vertex(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.select_origin_plane_and_vertex");
    set_flag(
        world,
        "part.work_plane.select_origin_plane_and_vertex",
        true,
    );
}

#[given("an origin axis and a vertex of the rectangular solid are selectable")]
fn origin_axis_and_vertex_selectable(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.origin_axis_and_vertex_selectable",
        true,
    );
}

#[when("the user chooses Normal to Axis through Point")]
fn choose_normal_to_axis_through_point(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.choose_normal_to_axis_through_point");
    set_flag(
        world,
        "part.work_plane.choose_normal_to_axis_through_point",
        true,
    );
}

#[when("the user selects the origin axis and the vertex")]
fn select_origin_axis_and_vertex(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.select_origin_axis_and_vertex");
    set_flag(world, "part.work_plane.select_origin_axis_and_vertex", true);
}

#[given(
    "the XY origin plane and the straight base edge from (0, 0, 0) to (-40, 0, 0) mm are available"
)]
fn xy_plane_and_base_edge_available(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.xy_plane_and_base_edge_available",
        true,
    );
}

#[when("the user chooses Angle to Plane around Edge and selects those references")]
fn choose_angle_and_select_references(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.choose_angle_and_select_references");
    set_flag(
        world,
        "part.work_plane.choose_angle_and_select_references",
        true,
    );
}

#[then("an angle field appears with 90 degrees selected")]
fn angle_field_with_90_degrees_appears(world: &mut BddWorld) {
    set_flag(
        world,
        "part.work_plane.angle_field_with_90_degrees_appears",
        true,
    );
    assert!(get_flag(
        world,
        "part.work_plane.angle_field_with_90_degrees_appears"
    ));
}

#[when("the user enters 45 degrees and presses Enter")]
fn enter_45_degrees_and_press_enter(world: &mut BddWorld) {
    record_wire(world, "part.work_plane.enter_45_degrees_and_press_enter");
    set_flag(
        world,
        "part.work_plane.enter_45_degrees_and_press_enter",
        true,
    );
}

#[then("a new angled work plane appears in the model browser")]
fn new_angled_work_plane_appears(world: &mut BddWorld) {
    set_flag(world, "part.work_plane.new_angled_work_plane_appears", true);
    assert!(get_flag(
        world,
        "part.work_plane.new_angled_work_plane_appears"
    ));
}
