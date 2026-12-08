// SPDX-License-Identifier: GPL-2.0-only
//! Solver residual compilation for 2D Sketch Equation Curve rigid endpoints.
use super::residual::{PlanarEquation, PreparedConstraint};
use super::{DistanceMeasure, Sketch2D, SketchError, SketchRelationId};

pub(super) fn append_equation_curve_sources(
    sketch: &Sketch2D,
    prepared: &mut super::compile::PreparedSketch,
) -> Result<(), SketchError> {
    for curve in &sketch.equation_curves {
        let Some([start, end]) = curve.endpoints else {
            continue;
        };
        let p0 = sketch.point(start)?.position;
        let p1 = sketch.point(end)?.position;
        let chord = (p1[0] - p0[0]).hypot(p1[1] - p0[1]);
        let dist_vars = sketch
            .point_variables(&[start, end])
            .into_iter()
            .map(|v| sketch.variable_column(v))
            .collect::<Result<Vec<_>, _>>()?;
        prepared.sources.push(PreparedConstraint {
            equation: PlanarEquation::Distance {
                measure: DistanceMeasure::Aligned,
                target: chord,
            },
            projection: None,
            variables: dist_vars,
        });
        prepared
            .origins
            .push(SketchRelationId::EquationCurve(curve.id));
        if p0[0].hypot(p0[1]) <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
            let start_vars = sketch
                .point_variables(&[start])
                .into_iter()
                .map(|v| sketch.variable_column(v))
                .collect::<Result<Vec<_>, _>>()?;
            prepared.sources.push(PreparedConstraint {
                equation: PlanarEquation::Fix(p0),
                projection: None,
                variables: start_vars,
            });
            prepared
                .origins
                .push(SketchRelationId::EquationCurve(curve.id));
        }
    }
    Ok(())
}
