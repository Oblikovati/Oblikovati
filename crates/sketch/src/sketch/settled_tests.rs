// SPDX-License-Identifier: GPL-2.0-only

use super::super::{PlanarConstraint, SketchConstraintId, SketchEntityId};
use super::*;

/// Stretch-43: the certified move accepts 1e-10 cm.
#[test]
fn a_nearly_level_line_becomes_level() {
    let mut sketch = Sketch2D::default();
    let ends = [1, 2].map(SketchEntityId);
    let places = [[0.0, 8.938276930737116], [5.0, 8.938276931769037]];
    for (end, place) in ends.into_iter().zip(places) {
        sketch.add_defining_point(end, place).expect("a point");
    }
    let line = SketchEntityId(3);
    sketch.add_line(line, ends).expect("a line");
    let level = PlanarConstraint::LineHorizontal { line };
    let added = sketch.add_constraint(SketchConstraintId(1), level);
    added.expect("a level line");
    let parameters = ParameterCollection::new(Default::default());
    let solved = sketch.settled(&parameters, &[]);
    let [left, right] = ends.map(|end| solved.point(end).expect("a point").position[1]);
    assert!((left - right).abs() < 1.0e-10, "{left} {right}");
}
