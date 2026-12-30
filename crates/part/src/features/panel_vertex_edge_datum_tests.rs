// SPDX-License-Identifier: GPL-2.0-only
//! Work features that take vertices, edges, and round faces of a body in their own panels (#4432).
use super::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, fixture, selected, typed},
};
use crate::{feature::FeatureId, tolerances::GEOMETRIC_COINCIDENCE_TOL, vec3};
use oblikovati_api::wire::METHOD_WORK_POINTS_CREATE;
use oblikovati_command_core::PanelValue;
use serde_json::json;

const XY: &str = "origin/plane/xy";
const X: &str = "origin/axis/x";
const Y: &str = "origin/axis/y";
/// The corners of the box, as a click on them gives.
const LOW: &str = "1,0,0";
const FAR: &str = "2,1,2";
const HIGH: &str = "2,0,2";

type Values<'a> = [(&'a str, PanelValue)];

fn box_part() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

fn newest(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

/// Make the box 30 mm high.
fn raise_box(part: &mut Fixture) {
    let id = part.doc.features().features()[0].id();
    let higher = [("distance".to_owned(), typed("30 mm"))].into();
    let (doc, eval) = (&mut part.doc, &mut part.eval);
    assert!(PartFeatureSlice::edit_from_panel(doc, eval, id, &higher).unwrap());
}

fn assert_plane(part: &mut Fixture, id: FeatureId, at: [f64; 3], normal: [f64; 3]) {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let plane = evaluated.datum_plane(id).unwrap();
    let height = vec3::dot(vec3::sub(plane.recipe().origin, at), plane.normal());
    let turn = vec3::norm(vec3::cross(plane.normal(), normal)) / vec3::norm(normal);
    assert!(height.abs() < GEOMETRIC_COINCIDENCE_TOL, "{at:?} {plane:?}");
    assert!(turn < GEOMETRIC_COINCIDENCE_TOL, "{normal:?} {plane:?}");
}

fn assert_axis(part: &mut Fixture, id: FeatureId, at: [f64; 3], direction: [f64; 3]) {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let line = evaluated.datum_axis(id).unwrap();
    let beside = vec3::cross(vec3::sub(at, line.origin()), line.direction());
    let turn = vec3::norm(vec3::cross(line.direction(), direction)) / vec3::norm(direction);
    let error = vec3::norm(beside).max(turn);
    assert!(error < GEOMETRIC_COINCIDENCE_TOL, "{at:?} {line:?}");
}

fn assert_point(part: &mut Fixture, id: FeatureId, at: [f64; 3]) {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let point = evaluated.datum_point(id).unwrap();
    let error = vec3::norm(vec3::sub(point, at));
    assert!(error < GEOMETRIC_COINCIDENCE_TOL, "{at:?} {point:?}");
}

fn make(part: &mut Fixture, kind: Kind, values: &Values<'_>) -> FeatureId {
    part.panel(kind, values);
    newest(part)
}

#[test]
fn a_plane_goes_through_vertices_and_follows_them() {
    let mut part = box_part();
    let corners = [("points", selected([LOW, FAR, HIGH]))];
    let through = make(&mut part, Kind::WorkPlaneThroughThreePoints, &corners);
    assert_plane(&mut part, through, [1.0, 0.0, 0.0], [2.0, 0.0, -1.0]);
    let values = [("base_plane", selected([XY])), ("point", selected([FAR]))];
    let parallel = make(&mut part, Kind::WorkPlaneParallelThroughPoint, &values);
    assert_plane(&mut part, parallel, [0.0, 0.0, 2.0], [0.0, 0.0, 1.0]);
    raise_box(&mut part);
    assert_plane(&mut part, through, [2.0, 1.0, 3.0], [3.0, 0.0, -1.0]);
    assert_plane(&mut part, parallel, [0.0, 0.0, 3.0], [0.0, 0.0, 1.0]);
}

#[test]
fn a_plane_uses_an_edge_with_a_point_or_an_angle() {
    let mut part = box_part();
    let edge = part.edge([1.5, 0.0, 2.0]);
    let beside = [("edge", selected([&edge])), ("point", selected(["1,1,0"]))];
    let plane = make(&mut part, Kind::WorkPlaneLineThroughPoint, &beside);
    assert_plane(&mut part, plane, [1.0, 1.0, 0.0], [0.0, 2.0, 1.0]);
    let normal = [("edge", selected([&edge])), ("point", selected([HIGH]))];
    let plane = make(&mut part, Kind::WorkPlaneNormalToEdge, &normal);
    assert_plane(&mut part, plane, [2.0, 0.0, 0.0], [1.0, 0.0, 0.0]);
    let turned = [
        ("edge", selected([&edge])),
        ("base_plane", selected([XY])),
        ("angle", typed("90 deg")),
    ];
    let plane = make(&mut part, Kind::WorkPlaneAtAngleAboutAxis, &turned);
    assert_plane(&mut part, plane, [0.0, 0.0, 2.0], [0.0, 1.0, 0.0]);
    raise_box(&mut part);
    assert_plane(&mut part, plane, [0.0, 0.0, 3.0], [0.0, 1.0, 0.0]);
}

#[test]
fn an_edge_and_an_axis_together_are_refused() {
    let mut part = box_part();
    let edge = part.edge([1.5, 0.0, 2.0]);
    let both = [
        ("edge", selected([&edge])),
        ("axis", selected([X])),
        ("point", selected([FAR])),
    ];
    part.assert_panel_refused(Kind::WorkPlaneLineThroughPoint, &both, "one axis or one");
    let none = [("point", selected([FAR]))];
    part.assert_panel_refused(Kind::WorkPlaneNormalToAxis, &none, "0 lines");
}

#[test]
fn an_axis_goes_through_vertices_or_is_projected_on_a_plane() {
    let mut part = box_part();
    let ends = [("points", selected([LOW, FAR]))];
    let axis = make(&mut part, Kind::WorkAxisThroughPoints, &ends);
    assert_axis(&mut part, axis, [1.0, 0.0, 0.0], [1.0, 1.0, 2.0]);
    raise_box(&mut part);
    assert_axis(&mut part, axis, [2.0, 1.0, 3.0], [1.0, 1.0, 3.0]);
    let edge = part.edge([1.0, 0.5, 3.0]);
    let projected = [("edge", selected([&edge])), ("planes", selected([XY]))];
    let axis = make(&mut part, Kind::WorkAxisFromGeometry, &projected);
    assert_axis(&mut part, axis, [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
    let upright = part.edge([2.0, 0.0, 1.5]);
    let refused = [("edge", selected([&upright])), ("planes", selected([XY]))];
    part.assert_panel_refused(Kind::WorkAxisFromGeometry, &refused, "not normal");
}

#[test]
fn a_point_is_the_middle_of_an_edge_or_where_edges_meet() {
    let mut part = box_part();
    let (front, side) = (part.edge([1.5, 0.0, 2.0]), part.edge([2.0, 0.5, 2.0]));
    let middle = [("edge", selected([&front]))];
    let middle = make(&mut part, Kind::WorkPointAtReference, &middle);
    assert_point(&mut part, middle, [1.5, 0.0, 2.0]);
    let corner = [("edge", selected([&front, &side]))];
    let corner = make(&mut part, Kind::WorkPointIntersection, &corner);
    assert_point(&mut part, corner, [2.0, 0.0, 2.0]);
    let crossing = [
        ("edge", selected([&side])),
        ("planes", selected(["origin/plane/xz"])),
    ];
    let crossing = make(&mut part, Kind::WorkPointIntersection, &crossing);
    assert_point(&mut part, crossing, [2.0, 0.0, 2.0]);
    raise_box(&mut part);
    assert_point(&mut part, middle, [1.5, 0.0, 3.0]);
    assert_point(&mut part, corner, [2.0, 0.0, 3.0]);
}

#[test]
fn a_flat_face_has_a_centroid_and_no_center_of_a_sphere() {
    let mut part = box_part();
    let top = part.face([1.5, 0.5, 2.0], [0.0, 0.0, 1.0]);
    let center = json!({ "kind": "face-center", "refs": [&top] });
    let point = part.request(METHOD_WORK_POINTS_CREATE, &center).unwrap();
    assert_eq!(point["healthy"], false, "{point}");
    let reason = point["reason"].as_str().unwrap();
    assert!(reason.contains("a sphere or a torus"), "{reason}");
    let flat = [("face", selected([&top]))];
    let centroid = make(&mut part, Kind::WorkPointAtReference, &flat);
    assert_point(&mut part, centroid, [1.5, 0.5, 2.0]);
    let none: [(&str, PanelValue); 0] = [];
    part.assert_panel_refused(Kind::WorkPointAtReference, &none, "one vertex");
}

#[test]
fn a_grounded_point_starts_at_a_vertex_and_stays() {
    let mut part = box_part();
    let values = [("start", selected([FAR])), ("z", typed("10 mm"))];
    part.panel(Kind::WorkPointCoordinates, &values);
    let point = newest(&part);
    assert_point(&mut part, point, [2.0, 1.0, 3.0]);
    raise_box(&mut part);
    assert_point(&mut part, point, [2.0, 1.0, 3.0]);
}

#[test]
fn each_kind_of_work_feature_has_its_own_numbers() {
    let mut part = box_part();
    let offset = [("base_plane", selected([XY])), ("distance", typed("5 mm"))];
    part.panel(Kind::WorkPlaneOffset, &offset);
    let axes = [("axis", selected([X, Y]))];
    part.panel(Kind::WorkPointIntersection, &axes);
    part.panel(Kind::WorkPlaneOffset, &offset);
    let names: Vec<_> = part
        .doc
        .features()
        .features()
        .iter()
        .skip(1)
        .map(|it| it.name())
        .collect();
    assert_eq!(names, ["Work Plane1", "Work Point1", "Work Plane2"]);
}
