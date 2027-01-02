// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Plane (part 2: coplanar edges, torus, tangent, visibility, angle) (#4305, #4432).

use super::{
    datum_check::{Z, asks_for, expect_item, own_axes, own_planes},
    work_menu,
    work_plane::contains_x_at_angle,
};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{assert_body_count_at_least, body_count, create_work_plane},
            shared::{add_feature_wire, click_part_widget, ensure_live_solid_box, tap_part_key},
            solid_pick,
        },
        shell::live_controls::expect_mark,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::WORK_PLANE_OFFSET,
    wire::{AddSketchEntityArgs, CreateSketchArgs},
};
use serde_json::json;

const TWO_EDGES: &str = "Work Plane: Plane through Two Coplanar Edges";
const GENERAL: &str = "Work Plane from Geometry";
const TANGENT: &str = "Work Plane: Tangent Plane";
const ANGLE: &str = "Work Plane: Angle to Plane around Edge";
/// Allowed distance (cm) of the borders of a body from the calculated place.
const BORDER_TOL: f64 = 1.0e-6; // tol:display

#[given("two adjoining edges on a face of the rectangular solid are selectable")]
fn two_adjoining_edges_selectable(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user chooses Two Coplanar Edges and selects those edges")]
fn choose_two_coplanar_edges_and_select(world: &mut BddWorld) {
    const FIELD: &str = "Edges";
    panel::open(world, "WorkPlane.TwoEdges", TWO_EDGES);
    panel::press(world, FIELD, "button");
    for (count, side) in [[1.0, 0.0, 1.0], [0.0, 1.0, 1.0]].into_iter().enumerate() {
        let edge = solid_pick::edge_toward(world, 0, side);
        solid_pick::click_edge(world, 0, &edge);
        panel::field_holds(world, FIELD, &format!("{}/2", count + 1));
    }
    panel::accept(world, TWO_EDGES);
    let [_, highest] = solid_pick::body_box(world, 0);
    expect_item(world, highest, Z);
}

#[when("the user chooses Plane from the Plane menu")]
fn choose_general_plane_from_menu(world: &mut BddWorld) {
    work_menu::choose(world, "Plane", "Plane");
}

#[then("the MCAD Software asks me to define the work plane by selecting geometry")]
fn asks_to_define_plane_by_selecting_geometry(world: &mut BddWorld) {
    const EMPTY: [(&str, &str); 5] = [
        ("Planes", "0/2"),
        ("Axes", "0/2"),
        ("Edges", "0/2"),
        ("Points", "0/3"),
        ("Round Face", "0/1"),
    ];
    let words = (GENERAL, "Define the work plane: select planes, axes, edges");
    work_menu::asks_for_geometry(world, words, &EMPTY);
    // The items decide the construction: a plane gives an offset, and an axis with it an angle.
    work_menu::give_row(world, "XY Plane", ("Planes", "1/2"));
    panel::field_holds(world, "Offset Distance", "10 mm");
    work_menu::give_row(world, "X Axis", ("Axes", "1/2"));
    panel::enter(world, "Angle", "30 deg");
    panel::accept(world, GENERAL);
    contains_x_at_angle(world, 30.0);
}

#[when("the user chooses Midplane of Torus")]
fn choose_midplane_of_torus(world: &mut BddWorld) {
    panel::open(world, "WorkPlane.Midplane", "Work Plane: Midplane");
}

#[when("the user chooses Tangent to Surface through Edge")]
fn choose_tangent_through_edge(world: &mut BddWorld) {
    panel::open(world, "WorkPlane.Tangent", TANGENT);
}

#[then("the MCAD Software prompts me to select a surface or edge")]
fn prompts_to_select_surface_or_edge(world: &mut BddWorld) {
    asks_for_tangent(world, "Through Edge");
}

/// The panel waits for a round face and for the item that gives the direction.
fn asks_for_tangent(world: &mut BddWorld, other: &str) {
    asks_for(world, TANGENT, "Select a surface or round face");
    for field in ["Tangent Face", other] {
        panel::field_holds(world, field, "0/1");
    }
}

#[when("the user cancels and chooses Tangent to Surface through Point")]
fn cancel_and_choose_tangent_through_point(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
    expect::panel_open(world, &[TANGENT], false);
    choose_tangent_through_edge(world);
}

#[then("the MCAD Software prompts me to select a surface or point")]
fn prompts_to_select_surface_or_point(world: &mut BddWorld) {
    asks_for_tangent(world, "Through Point");
}

/// The model shows Work Plane2, or not.
fn work_plane_2_is_visible(world: &BddWorld, visible: bool) {
    let planes = own_planes(world);
    let plane = planes.iter().find(|plane| plane.name == "Work Plane2");
    let plane = plane.unwrap_or_else(|| panic!("Work Plane2: expected in {planes:?}"));
    assert_eq!(plane.visible, visible, "visibility of {plane:?}");
}

fn open_work_plane_2_menu(world: &mut BddWorld) {
    let row = panel::feature_row(world, "Work Plane2");
    world.right_click_at(row).expect("right-click Work Plane2");
}

#[given("Work Plane2 is visible in the part browser")]
fn work_plane_2_visible_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Work Plane2"], true);
    work_plane_2_is_visible(world, true);
}

#[when("the user opens its context menu and clicks the checked Visibility command")]
fn open_wp2_context_menu_and_uncheck_visibility(world: &mut BddWorld) {
    open_work_plane_2_menu(world);
    expect_mark(world, "Visibility", true);
    click_part_widget(world, "Visibility");
}

#[when("the user reopens the menu")]
fn reopen_wp2_context_menu(world: &mut BddWorld) {
    open_work_plane_2_menu(world);
    work_plane_2_is_visible(world, false);
}

#[when("the user clicks Visibility and reopens the menu")]
fn click_visibility_and_reopen_menu(world: &mut BddWorld) {
    click_part_widget(world, "Visibility");
    open_work_plane_2_menu(world);
}

#[then("Visibility is checked again")]
fn visibility_checked_again(world: &mut BddWorld) {
    expect_mark(world, "Visibility", true);
    work_plane_2_is_visible(world, true);
}

#[given("a part with a work axis and a reference plane containing it")]
fn part_with_work_axis_and_reference_plane(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    const TITLE: &str = "Work Axis from Geometry";
    panel::open(world, "WorkAxis.FromGeometry", TITLE);
    for (count, plane) in ["XY Plane", "XZ Plane"].into_iter().enumerate() {
        panel::pick_row(world, "Planes", plane);
        panel::field_holds(world, "Planes", &format!("{}/2", count + 1));
    }
    panel::accept(world, TITLE);
    assert_eq!(own_axes(world).len(), 1, "work axes of the user");
}

#[when("the user creates a work plane at 20 degrees to the reference plane about the work axis")]
fn create_work_plane_20_deg_about_work_axis(world: &mut BddWorld) {
    panel::open(world, "WorkPlane.AtAngleAboutAxis", ANGLE);
    panel::pick_row(world, "Axis", "Work Axis1");
    panel::pick_row(world, "Reference Plane", "XY Plane");
    panel::enter(world, "Angle", "20 deg");
    panel::accept(world, ANGLE);
}

#[then("the plane contains the axis and makes 20 degrees with the reference plane")]
fn plane_contains_axis_and_makes_20_degrees(world: &mut BddWorld) {
    contains_x_at_angle(world, 20.0);
}

#[given("a part with an offset work plane")]
fn part_with_offset_work_plane(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    create_work_plane(world, &WORK_PLANE_OFFSET.0, &["origin/plane/yz"], "10 mm");
}

/// A sketch on `plane` with one circle at its origin; gives the index of the sketch.
pub(in crate::steps::part) fn circle_sketch(world: &BddWorld, plane: &str, radius: &str) -> i64 {
    let client = world.client().expect("wire client");
    let sketch = create_sketch_on_plane(&client, plane);
    add_circle(&client, sketch, radius);
    sketch
}

fn create_sketch_on_plane(
    client: &oblikovati_api::client::Client<&crate::driver::WireCaller>,
    plane: &str,
) -> i64 {
    let args = CreateSketchArgs {
        plane: plane.into(),
        ..Default::default()
    };
    client
        .sketch()
        .create(&args)
        .expect("sketch.create")
        .sketch_index
}

fn add_circle(
    client: &oblikovati_api::client::Client<&crate::driver::WireCaller>,
    sketch_index: i64,
    radius: &str,
) {
    let args = AddSketchEntityArgs {
        sketch_index,
        kind: "circle".into(),
        points: Some(vec![Some(vec![0.0, 0.0])]),
        radius: radius.into(),
        ..Default::default()
    };
    client.sketch().add_entity(&args).expect("sketch circle");
}

#[when("the user starts a sketch on that plane and extrudes a closed profile")]
fn start_sketch_on_work_plane_and_extrude(world: &mut BddWorld) {
    let plane = own_planes(world).pop().expect("the offset work plane");
    let sketch = circle_sketch(world, &plane.ref_, "5 mm");
    let args = json!({ "sketchIndex": sketch, "distance": "10 mm", "operation": "newSolid" });
    add_feature_wire(world, "extrude", args);
}

#[then("the sketch axes follow the plane orientation and the extrusion starts on the plane")]
fn sketch_axes_and_extrusion_start_on_plane(world: &mut BddWorld) {
    // The plane is at X = 10 mm, and the circle with a radius of 5 mm is around its origin.
    let expected = [[1.0, -0.5, -0.5], [2.0, 0.5, 0.5]];
    let body = solid_pick::body_box(world, body_count(world) - 1);
    let pairs = body.as_flattened().iter().zip(expected.as_flattened());
    let is_there = pairs.into_iter().all(|(a, b)| (a - b).abs() < BORDER_TOL);
    assert!(is_there, "extrusion {body:?}: expected {expected:?}");
}
