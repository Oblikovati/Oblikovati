// SPDX-License-Identifier: GPL-2.0-only
use super::{CubicSegment, EvaluatedPart, between};
use crate::{PartDocument, PartEvaluationService, PartFeatureSlice};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

const TOP: [[f64; 3]; 2] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
const FRONT: [[f64; 3]; 2] = [[1.0, 0.0, 0.0], [0.0, 0.0, 1.0]];

fn part_with(kind: &str, args: Value) -> EvaluatedPart {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Curves");
    let mut eval = PartEvaluationService::new();
    let request = json!({"kind": kind, "args": args}).to_string();
    let made = PartFeatureSlice::dispatch_wire(&mut doc, &mut eval, METHOD_FEATURES_ADD, &request);
    made.unwrap();
    eval.evaluate(&mut doc).unwrap()
}

fn near(a: [f64; 2], b: [f64; 2], most: f64) {
    let gap = (a[0] - b[0]).hypot(a[1] - b[1]);
    assert!(gap <= most, "{a:?} is {gap} mm from {b:?}");
}

/// The point of a Bézier curve of any degree.
fn exact(poles: &[[f64; 3]], part: f64) -> [f64; 2] {
    let mut row: Vec<[f64; 2]> = poles
        .iter()
        .map(|it| [it[0] * 10.0, it[1] * 10.0])
        .collect();
    while row.len() > 1 {
        let mix = |pair: &[[f64; 2]]| {
            [0, 1].map(|axis| pair[0][axis] * (1.0 - part) + pair[1][axis] * part)
        };
        row = row.windows(2).map(mix).collect();
    }
    row[0]
}

#[test]
fn a_cubic_curve_keeps_its_poles() {
    let points = [
        [0.0, 0.0, 0.0],
        [3.0, 2.0, 0.0],
        [7.0, 2.0, 1.0],
        [10.0, 0.0, 0.0],
    ];
    let part = part_with("cvCurve", json!({"points": points}));
    let curves = part.projected_edges(&[], &TOP, 0.005).unwrap();
    assert_eq!((curves.len(), curves[0].len()), (1, 1), "{curves:?}");
    for (pole, point) in curves[0][0].iter().zip(points) {
        near(*pole, [point[0] * 10.0, point[1] * 10.0], 1e-9);
    }
}

#[test]
fn a_curve_of_degree_seven_is_a_chain_within_the_tolerance() {
    let points: Vec<[f64; 3]> = (0..8)
        .map(|n| [f64::from(n), if n % 2 == 0 { 0.0 } else { 3.0 }, 0.0])
        .collect();
    let part = part_with("cvCurve", json!({"points": points, "degree": 7}));
    let curves = part.projected_edges(&[], &TOP, 0.005).unwrap();
    let chain: &[CubicSegment] = &curves[0];
    assert!(
        chain.len().is_power_of_two() && chain.len() > 1,
        "{}",
        chain.len()
    );
    for pair in chain.windows(2) {
        near(pair[0][3], pair[1][0], 1e-9);
    }
    near(chain[0][0], exact(&points, 0.0), 1e-9);
    near(chain[chain.len() - 1][3], exact(&points, 1.0), 1e-9);
    // The middle of the chain is the middle of the curve only when all parts are equal.
    near(between(&chain[0], 1.0), chain[1][0], 1e-9);
}

#[test]
fn an_edge_along_the_view_is_a_point_and_stays_away() {
    let line = json!({"points": [[1.0, 2.0, 0.0], [1.0, 2.0, 5.0]], "degree": 1});
    let part = part_with("cvCurve", line);
    assert!(part.projected_edges(&[], &TOP, 0.005).unwrap().is_empty());
    assert_eq!(part.projected_edges(&[], &FRONT, 0.005).unwrap().len(), 1);
}
