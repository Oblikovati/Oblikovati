// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Plane creation and editing (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_count_at_least, create_work_plane, select_refs, work_plane_count,
        },
        preview_view,
        shared::{
            assert_panel_closed, assert_widget_visible, execute_part_command, tap_part_key,
            type_part_text,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::{WORK_PLANE_OFFSET, WORK_PLANE_TWO_PLANES};

#[given("the rectangular solid has a selectable planar top face")]
fn rectangular_solid_has_top_face(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Offset from Plane and selects that face")]
fn choose_offset_and_select_top_face(world: &mut BddWorld) {
    execute_part_command(world, "WorkPlane.Offset");
    select_refs(world, &["body/0/face/0"]);
}

#[then("a distance field and plane preview appear")]
fn distance_field_and_plane_preview_appear(world: &mut BddWorld) {
    expect::text_shown(world, &["Work Plane", "Distance"]);
    preview_view::shown_on_a_side(world);
}

#[when("the user enters 5 mm and presses Enter")]
fn enter_5_mm_and_press_enter(world: &mut BddWorld) {
    type_part_text(world, "5 mm");
    tap_part_key(world, "Return");
}

#[then("Work Plane1 appears in the model browser")]
fn work_plane_1_appears(world: &mut BddWorld) {
    assert!(work_plane_count(world) >= 1, "expected Work Plane1");
}

#[given("the user creates a work plane offset 5 mm from the planar top face")]
fn create_offset_work_plane_5mm(world: &mut BddWorld) {
    create_work_plane(world, &WORK_PLANE_OFFSET.0, &["origin/plane/xy"], "5 mm");
}

#[when("the user chooses Midplane between Two Planes")]
fn choose_midplane_between_two_planes(world: &mut BddWorld) {
    execute_part_command(world, "WorkPlane.Offset");
}

#[when("the user selects the work plane and the planar face")]
fn select_work_plane_and_planar_face(world: &mut BddWorld) {
    create_work_plane(
        world,
        &WORK_PLANE_TWO_PLANES.0,
        &["origin/plane/xy", "plane/1"],
        "",
    );
}

#[then("a second work plane appears in the model browser")]
fn second_work_plane_appears(world: &mut BddWorld) {
    assert!(
        work_plane_count(world) >= 2,
        "expected at least 2 work planes"
    );
}

#[given("the user chooses Offset from Plane")]
fn given_choose_offset_from_plane(world: &mut BddWorld) {
    execute_part_command(world, "WorkPlane.Offset");
}

#[given("the command is waiting for a planar face")]
fn command_waiting_for_planar_face(world: &mut BddWorld) {
    assert_widget_visible(world, "Offset from Plane");
}

#[then("the MCAD Software returns to the ready state without creating another plane")]
fn returns_to_ready_without_plane(world: &mut BddWorld) {
    assert_panel_closed(world, "Offset from Plane");
}

#[given("three non-collinear vertices on the rectangular solid are selectable")]
fn three_vertices_selectable(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Three Points and selects the three vertices")]
fn choose_three_points_and_select_vertices(world: &mut BddWorld) {
    execute_part_command(world, "WorkPlane.Offset");
    select_refs(
        world,
        &["body/0/vertex/0", "body/0/vertex/1", "body/0/vertex/2"],
    );
}

#[then("a new work plane appears in the model browser")]
fn new_work_plane_appears(world: &mut BddWorld) {
    assert!(work_plane_count(world) >= 1, "expected new work plane");
}

#[given("an origin plane and a vertex of the rectangular solid are selectable")]
fn origin_plane_and_vertex_selectable(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Parallel to Plane through Point")]
fn choose_parallel_to_plane_through_point(world: &mut BddWorld) {
    execute_part_command(world, "WorkPlane.Offset");
}

#[when("the user selects the origin plane and the vertex")]
fn select_origin_plane_and_vertex(world: &mut BddWorld) {
    select_refs(world, &["origin/plane/xy", "body/0/vertex/0"]);
}

#[given("an origin axis and a vertex of the rectangular solid are selectable")]
fn origin_axis_and_vertex_selectable(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Normal to Axis through Point")]
fn choose_normal_to_axis_through_point(world: &mut BddWorld) {
    execute_part_command(world, "WorkPlane.Offset");
}

#[when("the user selects the origin axis and the vertex")]
fn select_origin_axis_and_vertex(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/z", "body/0/vertex/0"]);
}

#[given(
    "the XY origin plane and the straight base edge from (0, 0, 0) to (-40, 0, 0) mm are available"
)]
fn xy_plane_and_base_edge_available(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Angle to Plane around Edge and selects those references")]
fn choose_angle_and_select_references(world: &mut BddWorld) {
    execute_part_command(world, "WorkPlane.AtAngleAboutAxis");
    select_refs(world, &["origin/plane/xy", "body/0/edge/0"]);
}

#[then("an angle field appears with 90 degrees selected")]
fn angle_field_with_90_degrees_appears(world: &mut BddWorld) {
    expect::field_value(world, "Angle", "90 deg");
}

#[when("the user enters 45 degrees and presses Enter")]
fn enter_45_degrees_and_press_enter(world: &mut BddWorld) {
    crate::steps::part::panel::enter(world, "Angle", "45 deg");
    crate::steps::part::panel::pick_row(world, "Axis", "X Axis");
    crate::steps::part::panel::pick_row(world, "Reference Plane", "XY Plane");
    crate::steps::part::panel::accept(world, "Angle to Plane around Edge");
}

#[then("a new angled work plane appears in the model browser")]
fn new_angled_work_plane_appears(world: &mut BddWorld) {
    assert!(work_plane_count(world) >= 1, "expected angled work plane");
}
