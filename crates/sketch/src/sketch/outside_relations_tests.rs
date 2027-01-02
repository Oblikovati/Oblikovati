// SPDX-License-Identifier: GPL-2.0-only

use super::*;
use crate::sketch::LineRelation;

const FIRST: SketchEntityId = SketchEntityId(10);
const SECOND: SketchEntityId = SketchEntityId(11);
const THIRD: SketchEntityId = SketchEntityId(12);

/// Two lines with a common corner, and one line without a connection.
fn corner_and_line() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let places = [[0.0, 0.0], [2.0, 0.0], [2.0, 1.0], [5.0, 0.0], [6.0, 0.0]];
    for (id, place) in (1..).zip(places) {
        sketch
            .add_defining_point(SketchEntityId(id), place)
            .expect("a point");
    }
    for (line, ends) in [(FIRST, [1, 2]), (SECOND, [2, 3]), (THIRD, [4, 5])] {
        let ends = ends.map(SketchEntityId);
        sketch.add_line(line, ends).expect("a line");
    }
    sketch
}

fn relate(sketch: &mut Sketch2D, id: u64, relation: PlanarConstraint) {
    let id = SketchConstraintId(id);
    sketch.add_constraint(id, relation).expect("a relation");
}

fn perpendicular(lines: [SketchEntityId; 2]) -> PlanarConstraint {
    let relation = LineRelation::Perpendicular;
    PlanarConstraint::Lines { lines, relation }
}

#[test]
fn a_common_point_or_a_fixed_point_connects_a_curve() {
    let mut sketch = corner_and_line();
    assert!(sketch.is_connected_outside(&[FIRST]));
    assert!(!sketch.is_connected_outside(&[FIRST, SECOND]));
    assert!(!sketch.is_connected_outside(&[THIRD]));
    let fixed = PlanarConstraint::Fix {
        point: SketchEntityId(4),
        position: [5.0, 0.0],
    };
    relate(&mut sketch, 1, fixed);
    assert!(sketch.is_connected_outside(&[THIRD]));
}

#[test]
fn disconnect_keeps_the_relations_inside_the_selection() {
    let mut sketch = corner_and_line();
    relate(&mut sketch, 1, perpendicular([FIRST, SECOND]));
    relate(&mut sketch, 2, perpendicular([SECOND, THIRD]));
    let mut next = 20;
    let mut reserve = || {
        next += 1;
        Ok(SketchEntityId(next))
    };
    sketch
        .disconnect(&[FIRST, SECOND], &mut reserve)
        .expect("free lines");
    let left: Vec<_> = sketch.constraints().iter().map(|row| row.id.0).collect();
    assert_eq!(left, [1]);
    sketch
        .disconnect(&[FIRST], &mut reserve)
        .expect("a free line");
    assert!(sketch.constraints().is_empty());
    assert!(!sketch.is_connected_outside(&[FIRST]));
    let end = sketch.line(SECOND).expect("the other line").endpoints[0];
    assert_eq!(end, SketchEntityId(2), "the other line keeps its point");
}
