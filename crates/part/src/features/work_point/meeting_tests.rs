// SPDX-License-Identifier: GPL-2.0-only
//! Work features at a centroid, at the meeting of a curve with a face, and normal to a face (#4432).
use crate::features::{
    PartFeatureKind as Kind, PartFeatureSlice,
    test_args_fixture::{Fixture, fixture, selected, typed},
};
use crate::{
    document::PartDocument, eval::PartEvaluationService, feature::FeatureId,
    tolerances::GEOMETRIC_COINCIDENCE_TOL, vec3,
};
use oblikovati_api::wire::{METHOD_FEATURES_EDIT, METHOD_WORK_POINTS_CREATE};
use oblikovati_command_core::{PanelValue, SelectorKind};
use oblikovati_storage::DocumentPackageCodec;
use serde_json::json;

const X: &str = "origin/axis/x";
const Z: &str = "origin/axis/z";
const UP: [f64; 3] = [0.0, 0.0, 1.0];
const HALF: f64 = std::f64::consts::FRAC_1_SQRT_2;
/// The distance of the middle of the fillet from its two flat faces.
const FILLET_GAP: f64 = 0.25 * (1.0 - HALF);

fn newest(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

fn make(part: &mut Fixture, kind: Kind, values: &[(&str, PanelValue)]) -> FeatureId {
    part.panel(kind, values);
    newest(part)
}

fn point_of(part: &mut Fixture, id: FeatureId) -> [f64; 3] {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    evaluated.datum_point(id).unwrap()
}

fn assert_point(part: &mut Fixture, id: FeatureId, at: [f64; 3]) {
    let point = point_of(part, id);
    let error = vec3::dist(point, at);
    assert!(error < GEOMETRIC_COINCIDENCE_TOL, "{at:?} {point:?}");
}

fn assert_axis(part: &mut Fixture, id: FeatureId, at: [f64; 3], along: [f64; 3]) {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let line = evaluated.datum_axis(id).unwrap();
    let beside = vec3::norm(vec3::cross(vec3::sub(at, line.origin()), line.direction()));
    let turn = vec3::norm(vec3::sub(line.direction(), along));
    assert!(
        beside.max(turn) < GEOMETRIC_COINCIDENCE_TOL,
        "{at:?} {line:?}"
    );
}

fn box_part() -> Fixture {
    let mut part = fixture();
    part.add_box();
    part
}

/// The box with a fillet of 2.5 mm on its vertical edge at (2, 1), and the round face.
fn round_part() -> (Fixture, String) {
    let mut part = box_part();
    let edge = part.edge([2.0, 1.0, 1.0]);
    let values = [("edges", selected([&edge])), ("radius", typed("2.5 mm"))];
    part.panel(Kind::Fillet, &values);
    let face = part.face([2.0 - FILLET_GAP, 1.0 - FILLET_GAP, 1.0], [HALF, HALF, 0.0]);
    (part, face)
}

/// Make the box 30 mm high.
fn raise_box(part: &mut Fixture) {
    let id = part.doc.features().features()[0].id();
    let higher = [("distance".to_owned(), typed("30 mm"))].into();
    let (doc, eval) = (&mut part.doc, &mut part.eval);
    assert!(PartFeatureSlice::edit_from_panel(doc, eval, id, &higher).unwrap());
}

fn top_loop(part: &mut Fixture) -> PanelValue {
    let middles = [
        [1.5, 0.0, 2.0],
        [2.0, 0.5, 2.0],
        [1.5, 1.0, 2.0],
        [1.0, 0.5, 2.0],
    ];
    let edges = middles.map(|middle| part.edge(middle));
    selected(edges.each_ref().map(String::as_str))
}

/// The part after a save and an open.
fn reopened(part: &Fixture) -> Fixture {
    let saved = part.doc.encode_package().unwrap();
    Fixture {
        doc: PartDocument::decode_package(&saved).unwrap(),
        eval: PartEvaluationService::new(),
    }
}

#[test]
fn a_point_is_at_the_centroid_of_a_loop_or_a_face_and_follows_it() {
    let mut part = box_part();
    let edges = [("edge", top_loop(&mut part))];
    let of_loop = make(&mut part, Kind::WorkPointAtReference, &edges);
    let side = part.face([2.0, 0.5, 1.0], [1.0, 0.0, 0.0]);
    let face = [("face", selected([&side]))];
    let of_face = make(&mut part, Kind::WorkPointAtReference, &face);
    assert_point(&mut part, of_loop, [1.5, 0.5, 2.0]);
    assert_point(&mut part, of_face, [2.0, 0.5, 1.0]);
    raise_box(&mut part);
    let mut part = reopened(&part);
    assert_point(&mut part, of_loop, [1.5, 0.5, 3.0]);
    assert_point(&mut part, of_face, [2.0, 0.5, 1.5]);
}

#[test]
fn a_point_is_where_an_axis_meets_a_face() {
    let mut part = box_part();
    let start = [("x", typed("15 mm")), ("y", typed("5 mm"))];
    make(&mut part, Kind::WorkPointCoordinates, &start);
    let through = format!("point/{}", newest(&part).0);
    let line = [("axis", selected([Z])), ("point", selected([&through]))];
    let axis = make(&mut part, Kind::WorkAxisFromGeometry, &line);
    let axis = format!("axis/{}", axis.0);
    let top = part.face([1.5, 0.5, 2.0], UP);
    let values = [("face", selected([&top])), ("axis", selected([&axis]))];
    let point = make(&mut part, Kind::WorkPointIntersection, &values);
    assert_point(&mut part, point, [1.5, 0.5, 2.0]);
    raise_box(&mut part);
    assert_point(&mut part, point, [1.5, 0.5, 3.0]);
    let beside = [("face", selected([&top])), ("axis", selected([Z]))];
    part.assert_panel_refused(Kind::WorkPointIntersection, &beside, "common points");
}

#[test]
fn the_nearest_point_selects_where_an_arc_meets_a_plane() {
    let (mut part, _) = round_part();
    let arc = part.edge([2.0 - FILLET_GAP, 1.0 - FILLET_GAP, 2.0]);
    let plane = [("x", typed("0 mm")), ("y", typed("9 mm"))];
    make(&mut part, Kind::WorkPointCoordinates, &plane);
    let height = format!("point/{}", newest(&part).0);
    let level = [
        ("base_plane", selected(["origin/plane/xz"])),
        ("point", selected([&height])),
    ];
    let level = make(&mut part, Kind::WorkPlaneParallelThroughPoint, &level);
    let level = format!("plane/{}", level.0);
    let values = [
        ("planes", selected([&level])),
        ("edge", selected([&arc])),
        ("near", selected(["2,1,2"])),
    ];
    let point = make(&mut part, Kind::WorkPointIntersection, &values);
    let along = (0.25f64.powi(2) - 0.15f64.powi(2)).sqrt();
    assert_point(&mut part, point, [1.75 + along, 0.9, 2.0]);
    let mut part = reopened(&part);
    assert_point(&mut part, point, [1.75 + along, 0.9, 2.0]);
}

#[test]
fn a_nearest_point_needs_a_curve_with_a_plane_or_a_face() {
    let mut part = box_part();
    let values = [("axis", selected([X, Z])), ("near", selected(["1,0,0"]))];
    part.assert_panel_refused(
        Kind::WorkPointIntersection,
        &values,
        "a nearest point is only",
    );
    let lines = json!({ "kind": "two-lines", "refs": [X, Z], "proximity": [1.0, 0.0, 0.0] });
    let refused = part.request(METHOD_WORK_POINTS_CREATE, &lines).unwrap_err();
    assert!(refused.contains("proximity"), "{refused}");
}

#[test]
fn an_axis_is_normal_to_a_round_face_and_follows_it() {
    let (mut part, round) = round_part();
    let at = [2.0 - FILLET_GAP, 1.0 - FILLET_GAP, 0.5];
    let place = at.map(|value| typed(&format!("{value} cm")));
    let [x, y, z] = place;
    make(
        &mut part,
        Kind::WorkPointCoordinates,
        &[("x", x), ("y", y), ("z", z)],
    );
    let point = format!("point/{}", newest(&part).0);
    let values = [("face", selected([&round])), ("point", selected([&point]))];
    let axis = make(&mut part, Kind::WorkAxisFromGeometry, &values);
    assert_axis(&mut part, axis, at, [HALF, HALF, 0.0]);
    let mut part = reopened(&part);
    assert_axis(&mut part, axis, at, [HALF, HALF, 0.0]);
    let top = part.face([1.5, 0.5, 2.0], UP);
    let change = json!({ "id": axis.0, "args": { "refs": [point, top] } });
    // The fillet changes the center of the top, thus only the normal finds the face.
    part.request(METHOD_FEATURES_EDIT, &change).unwrap();
    assert_axis(&mut part, axis, at, UP);
}

#[test]
fn a_point_without_its_face_names_the_lost_feature() {
    let (mut part, round) = round_part();
    let fillet = newest(&part);
    let point = make(
        &mut part,
        Kind::WorkPointAtReference,
        &[("face", selected([&round]))],
    );
    part.doc.set_suppressed(fillet, true).unwrap();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let cause = evaluated.datum_point(point).unwrap_err();
    let reason = evaluated.datum_reason(point, &cause);
    assert!(reason.contains("Fillet"), "{reason}");
}

/// A part with a scan of three points, the second at (1, 2, 3) cm.
fn scanned_part() -> Fixture {
    let mut part = fixture();
    let scan = b"0 0 0\n10 20 30\n50 0 0\n".to_vec();
    part.doc
        .attach_point_cloud("Scan, 1", "a.xyz", scan)
        .unwrap();
    part
}

fn change_scan(part: &mut Fixture, method: &str, body: &serde_json::Value) {
    let reply = part.doc.edit_point_clouds(method, &body.to_string());
    reply.expect(method).unwrap();
}

#[test]
fn a_point_on_a_scan_follows_the_scale_and_the_file() {
    let mut part = scanned_part();
    let on_scan = [("reference", selected(["cloud:1:Scan, 1"]))];
    let point = make(&mut part, Kind::WorkPointAtReference, &on_scan);
    assert_point(&mut part, point, [1.0, 2.0, 3.0]);
    let double = json!({ "name": "Scan, 1", "scale": 2.0 });
    change_scan(&mut part, "pointClouds.setScale", &double);
    assert_point(&mut part, point, [2.0, 4.0, 6.0]);
    let mut part = reopened(&part);
    assert_point(&mut part, point, [2.0, 4.0, 6.0]);
    let other = json!({ "id": point.0, "args": { "refs": ["cloud:2:Scan, 1"] } });
    part.request(METHOD_FEATURES_EDIT, &other).unwrap();
    assert_point(&mut part, point, [10.0, 0.0, 0.0]);
}

#[test]
fn a_point_without_its_scan_tells_which_scan_is_necessary() {
    let mut part = scanned_part();
    let near = json!({ "kind": "cloud-point", "refs": ["Scan, 1"], "at": [1.1, 2.0, 3.0] });
    part.request(METHOD_WORK_POINTS_CREATE, &near).unwrap();
    let point = newest(&part);
    assert_point(&mut part, point, [1.0, 2.0, 3.0]);
    change_scan(
        &mut part,
        "pointClouds.delete",
        &json!({ "name": "Scan, 1" }),
    );
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let cause = evaluated.datum_point(point).unwrap_err();
    let reason = evaluated.datum_reason(point, &cause);
    assert!(reason.contains("Scan, 1"), "{reason}");
    let beside = [("reference", selected(["cloud:9:Scan, 1"]))];
    part.assert_panel_refused(Kind::WorkPointAtReference, &beside, "Scan, 1");
}

#[test]
fn a_click_on_a_scan_point_gives_its_number() {
    let mut part = scanned_part();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let line = [[1.0, 2.0, 9.0], [0.0, 0.0, -1.0]];
    let all = [([0.0, 100.0], false)];
    let item = evaluated.pick_item(&part.doc, SelectorKind::Vertex, line, &all, [0.1, 0.0]);
    assert_eq!(item.unwrap().as_deref(), Some("cloud:1:Scan, 1"));
}
