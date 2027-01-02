// SPDX-License-Identifier: GPL-2.0-only
use super::super::test_args_fixture::{Fixture, fixture};
use super::*;
use oblikovati_api::wire::METHOD_FEATURES_GET;
use serde_json::{Value, json};

const CORNERS: [[f64; 3]; 4] = [
    [0.0, 0.0, 0.0],
    [10.0, 0.0, 0.0],
    [10.0, 10.0, 0.0],
    [0.0, 10.0, 0.0],
];

fn newest(part: &Fixture) -> FeatureId {
    part.doc.features().features().last().unwrap().id()
}

/// A square from four lines; the first identity is that of its first line.
fn square() -> (Fixture, [FeatureId; 4], FeatureId) {
    let mut part = fixture();
    let sides = [[0, 1], [3, 2], [0, 3], [1, 2]].map(|[start, end]| {
        let points = json!([CORNERS[start], CORNERS[end]]);
        part.add("keypointCurve", json!({"shape": "line", "points": points}));
        newest(&part)
    });
    let side = |index: usize| json!({ "featureId": sides[index].0 });
    let args = json!({"c0": side(0), "c1": side(1), "d0": side(2), "d1": side(3)});
    part.add("square", args);
    let surface = newest(&part);
    (part, sides, surface)
}

fn delete(part: &mut Fixture, id: FeatureId) -> Result<Value, String> {
    part.request(METHOD_FEATURES_DELETE, &json!({ "id": id.0 }))
}

fn health(part: &mut Fixture, id: FeatureId) -> String {
    let reply = part.request(METHOD_FEATURES_GET, &json!({ "id": id.0 }));
    let reply = reply.unwrap();
    reply["feature"]["health"]
        .as_str()
        .unwrap_or_default()
        .into()
}

/// The control points and the knots of the only face of `id`.
fn shape(part: &mut Fixture, id: FeatureId) -> String {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let face = evaluated.face_reference_keys(id).unwrap().remove(0);
    let face = crate::kernel::body_queries::hex_key(&face);
    let mut slots = evaluated.evaluation().ordered_body_slots();
    let index = slots.position(|((feature, _), _)| feature == id).unwrap();
    let face = evaluated.solid_face_geometry(index, &face, true).unwrap();
    serde_json::to_value(face).unwrap()["surface"].to_string()
}

fn keys(part: &mut Fixture, deleted: FeatureId) -> BodyKeys {
    body_keys(&part.eval.evaluate(&mut part.doc).unwrap(), deleted).unwrap()
}

#[test]
fn a_surface_keeps_its_body_and_its_keys_and_tells_that_an_input_is_gone() {
    let (mut part, sides, surface) = square();
    assert_eq!(health(&mut part, surface), "");
    let before = keys(&mut part, sides[0]);
    let place = shape(&mut part, surface);
    assert!(place.len() > 100, "{place}");
    delete(&mut part, sides[0]).unwrap();
    assert!(part.doc.features().get(sides[0]).is_err());
    assert_eq!(health(&mut part, surface), "History broken");
    assert_eq!(keys(&mut part, sides[0]), before);
    assert_eq!(shape(&mut part, surface), place);
    // The other inputs are free: their deletion changes nothing more.
    delete(&mut part, sides[1]).unwrap();
    assert_eq!(health(&mut part, surface), "History broken");
}

#[test]
fn a_curve_that_is_offset_from_a_deleted_curve_stays() {
    let mut part = fixture();
    let line = json!({"shape": "line", "points": [CORNERS[0], CORNERS[1]]});
    part.add("keypointCurve", line);
    let source = newest(&part);
    let args = json!({
        "curve": {"featureId": source.0}, "operation": "offset",
        "plane": "origin/plane/xy", "distance": "1 cm"
    });
    part.add("editCurve", args);
    let reader = newest(&part);
    let before = keys(&mut part, source);
    delete(&mut part, source).unwrap();
    assert_eq!(keys(&mut part, source), before);
    assert_eq!(health(&mut part, reader), "History broken");
}

#[test]
fn an_edit_of_the_output_keeps_the_mark() {
    let (mut part, sides, surface) = square();
    delete(&mut part, sides[0]).unwrap();
    let edit = json!({ "id": surface.0, "scalars": [{ "index": 0, "value": "2" }] });
    part.request(oblikovati_api::wire::METHOD_FEATURES_EDIT, &edit)
        .unwrap();
    assert_eq!(health(&mut part, surface), "History broken");
}

#[test]
fn a_changed_name_refuses_the_deletion() {
    let [before, after] = [vec![vec![1_u8]], vec![vec![2_u8]]];
    let slot = (FeatureId(7), 0);
    let [before, after] = [before, after].map(|keys| BodyKeys::from([(slot, keys)]));
    assert!(require_same_keys(FeatureId(3), &before, &before).is_ok());
    let refused = require_same_keys(FeatureId(3), &before, &after).unwrap_err();
    assert!(refused.to_string().contains("FeatureId(7)"), "{refused}");
}

fn distance(a: [f64; 3], b: [f64; 3]) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt()
}

const BENT: [[f64; 3]; 4] = [[0.0; 3], [1.0, 3.0, 0.0], [5.0, 3.0, 1.0], [9.0, 0.0, 0.0]];

/// The half of the length of the curve with the control points `BENT`, from many short lines.
fn middle_of_bent(offset: f64) -> [f64; 3] {
    let at = |step: u32| -> [f64; 3] {
        let (t, s) = (f64::from(step) / 2.0e4, 1.0 - f64::from(step) / 2.0e4);
        let parts = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
        std::array::from_fn(|i| (0..4).map(|k| parts[k] * BENT[k][i]).sum())
    };
    let step = |k: u32| distance(at(k + 1), at(k));
    let full: f64 = (0..20_000).map(step).sum();
    let mut passed = 0.0;
    let middle = (0..20_000).find(|k| {
        passed += step(*k);
        passed >= full / 2.0
    });
    let [x, y, z] = at(middle.unwrap());
    [x, y, z + offset]
}

fn assert_point(part: &mut Fixture, point: FeatureId, expected: [f64; 3]) {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let found = evaluated.datum_point(point).unwrap();
    let gap = distance(found, expected);
    assert!(gap < 1.0e-3, "{found:?}, expected {expected:?}"); // tol:test
}

/// A point at the middle of a free curve follows it. After the deletion of the curve it stays, and
/// it tells which object it lost until the user gives it a new place.
#[test]
fn a_point_on_a_deleted_curve_stays_and_names_the_curve() {
    use super::super::{PartFeatureKind, test_args_fixture::selected};
    let mut part = fixture();
    part.add("cvCurve", json!({"points": BENT, "degree": 3}));
    let curve = newest(&part);
    let edge = part.edges().remove(0).0;
    let picked = [("edge", selected([&edge]))];
    part.panel(PartFeatureKind::WorkPointFromGeometry, &picked);
    let point = newest(&part);
    assert_point(&mut part, point, middle_of_bent(0.0));
    let moved = BENT.map(|[x, y, z]| [x, y, z + 2.0]);
    let args = json!({"id": curve.0, "args": {"points": moved, "degree": 3}});
    part.request(oblikovati_api::wire::METHOD_FEATURES_EDIT, &args)
        .unwrap();
    assert_point(&mut part, point, middle_of_bent(2.0));
    part.doc.rename_feature(curve, "Rail").unwrap();
    assert_eq!(health(&mut part, point), "");
    delete(&mut part, curve).unwrap();
    assert!(part.doc.features().get(curve).is_err());
    assert_point(&mut part, point, middle_of_bent(2.0));
    let lost = "lost reference: Rail is deleted, and the point keeps its last place";
    assert_eq!(health(&mut part, point), lost);
    let points = part.request(oblikovati_api::wire::METHOD_WORK_POINTS_LIST, &json!({}));
    let row = points.unwrap()["points"][1].clone();
    assert_eq!(
        (&row["healthy"], &row["reason"]),
        (&json!(false), &json!(lost))
    );
    assert!(row["position"].is_array(), "{row}");
}

/// The center of a face is a different link than the middle of an edge.
#[test]
fn a_point_on_a_deleted_surface_stays_and_names_the_surface() {
    let (mut part, _, surface) = square();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let face = evaluated.face_reference_keys(surface).unwrap().remove(0);
    let face = format!("face:{}", crate::kernel::body_queries::hex_key(&face));
    let args = json!({"kind": "centroid", "refs": [face]});
    part.request(oblikovati_api::wire::METHOD_WORK_POINTS_CREATE, &args)
        .unwrap();
    let point = newest(&part);
    assert_point(&mut part, point, [5.0, 5.0, 0.0]);
    part.doc.rename_feature(surface, "Patch").unwrap();
    delete(&mut part, surface).unwrap();
    assert_point(&mut part, point, [5.0, 5.0, 0.0]);
    assert!(health(&mut part, point).contains("Patch is deleted"));
}
