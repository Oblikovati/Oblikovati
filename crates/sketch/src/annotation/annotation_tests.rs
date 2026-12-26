// SPDX-License-Identifier: GPL-2.0-only
use super::anchors::on_round_curve;
use super::dimension_line::{MeasurementLine, measurement_line};
use super::placement::default_position;
use super::relation_marks::relation_mark;
use crate::sketch::{
    AngleTurn, DistanceMeasure, PlanarConstraint, Sketch2D, SketchConstraintId, SketchEntityId,
};
use std::f64::consts::FRAC_1_SQRT_2;

const ID: SketchConstraintId = SketchConstraintId(1);
const NEAR: f64 = 1.0e-9; // tol:test-coordinates

fn entity(id: u64) -> SketchEntityId {
    SketchEntityId(id)
}

fn sketch_with_points(points: &[[f64; 2]]) -> Sketch2D {
    let mut sketch = Sketch2D::default();
    for (id, at) in (1..).zip(points) {
        sketch.add_point(entity(id), *at).unwrap();
    }
    sketch
}

fn line_for(sketch: &mut Sketch2D, relation: PlanarConstraint, label: [f64; 2]) -> MeasurementLine {
    sketch.add_constraint(ID, relation).unwrap();
    measurement_line(sketch, ID, label).expect("measurement line")
}

fn assert_line(actual: [[f64; 2]; 2], expected: [[f64; 2]; 2]) {
    let mut pairs = actual.iter().flatten().zip(expected.iter().flatten());
    let near = pairs.all(|(a, b)| (a - b).abs() < NEAR);
    assert!(near, "{actual:?} != {expected:?}");
}

fn distance(measure: DistanceMeasure) -> PlanarConstraint {
    PlanarConstraint::Distance {
        points: [entity(1), entity(2)],
        measure,
        parameter: 9,
    }
}

#[test]
fn a_distance_line_goes_through_its_label() {
    for (measure, label, expected) in [
        (DistanceMeasure::Horizontal, [1., 6.], [[0., 6.], [3., 6.]]),
        (DistanceMeasure::Vertical, [6., 1.], [[6., 0.], [6., 4.]]),
        (DistanceMeasure::Aligned, [-4., 3.], [[-4., 3.], [-1., 7.]]),
    ] {
        let mut sketch = sketch_with_points(&[[0., 0.], [3., 4.]]);
        let shape = line_for(&mut sketch, distance(measure), label);
        assert_line(shape.line, expected);
        assert_eq!(shape.witnesses, Some([[0., 0.], [3., 4.]]));
    }
}

#[test]
fn equal_points_have_no_aligned_line() {
    let mut sketch = sketch_with_points(&[[1., 1.], [1., 1.]]);
    let relation = distance(DistanceMeasure::Aligned);
    sketch.add_constraint(ID, relation).unwrap();
    assert_eq!(measurement_line(&sketch, ID, [2., 2.]), None);
}

fn quarter_arc(counter_clockwise: bool) -> Sketch2D {
    let mut sketch = sketch_with_points(&[[0., 0.], [4., 0.], [0., 4.]]);
    let ends = [entity(2), entity(3)];
    sketch
        .add_arc(entity(4), entity(1), ends, counter_clockwise)
        .unwrap();
    sketch
}

#[test]
fn a_radius_leader_ends_on_the_arc() {
    let radius = || PlanarConstraint::Radius {
        curve: entity(4),
        parameter: 9,
    };
    let diagonal = 4. * FRAC_1_SQRT_2;
    // The label at the lower left is beside the opening, thus the leader goes to the arc middle.
    for label in [[6., 6.], [-6., -6.]] {
        let shape = line_for(&mut quarter_arc(true), radius(), label);
        assert_line(shape.line, [[diagonal; 2], label]);
    }
    let shape = line_for(&mut quarter_arc(false), radius(), [-6., -6.]);
    assert_line(shape.line, [[-diagonal; 2], [-6., -6.]]);
}

#[test]
fn a_diameter_line_goes_through_the_centre() {
    let mut sketch = sketch_with_points(&[[1., 1.]]);
    sketch.add_circle(entity(2), entity(1), 2.).unwrap();
    let relation = PlanarConstraint::Diameter {
        curve: entity(2),
        parameter: 9,
    };
    let shape = line_for(&mut sketch, relation, [6., 1.]);
    assert_line(shape.line, [[-1., 1.], [6., 1.]]);
    assert_eq!(default_position(&sketch, ID), Some([3.8, 3.8]));
}

/// The line is square to the witnesses, and it is at the side of the label.
#[test]
fn a_radius_of_an_ellipse_goes_from_the_center_to_the_end_of_the_axis() {
    let ellipse = entity(2);
    for (relation, label, expected, end) in [
        (
            PlanarConstraint::EllipseRadius {
                ellipse,
                parameter: 9,
            },
            [-2., 5.],
            [[1., 5.], [-3., 5.]],
            [-3., 1.],
        ),
        (
            PlanarConstraint::EllipseMinorRadius {
                ellipse,
                parameter: 9,
            },
            [8., 2.],
            [[8., 1.], [8., 3.]],
            [1., 3.],
        ),
    ] {
        let mut sketch = sketch_with_points(&[[1., 1.]]);
        sketch
            .add_ellipse_xy(ellipse, entity(1), [1., 0.], [4., 2.])
            .unwrap();
        let shape = line_for(&mut sketch, relation, label);
        assert_line(shape.line, expected);
        assert_line(shape.witnesses.expect("witnesses"), [[1., 1.], end]);
    }
}

#[test]
fn an_angle_line_stays_in_the_sector_of_its_label() {
    let corners = [[0., 0.], [5., 0.], [0., 0.], [0., 5.]];
    let mut sketch = sketch_with_points(&corners);
    let lines = [entity(5), entity(6)];
    sketch.add_line(lines[0], [entity(1), entity(2)]).unwrap();
    sketch.add_line(lines[1], [entity(3), entity(4)]).unwrap();
    let relation = PlanarConstraint::Angle {
        lines,
        parameter: 9,
        turn: AngleTurn::CounterClockwise,
        supplement: false,
    };
    sketch.add_constraint(ID, relation).unwrap();
    for (label, expected) in [
        ([3., 4.], [[5., 0.], [0., 5.]]),
        ([-3., 4.], [[-5., 0.], [0., 5.]]),
        ([3., -4.], [[5., 0.], [0., -5.]]),
    ] {
        let shape = measurement_line(&sketch, ID, label).expect("angle line");
        assert_line(shape.line, expected);
        assert_on_arc(&shape, [0., 0.], label);
    }
}

/// Two lines whose middles are in the sector of 150 degrees; the measured angle is the other one.
#[test]
fn a_label_without_a_place_is_in_the_sector_of_the_measured_angle() {
    let (sin, cos) = 30_f64.to_radians().sin_cos();
    let ends = [[0., 0.], [6., 0.], [-6. * cos, -6. * sin], [0., 0.]];
    for (supplement, wanted) in [(false, 30_f64), (true, 150_f64)] {
        let mut sketch = sketch_with_points(&ends);
        let lines = [entity(5), entity(6)];
        sketch.add_line(lines[0], [entity(1), entity(2)]).unwrap();
        sketch.add_line(lines[1], [entity(3), entity(4)]).unwrap();
        let relation = PlanarConstraint::Angle {
            lines,
            parameter: 9,
            turn: AngleTurn::CounterClockwise,
            supplement,
        };
        sketch.add_constraint(ID, relation).unwrap();
        let label = default_position(&sketch, ID).expect("label place");
        let shape = measurement_line(&sketch, ID, label).expect("angle line");
        let [a, b] = shape.line;
        let size = (a[0] * b[1] - a[1] * b[0])
            .abs()
            .atan2(a[0] * b[0] + a[1] * b[1]);
        assert!((size - wanted.to_radians()).abs() < NEAR, "{shape:?}");
    }
}

/// The curved line stays on the circle through `label`, and one of its points is near the label.
fn assert_on_arc(shape: &MeasurementLine, center: [f64; 2], label: [f64; 2]) {
    let away = |at: [f64; 2], from: [f64; 2]| (at[0] - from[0]).hypot(at[1] - from[1]);
    let radius = away(label, center);
    let round = shape
        .bend
        .iter()
        .all(|at| (away(*at, center) - radius).abs() < NEAR);
    let gaps = shape.bend.iter().map(|at| away(*at, label));
    let gap = gaps.fold(f64::INFINITY, f64::min);
    assert!(round && gap < radius * 0.05, "{shape:?} for {label:?}");
}

#[test]
fn the_line_of_an_arc_length_follows_the_arc() {
    let mut sketch = sketch_with_points(&[[0., 0.], [2., 0.], [-2., 0.]]);
    let ends = [entity(2), entity(3)];
    sketch.add_arc(entity(4), entity(1), ends, true).unwrap();
    let relation = PlanarConstraint::ArcLength {
        arc: entity(4),
        parameter: 9,
    };
    let shape = line_for(&mut sketch, relation, [0., 5.]);
    assert_line(shape.line, [[5., 0.], [-5., 0.]]);
    assert_on_arc(&shape, [0., 0.], [0., 5.]);
}

#[test]
fn tangent_marks_stand_on_the_contact() {
    let mut sketch = sketch_with_points(&[[0., 0.], [-3., 2.], [3., 2.]]);
    sketch.add_circle(entity(4), entity(1), 2.).unwrap();
    let line = entity(5);
    sketch.add_line(line, [entity(2), entity(3)]).unwrap();
    let axis = [1., 0.];
    sketch
        .add_ellipse_xy(entity(6), entity(1), axis, [3., 2.])
        .unwrap();
    for curve in [entity(4), entity(6)] {
        let mut tangent = sketch.clone();
        tangent.add_line_tangent(ID, line, curve).unwrap();
        let mark = relation_mark(&tangent, &tangent.constraints()[0]).expect("mark");
        assert_eq!((mark.text, mark.related), ("T", vec![line, curve]));
        assert_line([mark.places[0]; 2], [[0., 2.]; 2]);
    }
}

#[test]
fn the_marks_of_two_concentric_curves_stand_apart() {
    let sketch = quarter_arc(true);
    let middle = 4. * FRAC_1_SQRT_2;
    let on_arc = on_round_curve(&sketch, entity(4), false).unwrap();
    assert_line([on_arc; 2], [[middle; 2]; 2]);

    let mut sketch = sketch_with_points(&[[0., 0.]]);
    sketch.add_circle(entity(2), entity(1), 1.).unwrap();
    let places = [false, true].map(|second| on_round_curve(&sketch, entity(2), second).unwrap());
    let side = FRAC_1_SQRT_2;
    assert_line(places, [[side, side], [-side, side]]);
}
