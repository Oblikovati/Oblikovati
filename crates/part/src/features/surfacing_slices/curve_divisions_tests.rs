// SPDX-License-Identifier: GPL-2.0-only
//! A series of divisions leaves the pieces of the curve (#4405).
use crate::features::test_args_fixture::{Fixture, fixture};
use crate::kernel::body_queries::hex_key;
use serde_json::json;

fn edges(part: &mut Fixture) -> Vec<String> {
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let bodies = evaluated.evaluation().ordered_body_slots();
    let keys = bodies.flat_map(|(_, body)| body.edge_reference_keys(scope, guid).unwrap());
    keys.map(|key| hex_key(&key)).collect()
}

fn divide(part: &mut Fixture, edge: &str, cuts: &[f64]) {
    let mut curve = json!({ "referenceKey": edge });
    for at in cuts {
        let made = part.add("detach", json!({ "curve": curve, "at": at }));
        // The first piece of a division is the source of the next one.
        curve = json!({ "featureId": made["id"] });
    }
}

fn cv_curve(part: &mut Fixture, points: serde_json::Value) {
    let degree = points.as_array().unwrap().len() - 1;
    part.add("cvCurve", json!({ "degree": degree, "points": points }));
}

#[test]
fn an_s_curve_has_two_pieces() {
    let mut part = fixture();
    cv_curve(
        &mut part,
        json!([[0, 0, 0], [3, 2, 0], [6, -2, 0], [9, 0, 0]]),
    );
    let keys = edges(&mut part);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let cuts = evaluated.inflection_divisions(&keys).unwrap();
    assert_eq!(cuts.len(), 1);
    assert!((cuts[0][0] - 0.5).abs() < 1e-9, "{cuts:?}");
    divide(&mut part, &keys[0], &cuts[0]);
    assert_eq!(part.body_count(), 2);
}

#[test]
fn a_line_with_two_crossings_has_three_pieces() {
    let mut part = fixture();
    cv_curve(&mut part, json!([[0, 0, 0], [8, 0, 0]]));
    cv_curve(&mut part, json!([[2, -1, 0], [2, 3, 0]]));
    cv_curve(&mut part, json!([[6, -1, 0], [6, 3, 0]]));
    let keys = edges(&mut part);
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let cuts = evaluated.crossing_divisions(&keys).unwrap();
    assert_eq!(cuts.iter().map(Vec::len).collect::<Vec<_>>(), [2, 1, 1]);
    for (key, cuts) in keys.iter().zip(&cuts) {
        divide(&mut part, key, cuts);
    }
    assert_eq!(part.body_count(), 7);
}

#[test]
fn an_edge_that_is_no_curve_is_refused() {
    let mut part = fixture();
    let evaluated = part.eval.evaluate(&mut part.doc).unwrap();
    let refusal = evaluated.crossing_divisions(&["00".into()]).unwrap_err();
    assert!(refusal.contains("expected a curve"), "{refusal}");
}
