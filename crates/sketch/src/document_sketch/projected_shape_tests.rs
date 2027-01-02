// SPDX-License-Identifier: GPL-2.0-only
//! Projected shapes against closed forms: a plane with a tilt of 60 degrees about X halves Y.

use super::*;

const ID: SketchEntityId = SketchEntityId(9);

/// The target plane has a tilt about the X axis of the source plane.
fn tilted(degrees: f64) -> SketchPlane {
    let (sin, cos) = degrees.to_radians().sin_cos();
    let rule = Default::default();
    SketchPlane::new([0.0; 3], [1.0, 0.0, 0.0], [0.0, cos, sin], rule).unwrap()
}

fn shape(sketch: &Sketch2D, target: SketchPlane) -> ProjectedShape {
    let plane = SketchPlane::xy();
    let source = SketchToPlane {
        sketch,
        plane,
        target,
    };
    source.shape(ID).unwrap().unwrap()
}

fn with_points(places: &[Place]) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (index, place) in places.iter().enumerate() {
        let id = SketchEntityId(index as u64 + 1);
        sketch.add_defining_point(id, *place).unwrap();
    }
    sketch
}

fn near(a: Place, b: Place) -> bool {
    distance(a, b) < 1e-12
}

#[test]
fn a_circle_is_an_ellipse_with_the_cosine_of_the_tilt() {
    let mut sketch = with_points(&[[3.0, 4.0]]);
    sketch.add_circle(ID, SketchEntityId(1), 2.0).unwrap();
    let ProjectedShape::Ellipse(center, axis, radii) = shape(&sketch, tilted(60.0)) else {
        panic!("expected an ellipse");
    };
    assert!(near(center, [3.0, 2.0]), "{center:?}");
    assert!(near(radii, [2.0, 1.0]), "{radii:?}");
    assert!(near(axis, [1.0, 0.0]), "{axis:?}");
}

#[test]
fn a_circle_stays_a_circle_on_a_parallel_plane_and_is_a_line_from_its_side() {
    let mut sketch = with_points(&[[3.0, 4.0]]);
    sketch.add_circle(ID, SketchEntityId(1), 2.0).unwrap();
    let ProjectedShape::Circle { center, radius } = shape(&sketch, tilted(0.0)) else {
        panic!("expected a circle");
    };
    assert!(near(center, [3.0, 4.0]) && (radius - 2.0).abs() < 1e-12);
    let ProjectedShape::Line(ends) = shape(&sketch, tilted(90.0)) else {
        panic!("expected a line");
    };
    assert!(near(ends[0], [1.0, 0.0]) && near(ends[1], [5.0, 0.0]));
}

#[test]
fn an_ellipse_with_a_vertical_major_axis_becomes_a_circle_at_the_correct_tilt() {
    let mut sketch = with_points(&[[0.0, 0.0]]);
    let ellipse =
        crate::sketch::SketchEllipse2D::new(ID, SketchEntityId(1), [0.0, 1.0], [2.0, 1.0]);
    sketch.add_ellipse(ellipse.unwrap()).unwrap();
    let ProjectedShape::Circle { radius, .. } = shape(&sketch, tilted(60.0)) else {
        panic!("expected a circle");
    };
    assert!((radius - 1.0).abs() < 1e-12, "{radius}");
}

#[test]
fn an_arc_seen_from_the_other_side_turns_the_other_way() {
    let mut sketch = with_points(&[[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]);
    let [center, start, end] = [1, 2, 3].map(SketchEntityId);
    sketch.add_arc(ID, center, [start, end], true).unwrap();
    let ProjectedShape::Arc(places, counter_clockwise) = shape(&sketch, tilted(180.0)) else {
        panic!("expected an arc");
    };
    assert!(!counter_clockwise);
    assert!(near(places[2], [0.0, -1.0]), "{places:?}");
}

#[test]
fn an_arc_on_an_oblique_plane_is_a_spline_through_exact_points() {
    let mut sketch = with_points(&[[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0]]);
    let [center, start, end] = [1, 2, 3].map(SketchEntityId);
    sketch.add_arc(ID, center, [start, end], true).unwrap();
    let ProjectedShape::Spline(spline) = shape(&sketch, tilted(60.0)) else {
        panic!("expected a spline");
    };
    assert_eq!((spline.places.len(), spline.closed), (ARC_STEPS + 1, false));
    let on_ellipse = |[x, y]: &Place| (x * x + 4.0 * y * y - 1.0).abs() < 1e-12;
    assert!(spline.places.iter().all(on_ellipse), "{:?}", spline.places);
}

#[test]
fn a_spline_keeps_its_rule_and_its_tension() {
    let mut sketch = with_points(&[[0.0, 0.0], [1.0, 2.0], [3.0, 0.0]]);
    let kind = SketchSplineKind::Fit {
        method: oblikovati_api::types::SPLINE_FIT_SWEET,
    };
    let points = [1, 2, 3].map(SketchEntityId).to_vec();
    let spline = crate::sketch::SketchSpline2D::new(ID, points, false, kind).unwrap();
    sketch.add_spline(spline).unwrap();
    sketch.set_spline_tension(ID, 40).unwrap();
    let ProjectedShape::Spline(spline) = shape(&sketch, tilted(60.0)) else {
        panic!("expected a spline");
    };
    assert_eq!((spline.kind, spline.tension), (kind, 40));
    assert!(near(spline.places[1], [1.0, 1.0]), "{:?}", spline.places);
}

#[test]
fn places_on_one_line_are_a_line_and_no_place_is_no_shape() {
    let line = shape_of_places(&[[0.0, 0.0], [1.0, 1.0], [2.0, 2.0]]);
    assert_eq!(line, Some(ProjectedShape::Line([[0.0, 0.0], [2.0, 2.0]])));
    assert_eq!(shape_of_places(&[]), None);
}
