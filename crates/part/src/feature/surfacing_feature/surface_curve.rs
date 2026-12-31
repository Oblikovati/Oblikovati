// SPDX-License-Identifier: GPL-2.0-only
//! A curve that the user draws on a surface, in the parameters of that surface (#4405).
use super::{SurfacingInputRefs, SurfacingOperation, resolve_offset::surface_and_trim};
use crate::{
    feature::FeatureId,
    history::DocumentSnapshot,
    surfacing::{
        KnotSpacing, NurbsCurve3D,
        curves_math::{basis_funs_ders, find_span, solve_linear_system_3d},
        primary_surfaces::NurbsSurfacePatch,
        trim_extend::{CurveOnSurface2D, space_curve},
    },
};
use serde::{Deserialize, Serialize};

/// What the points of the curve are.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum SurfaceCurvePoints {
    /// The curve goes through the points.
    #[default]
    EditPoints,
    ControlPoints,
}

/// The inputs of a curve on a surface. The points are parameters of the surface, thus the curve
/// stays on a surface that changes its form.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SurfaceCurveShape {
    pub uv_points: Vec<[f64; 2]>,
    #[serde(default)]
    pub mode: SurfaceCurvePoints,
    pub degree: usize,
    #[serde(default)]
    pub closed: bool,
    /// A visual curve only shows a place, and it cannot trim.
    #[serde(default)]
    pub visual: bool,
}

impl SurfaceCurveShape {
    /// The space curve on `patch`, and its largest distance in cm from it.
    ///
    /// # Example
    /// `let (curve, distance) = shape.on(&patch)?;`
    pub(crate) fn on(&self, patch: &NurbsSurfacePatch) -> Result<(NurbsCurve3D, f64), String> {
        space_curve(&self.uv_curve()?, patch)
    }

    fn uv_curve(&self) -> Result<CurveOnSurface2D, String> {
        if self.closed {
            return self.closed_curve();
        }
        let points = flat(&self.uv_points);
        let spacing = KnotSpacing::Chord;
        // Two clicks give a line and three an arc of degree 2, until the curve has its degree.
        let curve = match self.mode {
            SurfaceCurvePoints::EditPoints => NurbsCurve3D::interpolate_edit_points_with_options(
                self.degree,
                &points,
                spacing,
                true,
            ),
            SurfaceCurvePoints::ControlPoints => {
                NurbsCurve3D::from_cvs_with_options(self.degree, points, None, spacing, true)
            }
        }?;
        Ok(uv_curve(curve.degree, &curve.control_points, curve.knots))
    }

    /// The knots have equal steps and do not stop at the seam, thus the seam is as smooth as each
    /// other knot.
    fn closed_curve(&self) -> Result<CurveOnSurface2D, String> {
        let (count, degree) = (self.uv_points.len(), self.degree);
        if count <= degree || count < 3 || degree == 0 {
            let least = (degree + 1).max(3);
            return Err(format!(
                "closed curve of degree {degree} with {count} points: expected {least} points or more"
            ));
        }
        let knots: Vec<f64> = (0..=count + 2 * degree).map(|knot| knot as f64).collect();
        let mut poles = flat(&self.uv_points);
        if self.mode == SurfaceCurvePoints::EditPoints {
            poles = solve_linear_system_3d(closed_basis(count, degree, &knots), poles)?;
        }
        poles.extend_from_within(..degree);
        Ok(uv_curve(degree, &poles, knots))
    }
}

/// One row for each point. A curve of even degree has its best places between the knots.
fn closed_basis(count: usize, degree: usize, knots: &[f64]) -> Vec<Vec<f64>> {
    let shift = if degree.is_multiple_of(2) { 0.5 } else { 0.0 };
    let row = |place: usize| {
        let at = (degree + place) as f64 + shift;
        let span = find_span(count + degree - 1, degree, at, knots);
        let mut row = vec![0.0; count];
        for (index, value) in basis_funs_ders(span, at, degree, 0, knots)[0]
            .iter()
            .enumerate()
        {
            row[(span - degree + index) % count] += value;
        }
        row
    };
    (0..count).map(row).collect()
}

fn flat(points: &[[f64; 2]]) -> Vec<[f64; 3]> {
    points.iter().map(|[u, v]| [*u, *v, 0.0]).collect()
}

fn uv_curve(degree: usize, poles: &[[f64; 3]], knots: Vec<f64>) -> CurveOnSurface2D {
    CurveOnSurface2D {
        degree,
        control_points: poles.iter().map(|[u, v, _]| [*u, *v]).collect(),
        knots,
        max_3d_residual: 0.0,
    }
}

/// Make the curve again on the current surface.
pub(super) fn refresh_surface_curve(
    op: &mut SurfacingOperation,
    refs: &SurfacingInputRefs,
    snapshot: &DocumentSnapshot,
    before: Option<FeatureId>,
) -> Result<(), String> {
    let SurfacingOperation::CurveOnSurface {
        shape,
        curve,
        max_distance,
    } = op
    else {
        return Ok(());
    };
    let source = refs.body_refs.first();
    let source = source.ok_or("curve on surface: expected a surface, got none")?;
    let (patch, _) = surface_and_trim(snapshot, source, before)?;
    (*curve, *max_distance) = shape.on(&patch)?;
    Ok(())
}

#[cfg(test)]
#[path = "surface_curve_tests.rs"]
mod tests;
