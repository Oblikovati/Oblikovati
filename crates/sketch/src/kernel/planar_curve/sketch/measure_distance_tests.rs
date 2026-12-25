// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn sketch_of(lines: &[[[f64; 2]; 2]], circles: &[([f64; 2], f64)]) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (index, ends) in (1..).zip(lines) {
        let points = [index * 10, index * 10 + 1].map(SketchEntityId);
        sketch.add_point(points[0], ends[0]).unwrap();
        sketch.add_point(points[1], ends[1]).unwrap();
        sketch.add_line(SketchEntityId(index), points).unwrap();
    }
    for (index, (center, radius)) in (5..).zip(circles) {
        let point = SketchEntityId(index * 10);
        sketch.add_point(point, *center).unwrap();
        let circle = SketchEntityId(index);
        sketch.add_circle(circle, point, *radius).unwrap();
    }
    sketch
}

fn distance(sketch: &Sketch2D, curves: [u64; 2]) -> f64 {
    let there = nearest_places(sketch, curves.map(SketchEntityId)).unwrap();
    let [first, second] = curves;
    let back = nearest_places(sketch, [second, first].map(SketchEntityId)).unwrap();
    assert!(
        (gap(&there) - gap(&back)).abs() < 1e-9,
        "{there:?} {back:?}"
    );
    gap(&there)
}

#[test]
fn two_curves_are_nearest_at_their_ends_between_them_or_where_they_cross() {
    let lines = [
        [[0.0, 0.0], [4.0, 0.0]],
        [[6.0, 3.0], [6.0, 7.0]],
        [[1.0, 2.0], [3.0, 2.0]],
        [[2.0, -1.0], [2.0, 1.0]],
    ];
    let circles = [([0.0, 5.0], 1.0), ([0.0, 5.0], 2.0), ([9.0, 5.0], 1.0)];
    let sketch = sketch_of(&lines, &circles);
    for (curves, expected) in [
        ([1, 2], 13f64.sqrt()),
        ([1, 3], 2.0),
        ([1, 4], 0.0),
        ([1, 5], 4.0),
        ([5, 6], 1.0),
        ([5, 7], 7.0),
        ([2, 7], 2.0),
    ] {
        let found = distance(&sketch, curves);
        assert!((found - expected).abs() < 1e-7, "{curves:?}: {found}");
    }
}
