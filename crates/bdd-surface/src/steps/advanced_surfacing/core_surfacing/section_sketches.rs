// SPDX-License-Identifier: GPL-2.0-only
//! Project Cut Edges puts the section of a surface in a sketch, and the sketch follows the model
//! (#4405).

use crate::{
    a11y::A11yNode,
    steps::{
        advanced_surfacing::{
            assertions::assert_feature_healthy,
            audit::collections::add_flat_patch,
            geometry_probe::{
                Point3, distance, dot, edit_arguments, feature_body, minus, nearest_on_surface,
            },
            shared::{add_named_feature, click_ui_widget, ensure_part_doc},
            surfaces_ext::faces::{edges_of, volume_of},
        },
        expect,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::WORK_PLANE_OFFSET,
    wire::{
        AddSketchEntityArgs, CreateSketchArgs, CreateWorkPlaneArgs, ParameterSetArgs, SketchArgs,
        SketchCoordinateFrameArgs, SketchEntityInfo,
    },
};
use serde_json::json;
use std::time::Duration;

const SETTLE: Duration = Duration::from_secs(5);
const SURFACE: &str = "ClassASrf1";
const FENDER: &str = "Fender1";
const RIB: &str = "MountingRib1";
const STATION: &str = "rib_station";
const CUT: &str = "Project Cut Edges";
/// The button with an arrow that opens the row of Project Cut Edges.
const CUT_MENU: &str = "Project Geometry";
/// The arrow touches its button; the scale of the window can add this distance, in pixels.
const ARROW_GAP: i16 = 6;
/// Side in cm of the flat surface, and Y in cm of the plane that crosses it.
const SIDE: f64 = 10.0;
const CROSSING: f64 = 4.0;
/// The modelling tolerance in cm.
const MODEL_CM: f64 = 1e-5; // tol:display
/// Y and Z in cm of two opposite corners of the rib profile, which is below the fender.
const PROFILE: [[f64; 2]; 2] = [[4.0, 2.0], [6.0, 3.0]];

#[given("a surface body made by a Class-A surface tool")]
fn given_flat_surface(world: &mut BddWorld) {
    ensure_part_doc(world);
    add_flat_patch(world, SURFACE, [0.0, SIDE], [0.0, SIDE]);
}

/// Add the parameter `name`, or give it another expression.
pub(super) fn set_parameter(world: &BddWorld, name: &str, expression: &str, is_new: bool) {
    let args = ParameterSetArgs {
        name: name.into(),
        expression: expression.into(),
        value_type: String::new(),
        kind: String::new(),
    };
    let client = world.client().expect("wire client");
    let set = match is_new {
        true => client.parameters().add(&args).map(drop),
        false => client.parameters().set(&args).map(drop),
    };
    set.unwrap_or_else(|cause| panic!("parameters({args:?}): {cause}"));
}

/// The reference of a new plane at `offset` from the plane `base`.
pub(super) fn plane_at(world: &BddWorld, base: &str, offset: &str) -> String {
    let args = CreateWorkPlaneArgs {
        kind: WORK_PLANE_OFFSET.0.into(),
        refs: Some(vec![base.into()]),
        offset: offset.into(),
        // A visible plane is in front of the curves that a later step picks.
        visible: Some(Box::new(false)),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let made = client.work_planes().create(&args);
    let made = made.unwrap_or_else(|cause| panic!("workPlanes.create({args:?}): {cause}"));
    assert!(made.healthy, "workPlanes.create({args:?}): {made:?}");
    made.ref_
}

/// The index of a new sketch on `plane`.
pub(super) fn sketch_on(world: &BddWorld, plane: &str) -> i64 {
    let args = CreateSketchArgs {
        plane: plane.into(),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let made = client.sketch().create(&args);
    let made = made.unwrap_or_else(|cause| panic!("sketch.create({args:?}): {cause}"));
    made.sketch_index
}

#[given("a 2D sketch on a Work Plane that crosses the surface")]
fn given_crossing_sketch(world: &mut BddWorld) {
    // The normal of the XZ plane is -Y or Y, and the check below reads the real place.
    let plane = plane_at(world, "origin/plane/xz", &format!("{CROSSING} cm"));
    let sketch = sketch_on(world, &plane);
    let place = SketchFrame::read(world, sketch).origin[1];
    assert!(
        (0.0..SIDE).contains(&place),
        "the plane is at Y = {place} cm"
    );
}

/// Close the sketch, because a new sketch is open for changes and the view then selects no model.
pub(super) fn finish_sketch(world: &BddWorld, sketch_index: i64) {
    let client = world.client().expect("wire client");
    let done = client.sketch().exit_edit(&SketchArgs { sketch_index });
    done.unwrap_or_else(|cause| panic!("sketch.exitEdit({sketch_index}): {cause}"));
}

/// The command is a row below the arrow beside Project Geometry in the tab Sketch.
fn press_cut_edges(world: &mut BddWorld) {
    click_ui_widget(world, "Sketch");
    expect::text_shown(world, &[CUT_MENU]);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let arrow = arrow_of(&nodes).unwrap_or_else(|| panic!("no arrow beside {CUT_MENU:?}"));
    world.click_at(arrow).expect("click the arrow");
    expect::text_shown(world, &[CUT]);
    click_ui_widget(world, CUT);
}

fn arrow_of(nodes: &[A11yNode]) -> Option<[i16; 2]> {
    let button = nodes.iter().find(|node| node.name == CUT_MENU)?.bounds?;
    let corner = [button[0] + button[2], button[1]];
    let is_beside = |at: [i16; 4]| (0..2).all(|i| (at[i] - corner[i]).abs() <= ARROW_GAP);
    let is_arrow =
        |node: &&A11yNode| node.name.starts_with('▼') && node.bounds.is_some_and(is_beside);
    nodes.iter().find(is_arrow)?.center()
}

/// Open the only sketch, press the command, and close the sketch.
fn project_cut_edges(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    client
        .sketch()
        .edit(&SketchArgs { sketch_index: 0 })
        .expect("sketch.edit");
    press_cut_edges(world);
    let drawn = wait_for(SETTLE, || (!curves(world).is_empty()).then_some(()));
    assert!(drawn.is_some(), "Project Cut Edges made no curve");
    finish_sketch(world, 0);
}

#[when("I use Project Cut Edges in the sketch")]
fn when_project_cut_edges(world: &mut BddWorld) {
    project_cut_edges(world);
}

/// The place of the plane of a sketch in the model, in cm.
struct SketchFrame {
    origin: Point3,
    axes: [Point3; 2],
    normal: Point3,
}

impl SketchFrame {
    fn read(world: &BddWorld, sketch_index: i64) -> Self {
        let client = world.client().expect("wire client");
        let args = SketchCoordinateFrameArgs { sketch_index };
        let read = client.sketch().coordinate_frame(&args);
        let read = read.expect("sketch.getCoordinateFrame");
        let three = |it: Option<Vec<f64>>| -> Point3 {
            let values = it.unwrap_or_default();
            values.try_into().expect("three numbers of a sketch frame")
        };
        Self {
            origin: three(read.origin),
            axes: [three(read.x_axis), three(read.y_axis)],
            normal: three(read.normal),
        }
    }

    fn in_model(&self, at: &[f64]) -> Point3 {
        let [x, y] = self.axes;
        std::array::from_fn(|i| self.origin[i] + at[0] * x[i] + at[1] * y[i])
    }

    fn in_sketch(&self, at: Point3) -> Vec<f64> {
        let from = minus(at, self.origin);
        self.axes.map(|axis| dot(from, axis)).to_vec()
    }
}

/// The projected curves of the first sketch; the lines of a profile are not from a projection.
fn curves(world: &BddWorld) -> Vec<SketchEntityInfo> {
    let client = world.client().expect("wire client");
    let read = client.sketch().entities(&SketchArgs { sketch_index: 0 });
    let all = read.expect("sketch.entities").entities.unwrap_or_default();
    let is_projected = |it: &SketchEntityInfo| it.reference && it.kind != "point";
    all.into_iter().filter(is_projected).collect()
}

/// The defining points of the projected curves in the model.
fn curve_places(world: &BddWorld) -> Vec<Point3> {
    let frame = SketchFrame::read(world, 0);
    let points = curves(world).into_iter().filter_map(|it| it.points);
    let points = points.flatten().flatten();
    points.map(|at| frame.in_model(&at)).collect()
}

/// Distance in cm between the most distant points of `places`.
fn reach(places: &[Point3]) -> f64 {
    let gaps = places
        .iter()
        .flat_map(|a| places.iter().map(|b| distance(*a, *b)));
    gaps.fold(0.0, f64::max)
}

/// The curves go from side to side of the surface, and they follow a change of it.
#[then("the sketch contains associative curves lying on the sketch plane")]
fn then_curves_follow_surface(world: &mut BddWorld) {
    assert!((reach(&curve_places(world)) - SIDE).abs() <= MODEL_CM);
    for height in [2.0, 0.0] {
        let row = |y: f64| [0.0, 0.5, 1.0].map(|part| [SIDE * part, y, height]);
        let args = json!({ "uCurves": [row(0.0), row(SIDE / 2.0), row(SIDE)] });
        edit_arguments(world, SURFACE, &args);
        let places = curve_places(world);
        let is_there = places.iter().all(|at| (at[2] - height).abs() <= MODEL_CM);
        assert!(
            is_there && !places.is_empty(),
            "expected curves at Z = {height} cm, got {places:?}"
        );
    }
}

#[then("each curve point is within the modelling tolerance of the surface and the plane")]
fn then_points_are_on_surface(world: &mut BddWorld) {
    assert_section(world, SURFACE);
}

/// Each curve point is on the surface `name` and on the plane of the sketch.
fn assert_section(world: &BddWorld, name: &str) {
    let places = curve_places(world);
    assert!(places.len() >= 2, "expected a section, got {places:?}");
    let (gap, _) = nearest_on_surface(world, name, &places);
    assert!(gap <= MODEL_CM, "{gap} cm from {name:?}: {places:?}");
    let frame = SketchFrame::read(world, 0);
    let height = |at: &Point3| dot(minus(*at, frame.origin), frame.normal).abs();
    let off = places.iter().map(height).fold(0.0, f64::max);
    assert!(off <= MODEL_CM, "{off} cm from the plane: {places:?}");
}

/// The fender goes down along X, thus the section has another height at each station.
#[given("a Class-A fender surface body")]
fn given_fender(world: &mut BddWorld) {
    ensure_part_doc(world);
    let across = |x: f64, z: f64| [0.0, SIDE / 2.0, SIDE].map(|y| [x, y, z]);
    let rows = [across(0.0, 10.0), across(15.0, 7.5), across(30.0, 0.0)];
    add_named_feature(world, "networkSurface", json!({ "uCurves": rows }), FENDER);
}

#[given(r#"a Work Plane offset by a named parameter "rib_station = 120 mm""#)]
fn given_station_plane(world: &mut BddWorld) {
    set_parameter(world, STATION, "120 mm", true);
    let plane = plane_at(world, "origin/plane/yz", STATION);
    sketch_on(world, &plane);
}

#[given("a 2D sketch on that Work Plane with Project Cut Edges slicing the fender surface")]
fn given_section_sketch(world: &mut BddWorld) {
    project_cut_edges(world);
    assert_section(world, FENDER);
}

/// The profile is a rectangle below the section in the same sketch.
#[given(r#"a parametric solid Extrude "To Next" terminating on the fender surface"#)]
fn given_rib_to_fender(world: &mut BddWorld) {
    add_profile(world);
    let args = json!({
        "sketchIndex": 0, "profileIndex": 0, "distance": "1 cm",
        "extent": "to-next", "operation": "newSolid"
    });
    add_named_feature(world, "extrude", args, RIB);
    assert_rib(world, 12.0);
}

fn add_profile(world: &BddWorld) {
    let frame = SketchFrame::read(world, 0);
    let corners = PROFILE.map(|[y, z]| Some(frame.in_sketch([frame.origin[0], y, z])));
    let rectangle = AddSketchEntityArgs {
        sketch_index: 0,
        kind: "rectangle".into(),
        points: Some(corners.to_vec()),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let added = client.sketch().add_entity(&rectangle);
    added.unwrap_or_else(|cause| panic!("sketch.addEntity({rectangle:?}): {cause}"));
}

/// The rib starts at the plane X = `station` cm, and its other end is on the fender.
fn assert_rib(world: &BddWorld, station: f64) {
    assert_feature_healthy(world, RIB);
    let body = feature_body(world, RIB);
    assert!(body.solid && volume_of(world, &body) > 0.0, "rib {body:?}");
    let places = edges_of(world, RIB).concat();
    // The box of a body with a spline face is larger than the body, thus the edges give the start.
    let start = places.iter().map(|at| at[0]).fold(f64::INFINITY, f64::min);
    assert!(
        (start - station).abs() <= MODEL_CM,
        "the rib starts at {start} cm"
    );
    let is_far = |at: &Point3| at[0] > station + 1.0 && is_corner(*at);
    let far: Vec<Point3> = places.into_iter().filter(is_far).collect();
    let is_on_fender = |at: &&Point3| nearest_on_surface(world, FENDER, &[**at]).0 <= MODEL_CM;
    let ends: Vec<&Point3> = far.iter().filter(is_on_fender).collect();
    let has_corner = |wanted: [f64; 2]| {
        ends.iter()
            .any(|at| distance(**at, [at[0], wanted[0], wanted[1]]) <= MODEL_CM)
    };
    let [[y0, z0], [y1, z1]] = PROFILE;
    let corners = [[y0, z0], [y1, z0], [y1, z1], [y0, z1]];
    assert!(
        corners.into_iter().all(has_corner),
        "expected the four edges of the rib to end on the fender, got {far:?} cm"
    );
}

/// The place is above a corner of the profile.
fn is_corner(at: Point3) -> bool {
    let [[y0, z0], [y1, z1]] = PROFILE;
    let near = |value: f64, sides: [f64; 2]| sides.iter().any(|it| (value - it).abs() <= 1e-3);
    near(at[1], [y0, y1]) && near(at[2], [z0, z1])
}

#[when(r#"I change "rib_station" to "160 mm" in Parameters"#)]
fn when_move_station(world: &mut BddWorld) {
    set_parameter(world, STATION, "160 mm", false);
}

#[then(
    "the Work Plane, the projected cross-section curve and the solid rib recompute at the new station"
)]
fn then_station_moves(world: &mut BddWorld) {
    let place = SketchFrame::read(world, 0).origin[0];
    assert!(
        (place - 16.0).abs() <= MODEL_CM,
        "the plane is at {place} cm"
    );
    assert_section(world, FENDER);
    assert_rib(world, 16.0);
    expect::browser_rows(world, &[FENDER, RIB], true);
}
