// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::sketch::{
    PlanarConstraint, SketchConstraintId, SketchSpline2D, SketchSplineHandle2D, SketchSplineKind,
};
use oblikovati_api::types::SPLINE_FIT_SMOOTH;

const SPLINE: SketchEntityId = SketchEntityId(9);
const FIT: SketchSplineKind = SketchSplineKind::Fit {
    method: SPLINE_FIT_SMOOTH,
};

fn id(value: u64) -> SketchEntityId {
    SketchEntityId(value)
}

fn sketch(kind: SketchSplineKind) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (value, at) in [(1, [0.0, 0.0]), (2, [1.0, 1.0]), (3, [2.0, 0.0])] {
        sketch.add_defining_point(id(value), at).unwrap();
    }
    let points = vec![id(1), id(2), id(3)];
    let spline = SketchSpline2D::new(SPLINE, points, false, kind).unwrap();
    sketch.add_spline(spline).unwrap();
    sketch
}

fn at_place(index: usize) -> SketchSplineInsertion {
    SketchSplineInsertion {
        index,
        position: [0.5, 0.8],
        moved: vec![(id(2), [1.2, 0.9])],
    }
}

#[test]
fn an_inserted_point_goes_between_its_neighbors_and_moves_them() {
    let mut sketch = sketch(SketchSplineKind::Control);
    sketch
        .insert_spline_point(SPLINE, id(20), &at_place(1))
        .unwrap();
    let order = sketch.spline(SPLINE).unwrap().points().to_vec();
    assert_eq!(order, [id(1), id(20), id(2), id(3)]);
    assert_eq!(sketch.point(id(20)).unwrap().position, [0.5, 0.8]);
    assert_eq!(sketch.point(id(2)).unwrap().position, [1.2, 0.9]);
}

#[test]
fn a_handle_stays_on_its_fit_point() {
    let mut sketch = sketch(FIT);
    for (index, end) in [(0, 30), (1, 31)] {
        sketch.add_defining_point(id(end), [3.0, 3.0]).unwrap();
        let handle = SketchSplineHandle2D::new(SPLINE, index, id(end)).unwrap();
        sketch.add_spline_handle(handle).unwrap();
    }
    sketch
        .insert_spline_point(SPLINE, id(20), &at_place(1))
        .unwrap();
    assert_eq!(sketch.spline_handle(SPLINE, 0).unwrap().end(), id(30));
    assert_eq!(sketch.spline_handle(SPLINE, 2).unwrap().end(), id(31));
}

#[test]
fn a_refused_insertion_changes_nothing() {
    let mut sketch = sketch(FIT);
    let before = sketch.clone();
    for index in [0, 4] {
        let refused = sketch.insert_spline_point(SPLINE, id(20), &at_place(index));
        assert!(refused.unwrap_err().to_string().contains("expected 1 to 3"));
    }
    assert!(
        sketch
            .insert_spline_point(SPLINE, id(2), &at_place(1))
            .is_err()
    );
    assert_eq!(sketch, before);
}

#[test]
fn a_relation_or_another_curve_holds_a_vertex() {
    let mut sketch = sketch(SketchSplineKind::Control);
    assert!(sketch.spline_vertex_is_free(SPLINE, id(2)));
    sketch.add_line(id(40), [id(2), id(3)]).unwrap();
    assert!(!sketch.spline_vertex_is_free(SPLINE, id(2)));
    assert!(sketch.spline_vertex_is_free(SPLINE, id(1)));
    let points = [id(1), id(3)];
    let level = PlanarConstraint::Horizontal { points };
    sketch
        .add_constraint(SketchConstraintId(50), level)
        .unwrap();
    assert!(!sketch.spline_vertex_is_free(SPLINE, id(1)));
}
