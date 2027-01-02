// SPDX-License-Identifier: GPL-2.0-only
//! Smooth at the end of a control-vertex spline: the drawn curves have one curvature at the join.

use crate::{
    DocumentSketchId, DocumentSketches, SketchCodec, SketchPlane,
    kernel::planar_curve::{sample_planar_curvature, sketch::resolve_sketch_curve},
    parameter::ParameterCollection,
    sketch::{
        PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId, SketchPoint2D,
        SketchSpline2D, SketchSplineKind,
    },
    units::UnitsOfMeasure,
};
use oblikovati_api::types::SPLINE_FIT_CHORD;
use oblikovati_solve::nonlinear::SolveOptions;
use oblikovati_storage::RawDocumentPackage;

const FIT: SketchSplineKind = SketchSplineKind::Fit {
    method: SPLINE_FIT_CHORD,
};
const CONTROL: SketchSplineKind = SketchSplineKind::Control;
/// Curvatures in 1/cm; the solver stops before the last digits.
const SAME_CURVATURE: f64 = 1.0e-5; // tol:test
const JOIN: [f64; 2] = [2.0, 0.0];
const BEFORE: [[f64; 2]; 3] = [[0.0, 0.0], [1.0, 0.7], JOIN];
const AFTER: [[f64; 2]; 6] = [
    JOIN,
    [2.8, -0.9],
    [3.9, -0.4],
    [4.8, 0.6],
    [6.0, 0.9],
    [7.0, 0.0],
];

/// The spline `id` with its points at `id + 1` and up.
fn add(sketch: &mut Sketch2D, id: u64, kind: SketchSplineKind, places: &[[f64; 2]]) {
    let ids: Vec<_> = (id + 1..).take(places.len()).map(SketchEntityId).collect();
    for (point, place) in ids.iter().zip(places) {
        sketch.add_defining_point(*point, *place).unwrap();
    }
    let spline = SketchSpline2D::new(SketchEntityId(id), ids, false, kind).unwrap();
    sketch.add_spline(spline).unwrap();
}

fn curves() -> [SketchEntityId; 2] {
    [10, 20].map(SketchEntityId)
}

/// A first curve, and a control-vertex spline with `vertices` vertices that starts at its end.
fn joined(kind: SketchSplineKind, vertices: usize) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    add(&mut sketch, 10, kind, &BEFORE);
    add(&mut sketch, 20, CONTROL, &AFTER[..vertices]);
    let points = [13, 21].map(SketchEntityId);
    let relations = [
        PlanarConstraint::Coincident { points },
        PlanarConstraint::Smooth { curves: curves() },
    ];
    for (number, relation) in (1..).zip(relations) {
        let id = SketchConstraintId(number);
        sketch.add_constraint(id, relation).unwrap();
    }
    sketch
}

fn solved(sketch: &Sketch2D, held: &[SketchPoint2D]) -> Sketch2D {
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    let options = SolveOptions::default();
    let found = sketch.solve_preserving_smooth(&parameters, held, curves(), options);
    found.unwrap().expect("a smooth join")
}

/// The curvature vectors of the drawn curves at the join, from the kernel.
fn curvatures(sketch: &Sketch2D) -> [[f64; 2]; 2] {
    let stations = curves().map(|id| {
        let curve = resolve_sketch_curve(sketch, id).unwrap();
        sample_planar_curvature(&curve, 4).unwrap()
    });
    [stations[0].last(), stations[1].first()].map(|at| at.unwrap().curvature)
}

fn has_one_curvature(sketch: &Sketch2D, case: &str) {
    let [a, b] = curvatures(sketch);
    let gap = (a[0] - b[0]).hypot(a[1] - b[1]);
    assert!(
        gap < SAME_CURVATURE,
        "{case}: expected one curvature, got {a:?} and {b:?}"
    );
    assert!(a[0].hypot(a[1]) > 0.01, "{case}: expected a curved join");
}

#[test]
fn the_drawn_curves_have_one_curvature_at_the_join() {
    for kind in [FIT, CONTROL] {
        for vertices in 3..=AFTER.len() {
            let case = format!("{kind:?} and {vertices} vertices");
            has_one_curvature(&solved(&joined(kind, vertices), &[]), &case);
        }
    }
}

#[test]
fn a_moved_vertex_keeps_one_curvature_at_the_join() {
    for vertices in 4..=AFTER.len() {
        let mut sketch = solved(&joined(FIT, vertices), &[]);
        let id = SketchEntityId(23);
        let [x, y] = sketch.point(id).unwrap().position;
        sketch.set_position(id, [x + 0.2, y - 0.3]).unwrap();
        let held = [*sketch.point(id).unwrap()];
        has_one_curvature(&solved(&sketch, &held), &format!("{vertices} vertices"));
    }
}

/// The places in a file from before the correction do not agree with the relation.
#[test]
fn a_saved_sketch_opens_and_its_next_solve_makes_the_join_smooth() {
    let before = joined(FIT, AFTER.len());
    let mut sketches = DocumentSketches::default();
    let (id, plane) = (DocumentSketchId(1), SketchPlane::xy());
    sketches.add(id, "Sketch1", plane, before.clone()).unwrap();
    let empty = RawDocumentPackage::empty_container();
    let saved = SketchCodec::with_sketches(&empty, &sketches, 1, 40).unwrap();
    let opened = SketchCodec::restore_sketches(&saved).unwrap().sketches;
    let sketch = opened.sketches()[0].geometry();
    assert_eq!(*sketch, before);
    has_one_curvature(&solved(sketch, &[]), "a saved sketch");
}
