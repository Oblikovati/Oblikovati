// SPDX-License-Identifier: GPL-2.0-only
//! A drawing view shows the edges that a viewer sees: no seams, and tangent edges on request.

use super::{EvaluatedPart, evaluated_tests::extruded};
use crate::DrawingProjectionFrame;
use oblikovati_foundation::PlanarCurve;
use serde_json::{Value, json};

const IDENTITY: [f64; 16] = [
    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
];

/// The places of the upright lines of a view along the Y axis.
fn upright_lines(profile: Value, tangent_edges: bool) -> Vec<f64> {
    let (mut part, ..) = extruded(profile, 3.0);
    let part = crate::PartEvaluationService::new().evaluate(&mut part);
    let frame = DrawingProjectionFrame {
        origin: [0.0; 3],
        normal: [0.0, -1.0, 0.0],
        x_direction: [1.0, 0.0, 0.0],
    };
    let parts = [(&part.unwrap(), IDENTITY)];
    let curves = EvaluatedPart::transformed_hlr_curves(&parts, frame, tangent_edges, 0.01);
    let upright = |curve: &PlanarCurve| match curve {
        // tol:test
        PlanarCurve::Segment { start, end } if (start[0] - end[0]).abs() < 1e-6 => Some(start[0]),
        _ => None,
    };
    let mut places: Vec<f64> = curves
        .unwrap()
        .iter()
        .flatten()
        .filter_map(upright)
        .collect();
    places.sort_by(f64::total_cmp);
    // tol:test
    places.dedup_by(|a, b| (*a - *b).abs() < 1e-6);
    places
}

fn profile(mut own: Value) -> Value {
    let rest = json!({"version": 5, "constraints": [], "construction_curves": [],
        "centerlines": [], "dimension_placements": []});
    let own = own.as_object_mut().unwrap();
    own.extend(rest.as_object().unwrap().clone());
    json!(own)
}

fn assert_places(found: &[f64], expected: &[f64]) {
    let near = found
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < 1e-6); // tol:test
    assert!(
        found.len() == expected.len() && near,
        "{found:?} != {expected:?}"
    );
}

#[test]
fn a_cylinder_shows_its_outline_and_not_its_seam() {
    let circle = || {
        profile(
            json!({"points": [{"id": 1, "position": [0.0, 0.0]}], "lines": [], "arcs": [],
            "circles": [{"id": 2, "center": 1, "radius": 1.0}], "entity_order": [1, 2]}),
        )
    };
    for tangent_edges in [false, true] {
        assert_places(&upright_lines(circle(), tangent_edges), &[-1.0, 1.0]);
    }
}

/// A slot of 4 x 2: two lines that are tangent to two half circles.
#[test]
fn the_edges_between_tangent_faces_are_a_choice() {
    let slot = || {
        profile(json!({
            "points": [
                {"id": 1, "position": [-1.0, -1.0]}, {"id": 2, "position": [1.0, -1.0]},
                {"id": 3, "position": [1.0, 1.0]}, {"id": 4, "position": [-1.0, 1.0]},
                {"id": 5, "position": [1.0, 0.0]}, {"id": 6, "position": [-1.0, 0.0]}
            ],
            "lines": [{"id": 7, "endpoints": [1, 2]}, {"id": 8, "endpoints": [3, 4]}],
            "circles": [],
            "arcs": [
                {"id": 9, "center": 5, "start": 2, "end": 3, "counter_clockwise": true},
                {"id": 10, "center": 6, "start": 4, "end": 1, "counter_clockwise": true}
            ],
            "entity_order": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10]
        }))
    };
    assert_places(&upright_lines(slot(), false), &[-2.0, 2.0]);
    assert_places(&upright_lines(slot(), true), &[-2.0, -1.0, 1.0, 2.0]);
}
