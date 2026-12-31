// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::sketch::SketchSplitEdit;

/// A horizontal line through the center of a circle with the radius 1.
fn crossed_circle() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let id = SketchEntityId;
    for (point, at) in [(1, [-2.0, 0.0]), (2, [2.0, 0.0]), (3, [0.0, 0.0])] {
        sketch.add_defining_point(id(point), at).unwrap();
    }
    sketch.add_line(id(4), [id(1), id(2)]).unwrap();
    sketch.add_circle(id(5), id(3), 1.0).unwrap();
    sketch
}

#[test]
fn the_places_are_at_the_two_sides_of_the_picked_part() {
    let sketch = crossed_circle();
    let mut places = sketch.split_places([0.0, 1.02], 0.1);
    places.sort_by(|a, b| a[0].total_cmp(&b[0]));
    for (place, x) in places.iter().zip([-1.0, 1.0]) {
        assert!((place[0] - x).hypot(place[1]) < 1e-6, "{place:?}");
    }
    assert_eq!(places.len(), 2);
    let outer = sketch.split_places([1.5, 0.0], 0.1);
    assert_eq!(outer.len(), 1);
    let free = sketch.split_places([0.0, 3.0], 0.1);
    assert!(free.is_empty());
}

#[test]
fn a_curve_is_divided_only_after_the_edit() {
    let mut sketch = crossed_circle();
    let cuts = [[1.0, 0.0], [-1.0, 0.0]];
    assert!(!sketch.is_divided_at(&cuts));
    let edit = SketchSplitEdit::SplitCircle {
        circle: SketchEntityId(5),
        cuts,
    };
    let mut last = 100;
    let mut next = || {
        last += 1;
        Ok(SketchEntityId(last))
    };
    sketch.apply_split_edit(&edit, &mut next).unwrap();
    assert!(sketch.is_divided_at(&cuts));
    assert!(!sketch.is_divided_at(&[[2.0, 0.0]]));
}
