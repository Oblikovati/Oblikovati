// SPDX-License-Identifier: GPL-2.0-only
//! Tests of the place of an edited distance (#4430).

use crate::{
    document_sketch::{DocumentSketchId, DocumentSketches},
    parameter::ParameterCollection,
    sketch::{
        DistanceMeasure, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId,
        SketchPlane,
    },
};
use oblikovati_api::types::USER_PARAM;
use oblikovati_solve::nonlinear::SolveOptions;

const SKETCH: DocumentSketchId = DocumentSketchId(1);
const POINTS: [SketchEntityId; 2] = [SketchEntityId(1), SketchEntityId(2)];
const START: [f64; 2] = [1.0, 2.0];

/// A segment of 3 cm in the direction (0.6, 0.8), which only its length holds.
fn segment(extra: Option<PlanarConstraint>) -> (DocumentSketches, ParameterCollection<u64>) {
    let mut parameters = ParameterCollection::new(Default::default());
    parameters
        .insert_expression(1, "length", USER_PARAM, "3 cm")
        .unwrap();
    let mut geometry = Sketch2D::default();
    geometry.add_point(POINTS[0], START).unwrap();
    geometry.add_point(POINTS[1], [2.8, 4.4]).unwrap();
    let length = PlanarConstraint::Distance {
        points: POINTS,
        measure: DistanceMeasure::Aligned,
        parameter: 1,
    };
    for (id, relation) in (1..).zip(std::iter::once(length).chain(extra)) {
        geometry
            .add_constraint(SketchConstraintId(id), relation)
            .unwrap();
    }
    let mut sketches = DocumentSketches::default();
    sketches
        .add(SKETCH, "Sketch1", SketchPlane::xy(), geometry)
        .unwrap();
    (sketches, parameters)
}

fn solved(sketches: &DocumentSketches, parameters: &ParameterCollection<u64>) -> DocumentSketches {
    let outcome = sketches.solve_pending(parameters, SolveOptions::default(), || false);
    assert!(outcome.report.reports.iter().all(|row| row.result.is_ok()));
    outcome.candidate
}

fn assert_ends(sketches: &DocumentSketches, expected: [[f64; 2]; 2]) {
    let geometry = sketches.get(SKETCH).unwrap().geometry();
    for (id, place) in POINTS.into_iter().zip(expected) {
        let now = geometry.point(id).unwrap().position;
        let gap = (now[0] - place[0]).hypot(now[1] - place[1]);
        assert!(gap < 1e-6, "point {id:?}: expected {place:?}, got {now:?}");
    }
}

#[test]
fn an_edited_distance_keeps_its_first_point_and_moves_the_other_one() {
    let (sketches, mut parameters) = segment(None);
    let sketches = solved(&sketches, &parameters);
    parameters.set_expression(1, "5 cm").unwrap();
    assert_ends(&solved(&sketches, &parameters), [START, [4.0, 6.0]]);
}

#[test]
fn a_fixed_second_point_lets_the_first_one_move() {
    let far = [2.8, 4.4];
    let fixed = PlanarConstraint::Fix {
        point: POINTS[1],
        position: far,
    };
    let (sketches, mut parameters) = segment(Some(fixed));
    let sketches = solved(&sketches, &parameters);
    parameters.set_expression(1, "5 cm").unwrap();
    assert_ends(&solved(&sketches, &parameters), [[-0.2, 0.4], far]);
}

#[test]
fn a_sketch_without_an_earlier_solve_has_no_edited_distance() {
    let (sketches, mut parameters) = segment(None);
    parameters.set_expression(1, "5 cm").unwrap();
    // The two ends share the change, because no edit tells which end the user holds.
    assert_ends(&solved(&sketches, &parameters), [[0.4, 1.2], [3.4, 5.2]]);
}
