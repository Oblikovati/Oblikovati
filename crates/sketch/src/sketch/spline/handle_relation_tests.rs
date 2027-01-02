// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::sketch::{PlanarConstraint, SketchConstraintId, SketchSpline2D, SketchSplineKind};
use oblikovati_api::types::SPLINE_FIT_SMOOTH;

const SPLINE: SketchEntityId = SketchEntityId(9);
const END: SketchEntityId = SketchEntityId(20);
const RADIUS: f64 = 0.1;

fn id(value: u64) -> SketchEntityId {
    SketchEntityId(value)
}

/// A spline with an active handle at its second fit point (2, 2).
fn sketch() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (value, at) in [(1, [0.0, 0.0]), (2, [2.0, 2.0]), (3, [4.0, 0.0])] {
        sketch.add_defining_point(id(value), at).unwrap();
    }
    let kind = SketchSplineKind::Fit {
        method: SPLINE_FIT_SMOOTH,
    };
    let spline = SketchSpline2D::new(SPLINE, vec![id(1), id(2), id(3)], false, kind).unwrap();
    sketch.add_spline(spline).unwrap();
    sketch.activate_spline_handle_at(SPLINE, 1, END).unwrap();
    sketch
}

#[test]
fn both_sides_of_an_active_handle_lead_to_its_end() {
    let sketch = sketch();
    for at in [[1.5, 2.0], [2.5, 2.0]] {
        assert_eq!(sketch.handle_near(at, RADIUS), Some(END));
    }
    assert_eq!(sketch.handle_near([2.0, 3.0], RADIUS), None);
    // The end of the spline has a handle, but it is not active.
    assert_eq!(sketch.handle_near([0.0, 0.0], RADIUS), None);
    assert_eq!(sketch.handle_points(END), Some([id(2), END]));
    assert_eq!(sketch.handle_points(id(2)), None);
}

#[test]
fn a_handle_that_is_not_active_keeps_no_relation() {
    let mut sketch = sketch();
    let of_handle = PlanarConstraint::Horizontal {
        points: [id(2), END],
    };
    let of_points = PlanarConstraint::Horizontal {
        points: [id(1), id(3)],
    };
    for (number, relation) in [(1, of_handle), (2, of_points.clone())] {
        let number = SketchConstraintId(number);
        sketch.add_constraint(number, relation).unwrap();
    }
    assert!(sketch.remove_spline_handle(SPLINE, 1).unwrap());
    let kept: Vec<_> = sketch
        .constraints()
        .iter()
        .map(|row| &row.relation)
        .collect();
    assert_eq!(kept, [&of_points]);
}
