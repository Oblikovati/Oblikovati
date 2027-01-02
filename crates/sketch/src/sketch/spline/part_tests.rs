// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use oblikovati_api::types::SPLINE_FIT_SMOOTH;

const SPLINE: SketchEntityId = SketchEntityId(9);
const FIT: SketchSplineKind = SketchSplineKind::Fit {
    method: SPLINE_FIT_SMOOTH,
};
const RADIUS: f64 = 0.1;

fn id(value: u64) -> SketchEntityId {
    SketchEntityId(value)
}

fn sketch(kind: SketchSplineKind, closed: bool) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (value, at) in [(1, [0.0, 0.0]), (2, [2.0, 2.0]), (3, [4.0, 0.0])] {
        sketch.add_defining_point(id(value), at).unwrap();
    }
    let points = vec![id(1), id(2), id(3)];
    let spline = SketchSpline2D::new(SPLINE, points, closed, kind).unwrap();
    sketch.add_spline(spline).unwrap();
    sketch
}

fn part(index: usize) -> SplinePart {
    (SPLINE, index)
}

#[test]
fn a_polygon_segment_is_near_along_its_full_length() {
    let sketch = sketch(SketchSplineKind::Control, false);
    assert_eq!(sketch.spline_parts_near([1.0, 1.05], RADIUS), [part(0)]);
    assert_eq!(sketch.spline_parts_near([3.0, 1.0], RADIUS), [part(1)]);
    assert!(sketch.spline_parts_near([2.0, 0.0], RADIUS).is_empty());
    assert_eq!(
        sketch.spline_part_line(part(1)),
        Some([[2.0, 2.0], [4.0, 0.0]])
    );
    assert_eq!(sketch.spline_part_line(part(2)), None);
}

#[test]
fn a_closed_polygon_has_a_segment_to_its_start() {
    let sketch = sketch(SketchSplineKind::Control, true);
    assert_eq!(sketch.spline_parts_near([2.0, 0.0], RADIUS), [part(2)]);
}

#[test]
fn a_hidden_polygon_has_no_segments() {
    let mut sketch = sketch(SketchSplineKind::Control, false);
    sketch.set_spline_polygon_visible(SPLINE, false).unwrap();
    assert!(sketch.spline_parts_near([1.0, 1.0], RADIUS).is_empty());
    assert_eq!(sketch.spline_part_line(part(0)), None);
}

#[test]
fn only_the_ends_offer_a_handle_that_is_not_active() {
    let sketch = sketch(FIT, false);
    assert_eq!(sketch.spline_parts_near([0.0, 0.0], RADIUS), [part(0)]);
    assert_eq!(sketch.spline_parts_near([4.0, 0.0], RADIUS), [part(2)]);
    assert!(sketch.spline_parts_near([2.0, 2.0], RADIUS).is_empty());
    let [from, to] = sketch.spline_part_line(part(1)).unwrap();
    assert!((from[0] + to[0] - 4.0).abs() < 1.0e-9 && (from[1] + to[1] - 4.0).abs() < 1.0e-9);
}

#[test]
fn an_active_handle_is_near_along_its_line() {
    let mut sketch = sketch(FIT, false);
    sketch.activate_spline_handle_at(SPLINE, 1, id(20)).unwrap();
    let end = sketch.point(id(20)).unwrap().position;
    assert_eq!(sketch.spline_parts_near(end, RADIUS), [part(1)]);
    assert_eq!(sketch.spline_part_line(part(1)).unwrap()[1], end);
}
