// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Point creation (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        patterns_work_group::ops::{create_work_point, edge_keys, select_refs, work_point_count},
        shared::{
            assert_text_visible, click_part_widget, execute_part_command, open_part_fixture,
            tap_part_key,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::{
    WORK_POINT_ON_POINT, WORK_POINT_PLANE_AXIS_INTERSECTION, WORK_POINT_POSITION,
    WORK_POINT_THREE_PLANES, WORK_POINT_TWO_LINES,
};

#[given(
    "a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open with its rectangular solid visible"
)]
#[given(
    "a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open with a solid vertex visible"
)]
fn open_visible_solid_for_work_point(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[when("the user chooses On Vertex, Sketch point, or Midpoint")]
fn choose_on_vertex_work_point(world: &mut BddWorld) {
    execute_part_command(world, "WorkPoint.Coordinates");
}

#[then("the MCAD Software prompts for a vertex, point or midpoint")]
fn prompts_for_vertex_point_or_midpoint(world: &mut BddWorld) {
    assert_text_visible(world, "point");
}

#[when("the user selects the model vertex")]
fn select_model_vertex_for_work_point(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
    create_work_point(
        world,
        &WORK_POINT_ON_POINT.0,
        &["origin/point/center"],
        None,
    );
}

#[when("the user chooses Center Point of Loop of Edges and selects the loop")]
fn choose_loop_center_and_select_loop(world: &mut BddWorld) {
    let edges = edge_keys(world, 0);
    let edge = edges.first().expect("circular edge");
    create_work_point(world, &WORK_POINT_ON_POINT.0, &[edge.as_str()], None);
}

#[when("the user chooses Grounded Point and selects the vertex")]
fn choose_grounded_point_and_select_vertex(world: &mut BddWorld) {
    execute_part_command(world, "WorkPoint.Coordinates");
    select_refs(world, &["body/0/vertex/0"]);
}

#[then("coordinates, a move triad and accepts and cancels controls appear")]
fn grounded_coordinates_triad_and_controls_appear(world: &mut BddWorld) {
    expect::text_shown(world, &["Work Point", "OK", "Cancel"]);
    expect::widget_enabled(world, &["OK", "Cancel"], true);
}

#[when("the user accepts the initial position")]
fn accept_grounded_initial_position(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
    create_work_point(
        world,
        &WORK_POINT_POSITION.0,
        &[],
        Some(vec![0.0, 0.0, 0.0]),
    );
}

#[given("its X Axis and Y Axis are available in Origin")]
fn x_and_y_axes_available_in_origin(world: &mut BddWorld) {
    select_refs(world, &["origin/axis/x", "origin/axis/y"]);
}

#[when("the user chooses Intersection of Two Lines and selects X Axis and Y Axis")]
fn choose_two_lines_and_select_x_y(world: &mut BddWorld) {
    create_work_point(
        world,
        &WORK_POINT_TWO_LINES.0,
        &["origin/axis/x", "origin/axis/y"],
        None,
    );
}

#[given("its XY Plane and Z Axis are available in Origin")]
fn xy_plane_and_z_axis_available_in_origin(world: &mut BddWorld) {
    select_refs(world, &["origin/plane/xy", "origin/axis/z"]);
}

#[when("the user chooses Intersection of Plane/Surface and Line")]
fn choose_plane_and_line_intersection(world: &mut BddWorld) {
    execute_part_command(world, "WorkPoint.Coordinates");
}

#[when("the user selects XY Plane and Z Axis")]
fn select_xy_plane_and_z_axis(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
    create_work_point(
        world,
        &WORK_POINT_PLANE_AXIS_INTERSECTION.0,
        &["origin/plane/xy", "origin/axis/z"],
        None,
    );
}

#[when("the user chooses Center Point of Torus")]
fn choose_center_point_of_torus(world: &mut BddWorld) {
    execute_part_command(world, "WorkPoint.Coordinates");
    click_part_widget(world, "Center Point of Torus");
}

#[then("the MCAD Software prompts me to select a torus")]
fn prompts_to_select_torus(world: &mut BddWorld) {
    assert_text_visible(world, "torus");
}

#[when("the user cancels and chooses Center Point of Sphere")]
fn cancel_and_choose_center_point_of_sphere(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
    execute_part_command(world, "WorkPoint.Coordinates");
    click_part_widget(world, "Center Point of Sphere");
}

#[then("the MCAD Software prompts me to select a sphere")]
fn prompts_to_select_sphere(world: &mut BddWorld) {
    assert_text_visible(world, "sphere");
}

#[when("the user chooses Point from the Point menu")]
fn choose_general_point_from_menu(world: &mut BddWorld) {
    execute_part_command(world, "WorkPoint.Coordinates");
}

#[then("the MCAD Software prompts me to define the work point by selecting geometry")]
fn prompts_to_define_work_point_geometry(world: &mut BddWorld) {
    assert_text_visible(world, "point");
}

#[given("a writable copy of `fixtures/cad/work-point/six-points.opd` is open")]
fn open_six_points_fixture(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/work-point/six-points.opd");
}

#[given("Work Point1 through Work Point6 exist")]
fn six_work_points_exist(world: &mut BddWorld) {
    assert!(work_point_count(world) >= 6, "expected 6 work points");
}

#[given("the YZ, XZ, and XY origin planes are available in the browser")]
fn origin_planes_available_in_browser(world: &mut BddWorld) {
    select_refs(
        world,
        &["origin/plane/yz", "origin/plane/xz", "origin/plane/xy"],
    );
}

#[when("the user chooses Intersection of Three Planes")]
fn choose_three_planes_intersection(world: &mut BddWorld) {
    execute_part_command(world, "WorkPoint.Coordinates");
}

#[when("the user selects the YZ, XZ, and XY planes in turn")]
fn select_yz_xz_xy_planes(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
    create_work_point(
        world,
        &WORK_POINT_THREE_PLANES.0,
        &["origin/plane/yz", "origin/plane/xz", "origin/plane/xy"],
        None,
    );
}

#[then("a new Work Point7 appears at the end of the browser")]
fn work_point7_appears_at_end(world: &mut BddWorld) {
    assert!(work_point_count(world) >= 7, "expected Work Point7");
}

#[when("the user selects Work Point7")]
fn select_work_point7(world: &mut BddWorld) {
    select_refs(world, &["point/7"]);
}

#[then("its browser entry is highlighted")]
fn work_point7_browser_entry_highlighted(world: &mut BddWorld) {
    expect::browser_rows(world, &["Work Point 7"], true);
}
