// SPDX-License-Identifier: GPL-2.0-only
//! Solver residual compilation for 2D Sketch Equation Curve rigid endpoints.
use super::residual::{PlanarEquation, PreparedConstraint};
use super::{DistanceMeasure, Sketch2D, SketchError, SketchRelationId};

pub(super) fn append_equation_curve_sources(
    sketch: &Sketch2D,
    prepared: &mut super::compile::PreparedSketch,
) -> Result<(), SketchError> {
    for curve in &sketch.equation_curves {
        if let Some(ends) = curve.endpoints {
            append_one_equation_curve(sketch, curve.id, ends, prepared)?;
        }
    }
    Ok(())
}

fn append_one_equation_curve(
    sketch: &Sketch2D,
    curve_id: super::SketchEntityId,
    [start, end]: [super::SketchEntityId; 2],
    prepared: &mut super::compile::PreparedSketch,
) -> Result<(), SketchError> {
    let (p0, p1) = (sketch.point(start)?.position, sketch.point(end)?.position);
    let target = (p1[0] - p0[0]).hypot(p1[1] - p0[1]);
    let eq = PlanarEquation::Distance {
        measure: DistanceMeasure::Aligned,
        target,
    };
    push_point_equation(sketch, curve_id, &[start, end], eq, prepared)?;
    if p0[0].hypot(p0[1]) <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        let fix = PlanarEquation::Fix(p0);
        push_point_equation(sketch, curve_id, &[start], fix, prepared)?;
    }
    Ok(())
}

fn push_point_equation(
    sketch: &Sketch2D,
    curve_id: super::SketchEntityId,
    points: &[super::SketchEntityId],
    equation: PlanarEquation,
    prepared: &mut super::compile::PreparedSketch,
) -> Result<(), SketchError> {
    let variables = point_columns(sketch, points)?;
    let source = PreparedConstraint {
        equation,
        projection: None,
        variables,
    };
    prepared.sources.push(source);
    prepared
        .origins
        .push(SketchRelationId::EquationCurve(curve_id));
    Ok(())
}

fn point_columns(
    sketch: &Sketch2D,
    points: &[super::SketchEntityId],
) -> Result<Vec<usize>, SketchError> {
    sketch
        .point_variables(points)
        .into_iter()
        .map(|v| sketch.variable_column(v))
        .collect()
}
