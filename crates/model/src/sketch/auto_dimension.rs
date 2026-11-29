// SPDX-License-Identifier: GPL-2.0-only
//! Automatic dimensional and geometric constraint planning for 2D sketches.
use super::{
    DistanceMeasure, MeasuredDimensionOperands, PlanarConstraint, Sketch2D, SketchConstraintId,
    SketchDimensionalConstraintCreation, SketchEntityId, SketchError,
    SketchGeometricConstraintCreation,
};
use crate::{
    quantity::{Dimension, Quantity},
    units::UnitsOfMeasure,
};

/// User-selected scope and generation flags for Auto Dimension.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AutoDimensionOptions {
    pub curves: Vec<SketchEntityId>,
    pub dimensions: bool,
    pub constraints: bool,
}

/// One planned dimensional constraint produced by Auto Dimension.
#[derive(Clone, Debug, PartialEq)]
pub struct AutoDimensionEntry {
    pub operands: SketchDimensionalConstraintCreation,
    pub expression: String,
    pub text_point: [f64; 2],
}

/// Ordered geometric and dimensional additions to apply in one transaction.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AutoDimensionPlan {
    pub constraints: Vec<SketchGeometricConstraintCreation>,
    pub dimensions: Vec<AutoDimensionEntry>,
}

impl AutoDimensionPlan {
    /// True when neither geometric nor dimensional additions are planned.
    /// Example: `assert!(AutoDimensionPlan::default().is_empty());`.
    pub fn is_empty(&self) -> bool {
        self.constraints.is_empty() && self.dimensions.is_empty()
    }
}

/// Plan automatic geometric constraints and dimensions for the target curves in a sketch.
/// Example: `let plan = plan_auto_dimension(&sketch, &options, &units)?;`.
pub fn plan_auto_dimension(
    geometry: &Sketch2D,
    options: &AutoDimensionOptions,
    units: &UnitsOfMeasure,
) -> Result<AutoDimensionPlan, SketchError> {
    let mut plan = AutoDimensionPlan::default();
    if !options.dimensions && !options.constraints {
        return Ok(plan);
    }
    let targets = target_curves(geometry, &options.curves);
    if options.constraints {
        collect_geometric_constraints(geometry, &targets, &mut plan.constraints)?;
    }
    if options.dimensions {
        collect_dimensions(geometry, &targets, units, &mut plan.dimensions)?;
    }
    Ok(plan)
}

/// Return dimensional constraints attached to the selected curves, or all sketch dimensions if none are selected.
/// Example: `let ids = removable_auto_dimensions(&sketch, &[]);`.
pub fn removable_auto_dimensions(
    geometry: &Sketch2D,
    curves: &[SketchEntityId],
) -> Vec<SketchConstraintId> {
    geometry
        .dimensional_constraints()
        .filter(|(constraint, _)| {
            curves.is_empty() || constraint_touches_curves(geometry, &constraint.relation, curves)
        })
        .map(|(constraint, _)| constraint.id)
        .collect()
}

fn target_curves(geometry: &Sketch2D, selected: &[SketchEntityId]) -> Vec<SketchEntityId> {
    let mut out = Vec::new();
    for line in geometry.lines() {
        if selected.is_empty() || selected.contains(&line.id) {
            out.push(line.id);
        }
    }
    for circle in geometry.circles() {
        if selected.is_empty() || selected.contains(&circle.id) {
            out.push(circle.id);
        }
    }
    for arc in geometry.arcs() {
        if selected.is_empty() || selected.contains(&arc.id) {
            out.push(arc.id);
        }
    }
    out
}

fn collect_geometric_constraints(
    geometry: &Sketch2D,
    targets: &[SketchEntityId],
    out: &mut Vec<SketchGeometricConstraintCreation>,
) -> Result<(), SketchError> {
    for &entity in targets {
        let Some(line) = geometry.lines().iter().find(|line| line.id == entity) else {
            continue;
        };
        if has_line_orientation_constraint(geometry, line.id, line.endpoints) {
            continue;
        }
        let a = geometry.point(line.endpoints[0])?.position;
        let b = geometry.point(line.endpoints[1])?.position;
        let dx = (b[0] - a[0]).abs();
        let dy = (b[1] - a[1]).abs();
        let length = dx.hypot(dy);
        if length <= 1e-9 {
            continue;
        }
        let tol = 1e-6 * length.max(1.0);
        if dy <= tol {
            out.push(SketchGeometricConstraintCreation::Relation(
                PlanarConstraint::LineHorizontal { line: line.id },
            ));
        } else if dx <= tol {
            out.push(SketchGeometricConstraintCreation::Relation(
                PlanarConstraint::LineVertical { line: line.id },
            ));
        }
    }
    Ok(())
}

fn collect_dimensions(
    geometry: &Sketch2D,
    targets: &[SketchEntityId],
    units: &UnitsOfMeasure,
    out: &mut Vec<AutoDimensionEntry>,
) -> Result<(), SketchError> {
    for &entity in targets {
        if let Some(circle) = geometry.circles().iter().find(|c| c.id == entity) {
            if !has_circular_dimension(geometry, circle.id) {
                let center = geometry.point(circle.center)?.position;
                let diameter = 2.0 * circle.radius;
                let offset = (circle.radius * 1.35).max(0.05);
                out.push(AutoDimensionEntry {
                    operands: SketchDimensionalConstraintCreation::Measured(
                        MeasuredDimensionOperands::Diameter { curve: circle.id },
                    ),
                    expression: format_length_expression(diameter, units),
                    text_point: [center[0] + offset, center[1] + offset],
                });
            }
            continue;
        }
        if let Some(line) = geometry.lines().iter().find(|l| l.id == entity) {
            if !has_line_distance_dimension(geometry, line.endpoints) {
                let a = geometry.point(line.endpoints[0])?.position;
                let b = geometry.point(line.endpoints[1])?.position;
                let dx = b[0] - a[0];
                let dy = b[1] - a[1];
                let length = dx.hypot(dy);
                if length > 1e-9 {
                    let mid = [(a[0] + b[0]) * 0.5, (a[1] + b[1]) * 0.5];
                    let nx = -dy / length;
                    let ny = dx / length;
                    let offset = (length * 0.15).max(0.5);
                    out.push(AutoDimensionEntry {
                        operands: SketchDimensionalConstraintCreation::Measured(
                            MeasuredDimensionOperands::Distance {
                                points: line.endpoints,
                                measure: DistanceMeasure::Aligned,
                            },
                        ),
                        expression: format_length_expression(length, units),
                        text_point: [mid[0] + nx * offset, mid[1] + ny * offset],
                    });
                }
            }
            continue;
        }
        if let Some(arc) = geometry.arcs().iter().find(|a| a.id == entity)
            && !has_circular_dimension(geometry, arc.id)
        {
            let center = geometry.point(arc.center)?.position;
            let start = geometry.point(arc.start)?.position;
            let radius = (start[0] - center[0]).hypot(start[1] - center[1]);
            if radius > 1e-9 {
                let offset = (radius * 1.35).max(0.05);
                out.push(AutoDimensionEntry {
                    operands: SketchDimensionalConstraintCreation::Measured(
                        MeasuredDimensionOperands::Radius { curve: arc.id },
                    ),
                    expression: format_length_expression(radius, units),
                    text_point: [center[0] + offset, center[1] + offset],
                });
            }
        }
    }
    Ok(())
}

fn format_length_expression(working_length: f64, units: &UnitsOfMeasure) -> String {
    let display = units.to_preferred(Quantity {
        value: working_length,
        dimension: Dimension::Length,
    });
    let suffix = units.preferred_name(Dimension::Length);
    let formatted = format!("{display:.6}");
    let trimmed = formatted.trim_end_matches('0').trim_end_matches('.');
    if suffix.is_empty() {
        trimmed.to_string()
    } else {
        format!("{trimmed} {suffix}")
    }
}

fn has_line_orientation_constraint(
    geometry: &Sketch2D,
    line: SketchEntityId,
    endpoints: [SketchEntityId; 2],
) -> bool {
    geometry.constraints().iter().any(|c| match &c.relation {
        PlanarConstraint::LineHorizontal { line: id }
        | PlanarConstraint::LineVertical { line: id } => *id == line,
        PlanarConstraint::Horizontal { points } | PlanarConstraint::Vertical { points } => {
            same_point_pair(*points, endpoints)
        }
        _ => false,
    })
}

fn has_circular_dimension(geometry: &Sketch2D, curve: SketchEntityId) -> bool {
    geometry.constraints().iter().any(|c| {
        matches!(
            c.relation,
            PlanarConstraint::Diameter { curve: id, .. }
                | PlanarConstraint::Radius { curve: id, .. }
                if id == curve
        )
    })
}

fn has_line_distance_dimension(geometry: &Sketch2D, endpoints: [SketchEntityId; 2]) -> bool {
    geometry.constraints().iter().any(|c| match &c.relation {
        PlanarConstraint::Distance { points, .. } => same_point_pair(*points, endpoints),
        _ => false,
    })
}

fn same_point_pair(a: [SketchEntityId; 2], b: [SketchEntityId; 2]) -> bool {
    (a[0] == b[0] && a[1] == b[1]) || (a[0] == b[1] && a[1] == b[0])
}

fn constraint_touches_curves(
    geometry: &Sketch2D,
    relation: &PlanarConstraint,
    curves: &[SketchEntityId],
) -> bool {
    match relation {
        PlanarConstraint::Diameter { curve, .. } | PlanarConstraint::Radius { curve, .. } => {
            curves.contains(curve)
        }
        PlanarConstraint::Distance { points, .. } => geometry
            .lines()
            .iter()
            .any(|line| curves.contains(&line.id) && same_point_pair(line.endpoints, *points)),
        PlanarConstraint::ArcLength { arc, .. } | PlanarConstraint::ArcSweep { arc, .. } => {
            curves.contains(arc)
        }
        PlanarConstraint::LineAngle { line, .. } => curves.contains(line),
        PlanarConstraint::Angle { lines, .. } => lines.iter().any(|id| curves.contains(id)),
        PlanarConstraint::EllipseRadius { ellipse, .. }
        | PlanarConstraint::EllipseMinorRadius { ellipse, .. } => curves.contains(ellipse),
        _ => false,
    }
}

#[cfg(test)]
mod tests {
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
        assert!(constraints_only.is_empty());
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
        assert!(neither.is_empty());
    }
}
