// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn single_circle_sketch(radius_working: f64) -> (Sketch2D, SketchEntityId) {
    let mut sketch = Sketch2D::default();
    let center = SketchEntityId(1);
    let circle = SketchEntityId(2);
    sketch.add_point(center, [0.0, 0.0]).unwrap();
    sketch.add_circle(circle, center, radius_working).unwrap();
    (sketch, circle)
}

fn free_horizontal_line_sketch() -> (Sketch2D, SketchEntityId) {
    let mut sketch = Sketch2D::default();
    let a = SketchEntityId(1);
    let b = SketchEntityId(2);
    let line = SketchEntityId(3);
    sketch.add_point(a, [-10.3257, 0.0]).unwrap();
    sketch.add_point(b, [10.3257, 0.0]).unwrap();
    sketch.add_line(line, [a, b]).unwrap();
    (sketch, line)
}

#[test]
fn single_circle_plans_diameter_and_no_constraints() {
    let (sketch, _circle) = single_circle_sketch(0.09045);
    let units = UnitsOfMeasure::default();
    let plan = plan_auto_dimension(
        &sketch,
        &AutoDimensionOptions {
            curves: Vec::new(),
            dimensions: true,
            constraints: true,
        },
        &units,
        &ParameterCollection::new(UnitsOfMeasure::default()),
    )
    .unwrap();
    assert!(plan.constraints.is_empty());
    assert_eq!(plan.dimensions.len(), 1);
    assert_eq!(plan.dimensions[0].expression, "1.809 mm");
}

#[test]
fn free_horizontal_line_plans_horizontal_and_length_dimension() {
    let (sketch, line) = free_horizontal_line_sketch();
    let units = UnitsOfMeasure::default();
    let plan = plan_auto_dimension(
        &sketch,
        &AutoDimensionOptions {
            curves: Vec::new(),
            dimensions: true,
            constraints: true,
        },
        &units,
        &ParameterCollection::new(UnitsOfMeasure::default()),
    )
    .unwrap();
    assert_eq!(
        plan.constraints,
        vec![SketchGeometricConstraintCreation::Relation(
            PlanarConstraint::LineHorizontal { line }
        )]
    );
    assert_eq!(plan.dimensions.len(), 1);
    assert_eq!(plan.dimensions[0].expression, "206.514 mm");
}

#[test]
fn options_filter_dimensions_and_constraints_independently() {
    let (sketch, _circle) = single_circle_sketch(0.09045);
    let units = UnitsOfMeasure::default();
    let constraints_only = plan_auto_dimension(
        &sketch,
        &AutoDimensionOptions {
            curves: Vec::new(),
            dimensions: false,
            constraints: true,
        },
        &units,
        &ParameterCollection::new(UnitsOfMeasure::default()),
    )
    .unwrap();
    assert!(constraints_only.constraints.is_empty() && constraints_only.dimensions.is_empty());
    let neither = plan_auto_dimension(
        &sketch,
        &AutoDimensionOptions {
            curves: Vec::new(),
            dimensions: false,
            constraints: false,
        },
        &units,
        &ParameterCollection::new(UnitsOfMeasure::default()),
    )
    .unwrap();
    assert!(neither.constraints.is_empty() && neither.dimensions.is_empty());
}

/// Four lines that share their corners, in the order bottom, right, top, left.
fn rectangle_sketch() -> Sketch2D {
    let mut sketch = Sketch2D::default();
    let corners = [[0.0, 0.0], [4.0, 0.0], [4.0, 2.0], [0.0, 2.0]];
    for (id, corner) in (1..).zip(corners) {
        sketch.add_point(SketchEntityId(id), corner).unwrap();
    }
    for side in 0..4 {
        let ends = [SketchEntityId(side + 1), SketchEntityId((side + 1) % 4 + 1)];
        sketch.add_line(SketchEntityId(side + 5), ends).unwrap();
    }
    sketch
}

fn plan_all(sketch: &Sketch2D, curves: Vec<SketchEntityId>) -> AutoDimensionPlan {
    let options = AutoDimensionOptions {
        curves,
        dimensions: true,
        constraints: true,
    };
    let parameters = ParameterCollection::new(UnitsOfMeasure::default());
    plan_auto_dimension(sketch, &options, &UnitsOfMeasure::default(), &parameters).unwrap()
}

/// Opposite sides of a rectangle have the same length, thus a third length over-constrains it.
#[test]
fn a_rectangle_gets_four_directions_and_two_lengths() {
    let plan = plan_all(&rectangle_sketch(), Vec::new());
    assert_eq!(plan.constraints.len(), 4);
    let sizes = plan
        .dimensions
        .iter()
        .map(|entry| entry.expression.as_str());
    assert_eq!(sizes.collect::<Vec<_>>(), ["40 mm", "20 mm"]);
}

#[test]
fn only_the_selected_curves_get_additions() {
    let plan = plan_all(&rectangle_sketch(), vec![SketchEntityId(6)]);
    assert_eq!(plan.constraints.len(), 1);
    assert_eq!(plan.dimensions[0].expression, "20 mm");
    assert_eq!(plan.dimensions.len(), 1);
}
