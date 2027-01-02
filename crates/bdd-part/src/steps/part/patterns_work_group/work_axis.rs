// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Axis creation (#4305, #4432).

use super::datum_check::{
    ORIGIN, X, Z, axis_is_correct, axis_is_highlighted, circle, cylinder_face, expect_item, minus,
    near_corners, own_axes, pick_corners, select_row, straight_edge,
};
use super::work_menu;
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{assert_body_count_at_least, edge_keys},
            shared::{assert_panel_closed, open_part_fixture},
            solid_pick,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const TITLE: &str = "Work Axis from Geometry";
const TWO_POINTS: &str = "Work Axis through Two Points";
/// The radius (cm) of the hole of 3 mm, and of the inside wall of 9 mm.
const HOLE_RADIUS: f64 = 0.15;
const WALL_RADIUS: f64 = 0.45;

fn open_panel(world: &mut BddWorld) {
    panel::open(world, "WorkAxis.FromGeometry", TITLE);
}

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
    seven_axes(world);
}

#[given(
    "a writable copy of `fixtures/cad/work-axis/internal-wall-seven-axes.opd` is open with Work Axis1 through Work Axis7 present"
)]
fn open_internal_wall_seven_axes(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/work-axis/internal-wall-seven-axes.opd");
    seven_axes(world);
}

fn seven_axes(world: &BddWorld) {
    let names: Vec<_> = own_axes(world).into_iter().map(|axis| axis.name).collect();
    let expected: Vec<_> = (1..=7).map(|number| format!("Work Axis{number}")).collect();
    assert_eq!(names, expected, "work axes of the file");
}

#[given("the XY Plane and XZ Plane are available in Origin")]
fn origin_xy_and_xz_available(world: &mut BddWorld) {
    expect::browser_rows(world, &["XY Plane", "XZ Plane"], true);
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
    panel::open(world, "WorkAxis.ThroughPoints", TWO_POINTS);
    let [_, b, c] = near_corners(world);
    pick_corners(world, "Two Points", &[b, c]);
    panel::accept(world, TWO_POINTS);
    expect_item(world, b, minus(c, b));
}

#[when("the user chooses On Line or Edge and selects the edge")]
fn choose_on_line_or_edge_and_select(world: &mut BddWorld) {
    let edge = solid_pick::edge_toward(world, 0, [1.0, 0.0, 1.0]);
    pick_edge(world, &edge);
    let [place, along] = straight_edge(world, &edge);
    expect_item(world, place, along);
}

fn pick_edge(world: &mut BddWorld, edge: &str) {
    open_panel(world);
    panel::press(world, "Edge", "button");
    solid_pick::click_edge(world, 0, edge);
    panel::field_holds(world, "Edge", "1/1");
    panel::accept(world, TITLE);
}

#[when("the user chooses Intersection of Two Planes and selects XY Plane and XZ Plane")]
fn choose_plane_intersection_and_select(world: &mut BddWorld) {
    open_panel(world);
    for (count, plane) in ["XY Plane", "XZ Plane"].into_iter().enumerate() {
        panel::pick_row(world, "Planes", plane);
        panel::field_holds(world, "Planes", &format!("{}/2", count + 1));
    }
    panel::accept(world, TITLE);
    expect_item(world, ORIGIN, X);
}

/// One of the two circular edges of the cylinder.
fn circular_edge(world: &BddWorld) -> String {
    let edges = edge_keys(world, 0).into_iter();
    let mut circles = edges.filter(|key| is_closed(world, key));
    circles.next().expect("a circular edge")
}

/// A straight edge has all its places on one line.
fn is_closed(world: &BddWorld, key: &str) -> bool {
    let places = solid_pick::edge_places(world, 0, key);
    let (u, v) = (minus(places[1], places[0]), minus(places[2], places[0]));
    let off = super::datum_check::cross(u, v);
    off.iter().any(|value| value.abs() > 1.0e-6) // tol:display
}

#[when("the user chooses Through Center of Circular or Elliptical Edge and selects the edge")]
fn choose_circular_edge_and_select(world: &mut BddWorld) {
    let edge = circular_edge(world);
    pick_edge(world, &edge);
    let [center, normal] = circle(world, &edge);
    expect_item(world, center, normal);
}

#[when("the user chooses Normal to Plane through Point and selects XY Plane and the vertex")]
fn choose_normal_to_plane_and_select(world: &mut BddWorld) {
    open_panel(world);
    panel::pick_row(world, "Planes", "XY Plane");
    accept_with_corner(world);
}

/// Select a corner of the block, and accept an axis along Z through it.
fn accept_with_corner(world: &mut BddWorld) {
    let [corner, ..] = near_corners(world);
    solid_pick::click_space(world, corner);
    panel::field_holds(world, "Points", "1/2");
    panel::accept(world, TITLE);
    expect_item(world, corner, Z);
}

#[when("the user chooses Parallel to Line through Point")]
fn choose_parallel_to_line(world: &mut BddWorld) {
    open_panel(world);
}

#[when("the user selects Z Axis and the vertex")]
fn select_z_axis_and_vertex(world: &mut BddWorld) {
    panel::pick_row(world, "Axis", "Z Axis");
    accept_with_corner(world);
    axis_is_correct(world);
}

#[when("the user chooses Through Revolved Face or Feature and selects the surface")]
fn choose_revolved_face_and_select_outer_surface(world: &mut BddWorld) {
    let [center, normal] = circle(world, &circular_edge(world));
    let [lowest, highest] = solid_pick::body_box(world, 0);
    // The box across the axis of a cylinder has the size of its diameter.
    let across = (0..3).find(|i| normal[*i].abs() < 0.5); // tol:pick
    let across = across.expect("a direction across the axis");
    choose_through_revolved_face(world);
    pick_cylinder(world, (highest[across] - lowest[across]) / 2.0);
    expect_item(world, center, normal);
    axis_is_correct(world);
}

/// Click the round face with `radius` (cm), accept, and keep its axis as the expected result.
fn pick_cylinder(world: &mut BddWorld, radius: f64) {
    let (face, [place, axis]) = cylinder_face(world, radius);
    panel::press(world, "Face", "button");
    solid_pick::click_face(world, 0, &face);
    panel::field_holds(world, "Face", "1/1");
    panel::accept(world, TITLE);
    expect_item(world, place, axis);
}

#[when("the user chooses Axis from the Axis menu")]
fn choose_general_axis_from_menu(world: &mut BddWorld) {
    work_menu::choose(world, "Axis", "Axis");
}

#[when("the user chooses Through Revolved Face or Feature")]
fn choose_through_revolved_face(world: &mut BddWorld) {
    open_panel(world);
}

#[when("the user clicks Hole1 in the browser")]
fn click_hole1_in_browser(world: &mut BddWorld) {
    panel::pick_row(world, "Face", "Hole1");
}

#[when("the user selects the curved surface inside the hole")]
fn select_curved_surface_inside_hole(world: &mut BddWorld) {
    pick_cylinder(world, HOLE_RADIUS);
}

#[when("the user selects the curved inside wall")]
fn select_curved_inside_wall(world: &mut BddWorld) {
    pick_cylinder(world, WALL_RADIUS);
}

#[when("the user selects Work Axis8")]
fn select_work_axis8(world: &mut BddWorld) {
    select_row(world, "Work Axis8");
}

#[then("a work axis appears in the model browser")]
#[then("a new work axis appears in the model browser")]
fn work_axis_appears_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Work Axis1"], true);
    axis_is_correct(world);
}

#[then("the MCAD Software returns to Ready and displays an axis")]
fn returns_to_ready_and_displays_axis(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
    expect::status(world, &["Ready"]);
    axis_is_correct(world);
}

#[then("the MCAD Software prompts me to define the axis by selecting geometry")]
fn prompts_to_define_axis(world: &mut BddWorld) {
    const EMPTY: [(&str, &str); 5] = [
        ("Planes", "0/2"),
        ("Points", "0/2"),
        ("Axis", "0/1"),
        ("Edge", "0/1"),
        ("Face", "0/1"),
    ];
    let words = (TITLE, "Define the work axis: select planes, points");
    work_menu::asks_for_geometry(world, words, &EMPTY);
    work_menu::give_row(world, "XY Plane", ("Planes", "1/2"));
    work_menu::give_row(world, "XZ Plane", ("Planes", "2/2"));
    panel::accept(world, TITLE);
    expect_item(world, ORIGIN, X);
    axis_is_correct(world);
}

#[then("the MCAD Software continues to prompt for a cylindrical or revolved surface")]
fn continues_prompting_for_revolved_surface(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    panel::field_holds(world, "Face", "0/1");
    seven_axes(world);
}

#[then("the MCAD Software returns to Ready and Work Axis8 appears in the browser")]
fn returns_to_ready_and_work_axis8_appears(world: &mut BddWorld) {
    expect::status(world, &["Ready"]);
    expect::browser_rows(world, &["Work Axis8"], true);
    assert_eq!(own_axes(world).len(), 8, "work axes of the user");
    axis_is_correct(world);
}

#[then("an axis through the hole is highlighted")]
#[then("an axis through the internal wall is highlighted")]
fn work_axis8_is_highlighted(world: &mut BddWorld) {
    let axis = own_axes(world).pop().expect("Work Axis8");
    axis_is_highlighted(world, &axis);
}
