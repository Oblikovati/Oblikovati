// SPDX-License-Identifier: GPL-2.0-only
//! Which geometry counts as fixed.

use crate::sketch::{PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId as Id};
use std::collections::BTreeSet;

/// Line 3 between the points 1 and 2, circle 4 around point 1, and the free point 5.
fn sketch(relations: &[PlanarConstraint]) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, at) in [(1, [0.0, 0.0]), (2, [4.0, 3.0]), (5, [9.0, 9.0])] {
        sketch.add_point(Id(id), at).unwrap();
    }
    sketch.add_line(Id(3), [Id(1), Id(2)]).unwrap();
    sketch.add_circle(Id(4), Id(1), 2.0).unwrap();
    for (number, relation) in (1..).zip(relations) {
        let id = SketchConstraintId(number);
        sketch.add_constraint(id, relation.clone()).unwrap();
    }
    sketch
}

fn fix(point: u64, position: [f64; 2]) -> PlanarConstraint {
    PlanarConstraint::Fix {
        point: Id(point),
        position,
    }
}

fn is_fixed(sketch: &Sketch2D, entities: &[u64], references: &[u64]) -> bool {
    let entities: Vec<_> = entities.iter().copied().map(Id).collect();
    let references: BTreeSet<_> = references.iter().copied().map(Id).collect();
    sketch.has_only_fixed(&entities, &references)
}

#[test]
fn a_line_is_fixed_when_both_ends_are_fixed() {
    let one_end = sketch(&[fix(1, [0.0, 0.0])]);
    assert!(is_fixed(&one_end, &[1], &[]));
    assert!(!is_fixed(&one_end, &[3], &[]));
    let both_ends = sketch(&[fix(1, [0.0, 0.0]), fix(2, [4.0, 3.0])]);
    assert!(is_fixed(&both_ends, &[3, 1], &[]));
    assert!(!is_fixed(&both_ends, &[3, 5], &[]));
    assert!(!is_fixed(&both_ends, &[], &[]));
}

/// The center does not hold the radius.
#[test]
fn a_circle_with_a_fixed_center_is_not_fixed() {
    let center = sketch(&[fix(1, [0.0, 0.0])]);
    assert!(!is_fixed(&center, &[4], &[]));
    let circle = sketch(&[PlanarConstraint::FixCircle {
        circle: Id(4),
        center: [0.0, 0.0],
        radius: 2.0,
    }]);
    assert!(is_fixed(&circle, &[4], &[]));
}

/// Tangent to such a circle told that the sketch would be over-constrained (tangent-11).
#[test]
fn a_circle_with_a_fixed_center_and_a_size_is_fixed() {
    let size = PlanarConstraint::Diameter {
        curve: Id(4),
        parameter: 1,
    };
    let sized = sketch(&[fix(1, [0.0, 0.0]), size.clone()]);
    assert!(is_fixed(&sized, &[4], &[]));
    assert!(!is_fixed(&sketch(&[size]), &[4], &[]));
}

#[test]
fn a_reference_is_fixed_without_a_relation() {
    let free = sketch(&[]);
    assert!(!is_fixed(&free, &[1], &[]));
    assert!(is_fixed(&free, &[1], &[1]));
    assert!(is_fixed(&free, &[3], &[1, 2]));
}

#[test]
fn a_ground_relation_fixes_the_points_that_it_holds() {
    let points = [1, 2]
        .map(|id| *sketch(&[]).point(Id(id)).unwrap())
        .to_vec();
    let grounded = sketch(&[PlanarConstraint::Ground { points }]);
    assert!(is_fixed(&grounded, &[3], &[]));
}
