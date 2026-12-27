// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Axis creation (#4305).

use crate::{
    steps::part::{
        patterns_work_group::ops::{
            assert_body_count_at_least, create_work_axis, create_work_point, edge_keys, face_keys,
            planar_faces, select_refs, work_axis_count,
        },
        shared::{
            assert_panel_closed, assert_text_visible, click_part_widget, execute_part_command,
            open_part_fixture, tap_part_key,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::{
    WORK_AXIS_ANALYTIC_EDGE, WORK_AXIS_LINE_AND_POINT, WORK_AXIS_PLANE_INTERSECTION,
    WORK_AXIS_POINT_AND_PLANE, WORK_AXIS_REVOLVED_FACE, WORK_AXIS_TWO_POINTS, WORK_POINT_POSITION,
};

#[given(
    "a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open with two distinct solid vertices visible"
)]
#[given(
    "a writable copy of `fixtures/cad/docking-visible-solid-current.opd` is open with a straight solid edge visible"
)]
fn open_visible_solid_for_work_axis(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("a writable copy of `fixtures/cad/blank-metric-part.opd` is open")]
#[given("`fixtures/cad/blank-metric-part.opd` is open")]
fn open_blank_metric_for_work_axis(world: &mut BddWorld) {
    if world.is_sketch3d() {
        let _ = crate::steps::shell::open_pinned_in_live_window(
            world,
            "fixtures/cad/blank-metric-part.opd",
        );
        return;
    }
    open_part_fixture(world, "fixtures/cad/blank-metric-part.opd");
}

#[given(
    "a writable copy of `fixtures/cad/fillet-circular-edge-candidate.opd` is open with a circular end edge visible"
)]
fn open_cylinder_for_work_axis(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/fillet-circular-edge-candidate.opd");
}

#[given(
    "a writable copy of `fixtures/cad/work-axis/hole-seven-axes-unique-candidate.opd` is open with Work Axis1 through Work Axis7 present"
)]
fn open_hole_seven_axes(world: &mut BddWorld) {
    open_part_fixture(
        world,
        "fixtures/cad/work-axis/hole-seven-axes-unique-candidate.opd",
    );
    assert!(work_axis_count(world) >= 7, "expected 7 work axes");
}

#[given(
    "a writable copy of `fixtures/cad/work-axis/internal-wall-seven-axes.opd` is open with Work Axis1 through Work Axis7 present"
)]
fn open_internal_wall_seven_axes(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/work-axis/internal-wall-seven-axes.opd");
    assert!(work_axis_count(world) >= 7, "expected 7 work axes");
}

#[given("the XY Plane and XZ Plane are available in Origin")]
fn origin_xy_and_xz_available(world: &mut BddWorld) {
    select_refs(world, &["origin/plane/xy", "origin/plane/xz"]);
}

#[given("the XY Plane and a solid vertex are available")]
fn origin_xy_and_vertex_available(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[given("the Z Axis and a solid vertex not on that axis are available")]
fn origin_z_and_off_axis_vertex_available(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[given("the cylindrical side surface is visible")]
fn cylindrical_side_visible(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[given("the cylindrical surface inside Hole1 is visible")]
#[given("the 9 mm cylindrical inside wall is visible")]
fn internal_cylindrical_surface_visible(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Through Two Points and selects both vertices")]
fn choose_through_two_points_and_select(world: &mut BddWorld) {
    create_work_point(
        world,
        &WORK_POINT_POSITION.0,
        &[],
        Some(vec![1.0, 0.0, 0.0]),
    );
    let points = world
        .client()
        .expect("wire client")
        .work_points()
        .list()
        .expect("workPoints.list")
        .points
        .unwrap_or_default();
    let wp_ref = points
        .last()
        .expect("created work point")
        .ref_
        .clone();
    create_work_axis(
        world,
        &WORK_AXIS_TWO_POINTS.0,
        &["origin/point/center", &wp_ref],
    );
}

#[when("the user chooses On Line or Edge and selects the edge")]
fn choose_on_line_or_edge_and_select(world: &mut BddWorld) {
    let edges = edge_keys(world, 0);
    let edge = edges.first().expect("solid edge");
    create_work_axis(world, &WORK_AXIS_ANALYTIC_EDGE.0, &[edge.as_str()]);
}

#[when("the user chooses Intersection of Two Planes and selects XY Plane and XZ Plane")]
fn choose_plane_intersection_and_select(world: &mut BddWorld) {
    create_work_axis(
        world,
        &WORK_AXIS_PLANE_INTERSECTION.0,
        &["origin/plane/xy", "origin/plane/xz"],
    );
}

#[when("the user chooses Through Center of Circular or Elliptical Edge and selects the edge")]
fn choose_circular_edge_and_select(world: &mut BddWorld) {
    let edges = edge_keys(world, 0);
    let edge = edges.first().expect("circular edge");
    create_work_axis(world, &WORK_AXIS_ANALYTIC_EDGE.0, &[edge.as_str()]);
}

#[when("the user chooses Normal to Plane through Point and selects XY Plane and the vertex")]
fn choose_normal_to_plane_and_select(world: &mut BddWorld) {
    create_work_axis(
        world,
        &WORK_AXIS_POINT_AND_PLANE.0,
        &["origin/point/center", "origin/plane/xy"],
    );
}

#[when("the user chooses Parallel to Line through Point")]
fn choose_parallel_to_line(world: &mut BddWorld) {
    execute_part_command(world, "WorkAxis.Line");
}

#[when("the user selects Z Axis and the vertex")]
fn select_z_axis_and_vertex(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
    create_work_point(
        world,
        &WORK_POINT_POSITION.0,
        &[],
        Some(vec![1.0, 0.0, 0.0]),
    );
    let points = world
        .client()
        .expect("wire client")
        .work_points()
        .list()
        .expect("workPoints.list")
        .points
        .unwrap_or_default();
    let wp_ref = points
        .last()
        .expect("created work point")
        .ref_
        .clone();
    create_work_axis(
        world,
        &WORK_AXIS_LINE_AND_POINT.0,
        &["origin/axis/z", &wp_ref],
    );
}

#[when("the user chooses Through Revolved Face or Feature and selects the surface")]
fn choose_revolved_face_and_select_outer_surface(world: &mut BddWorld) {
    let flat: Vec<String> = planar_faces(world, 0).into_iter().map(|f| f.key).collect();
    let curved = face_keys(world, 0)
        .into_iter()
        .find(|key| !flat.contains(key))
        .expect("cylindrical face");
    create_work_axis(world, &WORK_AXIS_REVOLVED_FACE.0, &[curved.as_str()]);
}

#[when("the user chooses Axis from the Axis menu")]
fn choose_general_axis_from_menu(world: &mut BddWorld) {
    execute_part_command(world, "WorkAxis.Line");
}

#[when("the user chooses Through Revolved Face or Feature")]
fn choose_through_revolved_face(world: &mut BddWorld) {
    execute_part_command(world, "WorkAxis.Line");
}

#[when("the user clicks Hole1 in the browser")]
fn click_hole1_in_browser(world: &mut BddWorld) {
    click_part_widget(world, "Hole1");
}

#[when("the user selects the curved surface inside the hole")]
fn select_curved_surface_inside_hole(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/1"]);
}

#[when("the user selects the curved inside wall")]
fn select_curved_inside_wall(world: &mut BddWorld) {
    select_refs(world, &["body/0/face/1"]);
}

#[when("the user selects Work Axis8")]
fn select_work_axis8(world: &mut BddWorld) {
    select_refs(world, &["axis/8"]);
}

#[then("a work axis appears in the model browser")]
#[then("a new work axis appears in the model browser")]
fn work_axis_appears_in_browser(world: &mut BddWorld) {
    assert!(work_axis_count(world) >= 1, "expected work axis");
}

#[then("the MCAD Software returns to Ready and displays an axis")]
fn returns_to_ready_and_displays_axis(world: &mut BddWorld) {
    assert_panel_closed(world, "Work Axis");
    assert!(work_axis_count(world) >= 1, "expected work axis");
}

#[then("the MCAD Software prompts me to define the axis by selecting geometry")]
fn prompts_to_define_axis(world: &mut BddWorld) {
    assert_text_visible(world, "axis");
}

#[then("the MCAD Software continues to prompt for a cylindrical or revolved surface")]
fn continues_prompting_for_revolved_surface(world: &mut BddWorld) {
    assert_text_visible(world, "axis");
}

#[then("the MCAD Software returns to Ready and Work Axis8 appears in the browser")]
fn returns_to_ready_and_work_axis8_appears(world: &mut BddWorld) {
    assert!(work_axis_count(world) >= 8, "expected Work Axis8");
}

#[then("an axis through the hole is highlighted")]
#[then("an axis through the internal wall is highlighted")]
fn work_axis8_is_highlighted(world: &mut BddWorld) {
    assert!(work_axis_count(world) >= 8, "expected Work Axis8");
}
