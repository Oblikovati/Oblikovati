// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Plane creation and editing (#4305, #4432).

use super::datum_check::{
    X, Z, asks_for, cross, expect_item, minus, near_corners, own_planes, pick_corners,
    plane_is_correct, straight_edge,
};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{assert_body_count_at_least, dot, top_planar_face},
            preview_view,
            shared::assert_panel_closed,
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const OFFSET: &str = "Work Plane: Offset from Plane";
const MIDPLANE: &str = "Work Plane: Midplane";
const THREE_POINTS: &str = "Work Plane: Plane through Three Points";
const PARALLEL: &str = "Work Plane: Parallel to Plane through Point";
const NORMAL: &str = "Work Plane: Normal to Axis through Point";
const ANGLE: &str = "Work Plane: Angle to Plane around Edge";
/// The offset of the scenario (cm).
const OFFSET_CM: f64 = 0.5;
/// Allowed deviation of the cosine of an angle.
const COSINE_TOL: f64 = 1.0e-9; // tol:unit_normal

/// The height of the top face of the block (cm).
fn top(world: &BddWorld) -> f64 {
    solid_pick::body_box(world, 0)[1][2]
}

#[given("the rectangular solid has a selectable planar top face")]
fn rectangular_solid_has_top_face(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Offset from Plane and selects that face")]
fn choose_offset_and_select_top_face(world: &mut BddWorld) {
    panel::open(world, "WorkPlane.Offset", OFFSET);
    let top = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &top.key);
}

#[then("a distance field and plane preview appear")]
fn distance_field_and_plane_preview_appear(world: &mut BddWorld) {
    expect::text_shown(world, &["Work Plane", "Distance"]);
    preview_view::shown_on_a_side(world);
}

#[when("the user enters 5 mm and presses Enter")]
fn enter_5_mm_and_press_enter(world: &mut BddWorld) {
    panel::enter(world, "Offset Distance", "5 mm");
    panel::accept(world, OFFSET);
    let height = top(world) + OFFSET_CM;
    expect_item(world, [0.0, 0.0, height], Z);
}

#[then("Work Plane1 appears in the model browser")]
fn work_plane_1_appears(world: &mut BddWorld) {
    expect::browser_rows(world, &["Work Plane1"], true);
    plane_is_correct(world);
}

#[given("the user creates a work plane offset 5 mm from the planar top face")]
fn create_offset_work_plane_5mm(world: &mut BddWorld) {
    choose_offset_and_select_top_face(world);
    enter_5_mm_and_press_enter(world);
    work_plane_1_appears(world);
}

#[when("the user chooses Midplane between Two Planes")]
fn choose_midplane_between_two_planes(world: &mut BddWorld) {
    panel::open(world, "WorkPlane.Midplane", MIDPLANE);
}

#[when("the user selects the work plane and the planar face")]
fn select_work_plane_and_planar_face(world: &mut BddWorld) {
    const FIELD: &str = "Two Planes or Faces";
    panel::pick_row(world, FIELD, "Work Plane1");
    panel::field_holds(world, FIELD, "1/2");
    let face = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &face.key);
    panel::field_holds(world, FIELD, "2/2");
    panel::accept(world, MIDPLANE);
    let height = top(world) + OFFSET_CM / 2.0;
    expect_item(world, [0.0, 0.0, height], Z);
}

#[then("a second work plane appears in the model browser")]
fn second_work_plane_appears(world: &mut BddWorld) {
    assert_eq!(own_planes(world).len(), 2, "work planes of the user");
    plane_is_correct(world);
}

#[given("the user chooses Offset from Plane")]
fn given_choose_offset_from_plane(world: &mut BddWorld) {
    panel::open(world, "WorkPlane.Offset", OFFSET);
}

#[given("the command is waiting for a planar face")]
fn command_waiting_for_planar_face(world: &mut BddWorld) {
    asks_for(world, OFFSET, "Select base plane and enter offset distance");
    panel::field_holds(world, "Base Plane / Face", "0/1");
}

#[then("the MCAD Software returns to the ready state without creating another plane")]
fn returns_to_ready_without_plane(world: &mut BddWorld) {
    assert_panel_closed(world, OFFSET);
    expect::status(world, &["Ready"]);
    let planes = own_planes(world);
    assert!(planes.is_empty(), "expected no work plane, got {planes:?}");
}

#[given("three non-collinear vertices on the rectangular solid are selectable")]
fn three_vertices_selectable(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Three Points and selects the three vertices")]
fn choose_three_points_and_select_vertices(world: &mut BddWorld) {
    panel::open(world, "WorkPlane.ThroughThreePoints", THREE_POINTS);
    let [a, b, c] = lower_corner(near_corners(world), world);
    pick_corners(world, "Three Points", &[a, b, c]);
    panel::accept(world, THREE_POINTS);
    expect_item(world, a, cross(minus(b, a), minus(c, a)));
}

/// Two corners of the top and one of the bottom: the plane is not parallel to an origin plane.
fn lower_corner([_, b, c]: [[f64; 3]; 3], world: &BddWorld) -> [[f64; 3]; 3] {
    let [lowest, highest] = solid_pick::body_box(world, 0);
    [[highest[0], highest[1], lowest[2]], b, c]
}

#[then("a new work plane appears in the model browser")]
fn new_work_plane_appears(world: &mut BddWorld) {
    assert_eq!(own_planes(world).len(), 1, "work planes of the user");
    plane_is_correct(world);
}

#[given("an origin plane and a vertex of the rectangular solid are selectable")]
fn origin_plane_and_vertex_selectable(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Parallel to Plane through Point")]
fn choose_parallel_to_plane_through_point(world: &mut BddWorld) {
    panel::open(world, "WorkPlane.ParallelThroughPoint", PARALLEL);
}

#[when("the user selects the origin plane and the vertex")]
fn select_origin_plane_and_vertex(world: &mut BddWorld) {
    panel::pick_row(world, "Base Plane", "XY Plane");
    let [corner, ..] = near_corners(world);
    pick_corners(world, "Through Point", &[corner]);
    panel::accept(world, PARALLEL);
    expect_item(world, corner, Z);
}

#[given("an origin axis and a vertex of the rectangular solid are selectable")]
fn origin_axis_and_vertex_selectable(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Normal to Axis through Point")]
fn choose_normal_to_axis_through_point(world: &mut BddWorld) {
    panel::open(world, "WorkPlane.NormalToAxis", NORMAL);
}

#[when("the user selects the origin axis and the vertex")]
fn select_origin_axis_and_vertex(world: &mut BddWorld) {
    panel::pick_row(world, "Line / Axis", "X Axis");
    let [corner, ..] = near_corners(world);
    pick_corners(world, "Point", &[corner]);
    panel::accept(world, NORMAL);
    expect_item(world, corner, X);
}

/// The base edge of the scenario; the two ends are at (0, 0, 0) and (-40, 0, 0) mm.
fn base_edge(world: &BddWorld) -> String {
    let key = solid_pick::edge_near(world, 0, [-2.0, 0.0, 0.0]);
    let [place, along] = straight_edge(world, &key);
    let off = cross(along, X);
    let is_base = dot(off, off) < COSINE_TOL && place[1].hypot(place[2]) < COSINE_TOL;
    assert!(
        is_base,
        "edge at {place:?} along {along:?}: expected it on the X axis"
    );
    key
}

#[given(
    "the XY origin plane and the straight base edge from (0, 0, 0) to (-40, 0, 0) mm are available"
)]
fn xy_plane_and_base_edge_available(world: &mut BddWorld) {
    let _ = base_edge(world);
}

#[when("the user chooses Angle to Plane around Edge and selects those references")]
fn choose_angle_and_select_references(world: &mut BddWorld) {
    panel::open(world, "WorkPlane.AtAngleAboutAxis", ANGLE);
    let edge = base_edge(world);
    panel::press(world, "Straight Edge", "button");
    solid_pick::click_edge(world, 0, &edge);
    panel::field_holds(world, "Straight Edge", "1/1");
    panel::pick_row(world, "Reference Plane", "XY Plane");
    panel::field_holds(world, "Reference Plane", "1/1");
}

#[then("an angle field appears with 90 degrees selected")]
fn angle_field_with_90_degrees_appears(world: &mut BddWorld) {
    expect::field_value(world, "Angle", "90 deg");
}

#[when("the user enters 45 degrees and presses Enter")]
fn enter_45_degrees_and_press_enter(world: &mut BddWorld) {
    panel::enter(world, "Angle", "45 deg");
    panel::accept(world, ANGLE);
}

#[then("a new angled work plane appears in the model browser")]
fn new_angled_work_plane_appears(world: &mut BddWorld) {
    expect::browser_rows(world, &["Work Plane1"], true);
    contains_x_at_angle(world, 45.0);
}

/// The newest plane goes through the X axis and is at `degrees` to the XY plane.
pub(super) fn contains_x_at_angle(world: &mut BddWorld, degrees: f64) {
    let plane = own_planes(world).pop().expect("a work plane of the user");
    let normal = plane.normal.clone().expect("a normal");
    let cosine = normal[2].abs();
    assert!(
        (cosine - degrees.to_radians().cos()).abs() < COSINE_TOL,
        "{plane:?}: expected {degrees} degrees to the XY plane"
    );
    expect_item(world, [0.0; 3], [0.0, normal[1], normal[2]]);
    plane_is_correct(world);
}
