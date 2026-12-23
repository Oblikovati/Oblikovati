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
    )
    .unwrap();
    assert!(neither.constraints.is_empty() && neither.dimensions.is_empty());
}
