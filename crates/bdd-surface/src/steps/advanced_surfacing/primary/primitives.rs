// SPDX-License-Identifier: GPL-2.0-only
//! The steps of Primitives (NURBS). Each step uses the panel of Surface Primitive, and measures the
//! surfaces that the panel made (#4304, #4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::body_box,
            edit_panel::set_open_choice,
            geometry_probe::{
                Point3, body_edges, distance, eval_keyed_face, feature_body, feature_id, points,
            },
            shared::rename_feature,
            surfaces_ext::surface_edit::{cvs_of, face_spline},
            tool_picks::{accept, begin, made},
            tool_windows::fill_field,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::{FACE_EVAL_NORMAL_AT_PARAM, FACE_EVAL_POINT_AT_PARAM};

const TOOL: &str = "Surface.Primitive";
const SIDES: usize = 6;
/// Half of the default size of 1 mm, in cm.
const HALF_CM: f64 = 0.05;
/// The places of a measurement must be much nearer than the size of a small primitive.
const CLOSE_CM: f64 = 1e-6;
/// Two places of a side with a length have at least this distance in cm.
const SIDE_CM: f64 = 1e-3;

fn open_shape(world: &mut BddWorld, shape: &str) {
    begin(world, TOOL);
    set_open_choice(world, "Shape", shape);
}

/// Place a primitive of the default size at the origin, and give the name of its feature.
///
/// # Example
/// `let sphere = place_at_origin(world, "Sphere");`
pub(crate) fn place_at_origin(world: &mut BddWorld, shape: &str) -> String {
    open_shape(world, shape);
    accept_at_origin(world)
}

/// As `place_at_origin`, and give the feature the name `name`.
///
/// # Example
/// `place_named(world, "Sphere", "Sphere1");`
pub(crate) fn place_named(world: &mut BddWorld, shape: &str, name: &str) {
    let made = place_at_origin(world, shape);
    let id = feature_id(world, &made);
    rename_feature(world, id, name);
}

fn accept_at_origin(world: &mut BddWorld) -> String {
    fill_field(world, "Position (x, y, z)", "0 0 0");
    accept(world);
    made(world)
}

#[when("I place a cube primitive by typing the position 0 0 0")]
#[when("I place a cube by typing 0 0 0")]
fn when_cube_placed(world: &mut BddWorld) {
    let _ = place_at_origin(world, "Cube");
}

/// The body of the new primitive is the lowest and the highest place of a cube around the origin.
fn assert_unit_cube(world: &BddWorld, name: &str) {
    let [low, high] = body_box(world, name);
    let gaps = [distance(low, [-HALF_CM; 3]), distance(high, [HALF_CM; 3])];
    assert!(
        gaps.iter().all(|gap| *gap < CLOSE_CM),
        "{name:?}: expected a cube from -{HALF_CM} to {HALF_CM} cm, got {low:?} to {high:?}"
    );
}

#[then("six separate bicubic single-span surfaces forming a cube are created and selected")]
fn then_cube_of_bicubic_surfaces(world: &mut BddWorld) {
    let name = made(world);
    assert_unit_cube(world, &name);
    let body = feature_body(world, &name);
    let faces = body.face_keys.unwrap_or_default();
    assert_eq!(faces.len(), SIDES, "surfaces of {name:?}");
    let mut normals = Vec::new();
    for face in &faces {
        let spline = face_spline(world, &body.key, face);
        let shape = [
            spline.degree_u,
            spline.degree_v,
            spline.poles_u,
            spline.poles_v,
        ];
        // A surface of degree 3 with one span has four CVs in each direction.
        assert_eq!(shape, [3, 3, 4, 4], "degrees and CVs of {face:?}");
        normals.push(flat_side(&cvs_of(spline)));
    }
    normals.sort_unstable();
    assert_eq!(normals, [0, 1, 2, 3, 4, 5], "the sides of the cube");
    assert_selected(world, &body.key, &faces);
}

/// The number of the cube side that has all `cvs`: two for each axis.
fn flat_side(cvs: &[Point3]) -> usize {
    let side = (0..SIDES).find(|side| {
        let place = if side % 2 == 0 { -HALF_CM } else { HALF_CM };
        cvs.iter().all(|cv| (cv[side / 2] - place).abs() < CLOSE_CM)
    });
    side.unwrap_or_else(|| panic!("expected one side of the cube, got the CVs {cvs:?}"))
}

fn assert_selected(world: &BddWorld, body: &str, faces: &[String]) {
    let client = world.client().expect("wire client");
    let read = client.model().selection().expect("model.selection");
    let chosen = read.refs.unwrap_or_default();
    let is_chosen = |key: &str| chosen.iter().any(|it| it == key);
    assert!(
        is_chosen(body) || faces.iter().all(|face| is_chosen(face)),
        "expected the body {body:?} or its six faces in the selection, got {chosen:?}"
    );
}

#[then("a transform manipulator is shown at the placement point")]
fn then_transform_manipulator_shown(_: &mut BddWorld) {
    expect::not_implemented("a transform manipulator at the placement point of a new primitive");
}

#[then("a cube of edge 1 mm centred on the origin is created")]
fn then_unit_cube(world: &mut BddWorld) {
    let name = made(world);
    assert_unit_cube(world, &name);
}

#[given("the sphere primitive option window is open")]
fn given_sphere_window(world: &mut BddWorld) {
    open_shape(world, "Sphere");
}

#[when("I choose a sphere type with no poles and place it")]
fn when_no_pole_sphere_placed(world: &mut BddWorld) {
    set_open_choice(world, "Sphere Type", "Shell No-Pole");
    let _ = accept_at_origin(world);
}

/// Each face is on the sphere and has a normal at all its corners. A pole is a side without a
/// length, and the twelve common sides close the sphere.
#[then("a closed sphere made of surfaces without degenerate pole points is created")]
fn then_closed_no_pole_sphere(world: &mut BddWorld) {
    let name = made(world);
    let body = feature_body(world, &name);
    let faces = body.face_keys.clone().unwrap_or_default();
    assert_eq!(faces.len(), SIDES, "surfaces of {name:?}");
    let sides: Vec<Vec<Point3>> = faces
        .iter()
        .flat_map(|face| sides_on_sphere(world, &body.key, face))
        .collect();
    for side in &sides {
        assert!(distance(side[0], side[1]) > SIDE_CM, "a pole at {side:?}");
        let twins = sides.iter().filter(|other| is_same_side(side, other));
        assert_eq!(twins.count(), 2, "faces that have the side {side:?}");
    }
    let edges = body_edges(world, body, 3);
    assert!(!edges.is_empty(), "the sphere has no edges");
}

/// The start, the middle, and the end of the four sides of a face on the sphere.
fn sides_on_sphere(world: &BddWorld, body: &str, face: &str) -> Vec<Vec<Point3>> {
    let at = |u: f64, v: f64| {
        let read = |mode| eval_keyed_face(world, body, face, mode, vec![u, v]);
        let place = points(read(FACE_EVAL_POINT_AT_PARAM).points)[0];
        let normal = points(read(FACE_EVAL_NORMAL_AT_PARAM).normals)[0];
        let radius = distance(place, [0.0; 3]);
        assert!(
            (radius - HALF_CM).abs() < CLOSE_CM,
            "{place:?}: {radius} cm"
        );
        let out = place.map(|part| part / radius);
        assert!(
            distance(normal, out) < SIDE_CM,
            "normal {normal:?} at {place:?}"
        );
        place
    };
    let steps = [0.0, 0.5, 1.0];
    let side = |place: &dyn Fn(f64) -> Point3| steps.map(place).to_vec();
    vec![
        side(&|t| at(t, 0.0)),
        side(&|t| at(t, 1.0)),
        side(&|t| at(0.0, t)),
        side(&|t| at(1.0, t)),
    ]
}

fn is_same_side(a: &[Point3], b: &[Point3]) -> bool {
    let near = |order: Vec<&Point3>| {
        a.iter()
            .zip(order)
            .all(|(a, b)| distance(*a, *b) < CLOSE_CM)
    };
    near(b.iter().collect()) || near(b.iter().rev().collect())
}

#[given("the Torus options with Major radius 0.4")]
fn given_torus_major_radius(world: &mut BddWorld) {
    open_shape(world, "Torus");
    fill_field(world, "Major Radius", "0.4");
    expect::widget_enabled(world, &["OK"], true);
}

#[when("I set Minor radius to 0.5")]
fn when_minor_radius(world: &mut BddWorld) {
    fill_field(world, "Minor Radius", "0.5");
}

/// The button of this application that starts the tool is OK.
#[then("the Go button is disabled")]
fn then_go_button_disabled(world: &mut BddWorld) {
    expect::text_shown(world, &["minor radius must be smaller"]);
    expect::widget_enabled(world, &["OK"], false);
}
