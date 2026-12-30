// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Work Point creation (#4305, #4432).

use super::datum_check::{
    ORIGIN, asks_for, circle, near_corners, own_points, pick_corners, point_is_at, row_is_selected,
    select_row,
};
use super::work_menu;
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::circular_end_face,
            shared::{open_part_fixture, tap_part_key},
            solid_pick,
        },
        shell::live_controls::{center, control, eventually, nodes},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const COORDINATES: &str = "Grounded Work Point";
const GENERAL: &str = "Work Point from Geometry";
const REFERENCE: &str = "Work Point at Reference";
const INTERSECTION: &str = "Work Point at Intersection";
/// Allowed distance (cm) of a coordinate in the panel from the vertex.
const PLACE_TOL: f64 = 1.0e-6; // tol:display
const VERTEX: &str = "Point or Vertex";
const EDGE: &str = "Edges";
const ROUND_FACE: &str = "Face";
const PROMPT: &str =
    "Select a point or a vertex, one edge or a loop of edges, or a face such as a sphere or torus";

fn open_reference(world: &mut BddWorld) {
    panel::open(world, "WorkPoint.AtReference", REFERENCE);
}

fn open_intersection(world: &mut BddWorld) {
    panel::open(world, "WorkPoint.Intersection", INTERSECTION);
}

/// Click browser rows for a field of the intersection panel.
fn pick_rows(world: &mut BddWorld, field: &str, rows: &[&str], most: usize) {
    for (index, row) in rows.iter().enumerate() {
        panel::pick_row(world, field, row);
        panel::field_holds(world, field, &format!("{}/{most}", index + 1));
    }
}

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
    open_reference(world);
}

#[then("the MCAD Software prompts for a vertex, point or midpoint")]
fn prompts_for_vertex_point_or_midpoint(world: &mut BddWorld) {
    asks_for(world, REFERENCE, PROMPT);
    panel::field_holds(world, VERTEX, "0/1");
    panel::field_holds(world, EDGE, "0 (min 0)");
}

#[when("the user selects the model vertex")]
fn select_model_vertex_for_work_point(world: &mut BddWorld) {
    let [corner, ..] = near_corners(world);
    pick_corners(world, VERTEX, &[corner]);
    panel::accept(world, REFERENCE);
    point_is_at(world, corner);
}

#[when("the user chooses Center Point of Loop of Edges and selects the loop")]
fn choose_loop_center_and_select_loop(world: &mut BddWorld) {
    let end = circular_end_face(world);
    let place = end.normal.map(|value| value * end.offset);
    let edge = solid_pick::edge_near(world, 0, place);
    open_reference(world);
    panel::press(world, EDGE, "button");
    solid_pick::click_edge(world, 0, &edge);
    panel::field_holds(world, EDGE, "1 (min 0)");
    panel::accept(world, REFERENCE);
    let [center, _] = circle(world, &edge);
    point_is_at(world, center);
}

#[when("the user chooses Grounded Point and selects the vertex")]
fn choose_grounded_point_and_select_vertex(world: &mut BddWorld) {
    panel::open(world, "WorkPoint.Coordinates", COORDINATES);
    let [corner, ..] = near_corners(world);
    move_to_corner(world, corner);
}

#[then("coordinates, a move triad and accepts and cancels controls appear")]
fn grounded_coordinates_triad_and_controls_appear(world: &mut BddWorld) {
    expect::panel_open(world, &[COORDINATES], true);
    expect::widget_enabled(world, &["OK", "Cancel"], true);
    let [corner, ..] = near_corners(world);
    coordinates_are(world, corner);
    let [start, tip] = ["Transform Triad", "Move X"].map(|name| handle(world, name));
    for axis in ["Move Y", "Move Z"] {
        handle(world, axis);
    }
    // The triad is not a picture only: a drag of its X arm changes X, and nothing more.
    let goal = [2 * tip[0] - start[0], 2 * tip[1] - start[1]];
    world.drag_between(tip, goal, 8).expect("drag the X arm");
    let moved = coordinates(world);
    assert!(
        moved[0] > corner[0] + PLACE_TOL,
        "{moved:?}: X after a drag"
    );
    let others = [1, 2].map(|axis| (moved[axis] - corner[axis]).abs() < PLACE_TOL);
    assert_eq!(others, [true; 2], "{moved:?}: expected only a new X");
    move_to_corner(world, corner);
    coordinates_are(world, corner);
}

fn move_to_corner(world: &mut BddWorld, corner: [f64; 3]) {
    panel::press(world, "Move to Vertex", "button");
    solid_pick::click_space(world, corner);
}

/// The middle of a part of the triad in the view.
fn handle(world: &BddWorld, name: &str) -> [i16; 2] {
    eventually("part of the triad", || {
        let all = nodes(world);
        let part = all.iter().find(|it| it.name == name && it.bounds.is_some());
        let part = part.map(center);
        part.ok_or_else(|| format!("expected {name:?} in the view"))
    })
}

/// The coordinates in the fields of the panel, in centimeters.
fn coordinates(world: &BddWorld) -> [f64; 3] {
    ["X", "Y", "Z"].map(|axis| {
        eventually("coordinate", || {
            let text = control(world, "text", axis)?.value;
            let number = text.strip_suffix(" mm").and_then(|it| it.parse().ok());
            let number: f64 = number.ok_or_else(|| format!("{axis} {text:?}: expected mm"))?;
            Ok(number / 10.0)
        })
    })
}

fn coordinates_are(world: &BddWorld, place: [f64; 3]) {
    eventually("coordinates of the point", || {
        let found = coordinates(world);
        let mut pairs = found.iter().zip(place);
        let is_there = pairs.all(|(a, b)| (a - b).abs() < PLACE_TOL);
        let text = || format!("{found:?}: expected {place:?}");
        is_there.then_some(()).ok_or_else(text)
    });
}

#[when("the user accepts the initial position")]
fn accept_grounded_initial_position(world: &mut BddWorld) {
    panel::accept(world, COORDINATES);
    let [corner, ..] = near_corners(world);
    point_is_at(world, corner);
}

#[given("its X Axis and Y Axis are available in Origin")]
fn x_and_y_axes_available_in_origin(world: &mut BddWorld) {
    expect::browser_rows(world, &["X Axis", "Y Axis"], true);
}

#[when("the user chooses Intersection of Two Lines and selects X Axis and Y Axis")]
fn choose_two_lines_and_select_x_y(world: &mut BddWorld) {
    open_intersection(world);
    pick_rows(world, "Axes", &["X Axis", "Y Axis"], 2);
    panel::accept(world, INTERSECTION);
    point_is_at(world, ORIGIN);
}

#[given("its XY Plane and Z Axis are available in Origin")]
fn xy_plane_and_z_axis_available_in_origin(world: &mut BddWorld) {
    expect::browser_rows(world, &["XY Plane", "Z Axis"], true);
}

#[when("the user chooses Intersection of Plane/Surface and Line")]
fn choose_plane_and_line_intersection(world: &mut BddWorld) {
    open_intersection(world);
}

#[when("the user selects XY Plane and Z Axis")]
fn select_xy_plane_and_z_axis(world: &mut BddWorld) {
    pick_rows(world, "Planes", &["XY Plane"], 3);
    pick_rows(world, "Axes", &["Z Axis"], 2);
    panel::accept(world, INTERSECTION);
    point_is_at(world, ORIGIN);
}

#[when("the user chooses Center Point of Torus")]
fn choose_center_point_of_torus(world: &mut BddWorld) {
    open_reference(world);
    panel::field_holds(world, ROUND_FACE, "0/1");
}

#[then("the MCAD Software prompts me to select a torus")]
fn prompts_to_select_torus(world: &mut BddWorld) {
    // The midplane of a torus has the same step.
    expect::status(world, &["torus"]);
}

#[when("the user cancels and chooses Center Point of Sphere")]
fn cancel_and_choose_center_point_of_sphere(world: &mut BddWorld) {
    tap_part_key(world, "Escape");
    expect::panel_open(world, &[REFERENCE], false);
    open_reference(world);
}

#[then("the MCAD Software prompts me to select a sphere")]
fn prompts_to_select_sphere(world: &mut BddWorld) {
    asks_for(world, REFERENCE, PROMPT);
    panel::field_holds(world, ROUND_FACE, "0/1");
}

#[when("the user chooses Point from the Point menu")]
fn choose_general_point_from_menu(world: &mut BddWorld) {
    work_menu::choose(world, "Point", "Point");
}

#[then("the MCAD Software prompts me to define the work point by selecting geometry")]
fn prompts_to_define_work_point_geometry(world: &mut BddWorld) {
    const EMPTY: [(&str, &str); 5] = [
        (VERTEX, "0/1"),
        ("Planes", "0/3"),
        ("Axes", "0/2"),
        (EDGE, "0 (min 0)"),
        ("Round Face", "0/1"),
    ];
    let words = (
        GENERAL,
        "Define the work point: select a point, planes, axes",
    );
    work_menu::asks_for_geometry(world, words, &EMPTY);
    work_menu::give_row(world, "XY Plane", ("Planes", "1/3"));
    work_menu::give_row(world, "Z Axis", ("Axes", "1/2"));
    panel::accept(world, GENERAL);
    point_is_at(world, ORIGIN);
}

#[given("a writable copy of `fixtures/cad/work-point/six-points.opd` is open")]
fn open_six_points_fixture(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/work-point/six-points.opd");
}

#[given("Work Point1 through Work Point6 exist")]
fn six_work_points_exist(world: &mut BddWorld) {
    assert_eq!(own_points(world).len(), 6, "work points of the file");
}

#[given("the YZ, XZ, and XY origin planes are available in the browser")]
fn origin_planes_available_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["YZ Plane", "XZ Plane", "XY Plane"], true);
}

#[when("the user chooses Intersection of Three Planes")]
fn choose_three_planes_intersection(world: &mut BddWorld) {
    open_intersection(world);
}

#[when("the user selects the YZ, XZ, and XY planes in turn")]
fn select_yz_xz_xy_planes(world: &mut BddWorld) {
    pick_rows(world, "Planes", &["YZ Plane", "XZ Plane", "XY Plane"], 3);
    panel::accept(world, INTERSECTION);
}

#[then("a new Work Point7 appears at the end of the browser")]
fn work_point7_appears_at_end(world: &mut BddWorld) {
    let points = own_points(world);
    let last = points.last().map(|point| point.name.as_str());
    assert_eq!((points.len(), last), (7, Some("Work Point7")), "{points:?}");
    point_is_at(world, ORIGIN);
}

#[when("the user selects Work Point7")]
fn select_work_point7(world: &mut BddWorld) {
    select_row(world, "Work Point7");
}

#[then("its browser entry is highlighted")]
fn work_point7_browser_entry_highlighted(world: &mut BddWorld) {
    let point = own_points(world).pop().expect("Work Point7");
    row_is_selected(world, &point.ref_);
}
