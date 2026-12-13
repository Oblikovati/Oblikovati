// SPDX-License-Identifier: GPL-2.0-only
//! Alias-parity CV Curve and Edit-Point Curve knot-spacing, progressive-degree,
//! and chord-length natural cubic B-spline interpolation (M49, #4250, UI-COMPARE §§1, 4).

use super::curves::NurbsCurve3D;
use super::curves_interp_rational::interpolate_edit_points_rational_with_snaps;
use super::curves_math::{
    averaged_knots, basis_funs_ders, clamped_uniform_knots, find_span, solve_linear_system_3d,
};
pub use super::curves_snap::CurveSnapConstraint;
use super::curves_snap::snap_cv_curve_endpoints;
pub(crate) use super::curves_snap::{
    build_cv_base_curve_opts, extract_snap_endpoint_state, pin_endpoint_points,
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const MIN_DEGREE: usize = 1;
const MAX_DEGREE: usize = 7;
const GEOM_EPS: f64 = 1e-12;

/// Parameterization / knot spacing strategy for CV Curve and Edit-Point Curve construction.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum KnotSpacing {
    /// Cumulative Euclidean chord-length parameterization (Alias default).
    #[default]
    Chord,
    /// Uniform parameter spacing (`0, 1/(m-1), ..., 1`).
    Uniform,
    /// Centripetal (`sqrt(chord)`) parameterization.
    Centripetal,
}

impl KnotSpacing {
    /// Map a GUI dropdown index (`0 = Chord`, `1 = Uniform`, `2 = Centripetal`) to `KnotSpacing`.
    pub fn from_index(index: usize) -> Self {
        match index {
            1 => Self::Uniform,
            2 => Self::Centripetal,
            _ => Self::Chord,
        }
    }

    /// Map `KnotSpacing` to its canonical GUI dropdown index.
    pub fn to_index(self) -> usize {
        match self {
            Self::Chord => 0,
            Self::Uniform => 1,
            Self::Centripetal => 2,
        }
    }
}

/// Serializable specification for Alias-parity CV Curve creation (`UI-COMPARE.md §1`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CvCurveSpec {
    pub degree: usize,
    pub control_points: Vec<[f64; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weights: Option<Vec<f64>>,
    #[serde(default)]
    pub knot_spacing: KnotSpacing,
    #[serde(default)]
    pub progressive_degree: bool,
}

impl CvCurveSpec {
    /// Build the 3D NURBS CV curve respecting `knot_spacing` and `progressive_degree`.
    pub fn build(&self) -> Result<NurbsCurve3D, String> {
        NurbsCurve3D::from_cvs_with_options(
            self.degree,
            self.control_points.clone(),
            self.weights.clone(),
            self.knot_spacing,
            self.progressive_degree,
        )
    }
}

/// Serializable specification for Alias-parity Edit-Point Curve interpolation (`UI-COMPARE.md §4`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct EditPointCurveSpec {
    pub degree: usize,
    pub edit_points: Vec<[f64; 3]>,
    #[serde(default)]
    pub knot_spacing: KnotSpacing,
    #[serde(default)]
    pub progressive_degree: bool,
}

impl EditPointCurveSpec {
    /// Build the 3D NURBS Edit-Point curve respecting `knot_spacing` and `progressive_degree`.
    pub fn build(&self) -> Result<NurbsCurve3D, String> {
        NurbsCurve3D::interpolate_edit_points_with_options(
            self.degree,
            &self.edit_points,
            self.knot_spacing,
            self.progressive_degree,
        )
    }
}

/// Request bundle for rational, custom-knot, and/or endpoint-snapped Edit-Point curve interpolation.
#[derive(Clone, Copy, Debug)]
pub struct EditPointInterpRequest<'a> {
    pub degree: usize,
    pub points: &'a [[f64; 3]],
    pub knot_spacing: KnotSpacing,
    pub progressive_degree: bool,
    pub weights: Option<&'a [f64]>,
    pub knots: Option<&'a [f64]>,
    pub start_snap: Option<&'a CurveSnapConstraint>,
    pub end_snap: Option<&'a CurveSnapConstraint>,
}

impl NurbsCurve3D {
    /// Construct a CV curve with explicit `KnotSpacing` (`Chord`, `Uniform`, `Centripetal`) and
    /// optional `progressive_degree` (clamps degree to `cvs.len() - 1` while placing early CVs).
    ///
    /// Example: `NurbsCurve3D::from_cvs_with_options(3, cvs, None, KnotSpacing::Chord, true)?`.
    pub fn from_cvs_with_options(
        degree: usize,
        cvs: Vec<[f64; 3]>,
        weights: Option<Vec<f64>>,
        knot_spacing: KnotSpacing,
        progressive_degree: bool,
    ) -> Result<Self, String> {
        if !(MIN_DEGREE..=MAX_DEGREE).contains(&degree) {
            return Err(format!(
                "NURBS curve degree {degree} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
            ));
        }
        if cvs.len() < 2 {
            return Err(format!(
                "NURBS curve requires at least 2 control points, got {}",
                cvs.len()
            ));
        }
        let eff_degree = if progressive_degree {
            degree.min(cvs.len() - 1).max(MIN_DEGREE)
        } else {
            degree
        };
        if cvs.len() < eff_degree + 1 {
            return Err(format!(
                "NURBS curve of degree {eff_degree} requires at least {} control points, got {}",
                eff_degree + 1,
                cvs.len()
            ));
        }
        let knots = match knot_spacing {
            KnotSpacing::Uniform => clamped_uniform_knots(cvs.len(), eff_degree),
            KnotSpacing::Chord | KnotSpacing::Centripetal => {
                let params = cv_polygon_parameters(&cvs, knot_spacing);
                averaged_knots(&params, eff_degree)
            }
        };
        Self::from_explicit(eff_degree, cvs, weights, knots)
    }

    /// Construct an Edit-Point curve passing through every point in `points` using `knot_spacing`
    /// (`Chord` default) and optional `progressive_degree`.
    ///
    /// For effective degree `3`, solves Alias-parity natural cubic B-spline interpolation
    /// (`m + 2` CVs, `m - 1` spans, knot vector with edit-point parameters as interior knots,
    /// and zero second derivative `C''(0) = C''(1) = 0` at both ends).
    ///
    /// Example: `NurbsCurve3D::interpolate_edit_points_with_options(3, &pts, KnotSpacing::Chord, false)?`.
    pub fn interpolate_edit_points_with_options(
        degree: usize,
        points: &[[f64; 3]],
        knot_spacing: KnotSpacing,
        progressive_degree: bool,
    ) -> Result<Self, String> {
        if !(MIN_DEGREE..=MAX_DEGREE).contains(&degree) {
            return Err(format!(
                "edit-point curve degree {degree} outside supported range {MIN_DEGREE}..={MAX_DEGREE}"
            ));
        }
        if points.len() < 2 {
            return Err(format!(
                "edit-point curve requires at least 2 points, got {}",
                points.len()
            ));
        }
        let eff_degree = if progressive_degree {
            degree.min(points.len() - 1).max(MIN_DEGREE)
        } else {
            degree
        };
        let params = edit_point_parameters(points, knot_spacing)?;
        match eff_degree {
            1 => build_linear_edit_point_curve(points, &params),
            3 => build_natural_cubic_edit_point_curve(points, &params),
            d => {
                let resolved_deg = if points.len() < d + 1 {
                    if d == 2 && points.len() == 2 {
                        return build_linear_edit_point_curve(points, &params);
                    }
                    return Err(format!(
                        "edit-point curve of degree {d} needs at least {} points, got {}",
                        d + 1,
                        points.len()
                    ));
                } else {
                    d
                };
                build_global_edit_point_curve(resolved_deg, points, &params)
            }
        }
    }

    /// Construct an Edit-Point curve passing through every point in `points` while honoring
    /// explicit rational `weights` and/or explicit clamped `knots` by solving the exact rational
    /// B-spline collocation system `sum_i R_{i,p}(t_k) P_i = Q_k`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::legacy::surfacing::{KnotSpacing, NurbsCurve3D};
    /// let pts = [[0., 0., 0.], [1., 2., 0.], [3., 1., 0.], [4., 0., 0.]];
    /// let w = [1.0, 3.0, 2.0, 1.0];
    /// let curve = NurbsCurve3D::interpolate_edit_points_rational(
    ///     3, &pts, KnotSpacing::Chord, false, Some(&w), None,
    /// ).unwrap();
    /// assert_eq!(curve.weights.as_deref(), Some(w.as_slice()));
    /// ```
    pub fn interpolate_edit_points_rational(
        degree: usize,
        points: &[[f64; 3]],
        knot_spacing: KnotSpacing,
        progressive_degree: bool,
        weights: Option<&[f64]>,
        knots: Option<&[f64]>,
    ) -> Result<Self, String> {
        let req = EditPointInterpRequest {
            degree,
            points,
            knot_spacing,
            progressive_degree,
            weights,
            knots,
            start_snap: None,
            end_snap: None,
        };
        interpolate_edit_points_rational_with_snaps(&req)
    }

    /// Construct an Edit-Point curve interpolating `req.points` with optional rational `weights`,
    /// custom `knots`, and G0-G3 `start_snap` / `end_snap` endpoint constraints.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::legacy::surfacing::{
    ///     EditPointInterpRequest, KnotSpacing, NurbsCurve3D,
    /// };
    /// let pts = [[0., 0., 0.], [1., 1., 0.], [2., 0., 0.]];
    /// let req = EditPointInterpRequest {
    ///     degree: 2,
    ///     points: &pts,
    ///     knot_spacing: KnotSpacing::Chord,
    ///     progressive_degree: false,
    ///     weights: None,
    ///     knots: None,
    ///     start_snap: None,
    ///     end_snap: None,
    /// };
    /// let curve = NurbsCurve3D::interpolate_edit_points_with_snaps(&req).unwrap();
    /// assert_eq!(curve.degree, 2);
    /// ```
    pub fn interpolate_edit_points_with_snaps(
        req: &EditPointInterpRequest<'_>,
    ) -> Result<Self, String> {
        interpolate_edit_points_rational_with_snaps(req)
    }

    /// Apply G0-G3 endpoint snap constraints directly to this clamped CV curve's control points.
    ///
    /// # Example
    /// ```
    /// use oblikovati_part::legacy::surfacing::NurbsCurve3D;
    /// let curve = NurbsCurve3D::from_cvs(
    ///     3, vec![[0., 0., 0.], [1., 1., 0.], [2., 1., 0.], [3., 0., 0.]], None,
    /// ).unwrap();
    /// let unchanged = curve.clone().with_endpoint_snaps(None, None).unwrap();
    /// assert_eq!(unchanged, curve);
    /// ```
    pub fn with_endpoint_snaps(
        self,
        start_snap: Option<&CurveSnapConstraint>,
        end_snap: Option<&CurveSnapConstraint>,
    ) -> Result<Self, String> {
        snap_cv_curve_endpoints(self, start_snap, end_snap)
    }
}

fn build_linear_edit_point_curve(
    points: &[[f64; 3]],
    params: &[f64],
) -> Result<NurbsCurve3D, String> {
    let mut knots = Vec::with_capacity(points.len() + 2);
    knots.push(0.0);
    knots.extend_from_slice(params);
    knots.push(1.0);
    NurbsCurve3D::from_explicit(1, points.to_vec(), None, knots)
}

/// Natural cubic B-spline interpolation: `m >= 2` edit points -> `m + 2` CVs, `m - 1` spans,
/// clamped knot vector `[0,0,0,0, u_1..u_{m-2}, 1,1,1,1]`, and `C''(0) = C''(1) = 0`.
fn build_natural_cubic_edit_point_curve(
    points: &[[f64; 3]],
    params: &[f64],
) -> Result<NurbsCurve3D, String> {
    const P: usize = 3;
    let m = points.len();
    let n_cvs = m + 2;
    let mut knots = Vec::with_capacity(n_cvs + P + 1);
    knots.extend(std::iter::repeat_n(0.0, P + 1));
    if m > 2 {
        knots.extend_from_slice(&params[1..(m - 1)]);
    }
    knots.extend(std::iter::repeat_n(1.0, P + 1));

    let mut matrix = vec![vec![0.0; n_cvs]; n_cvs];
    let mut rhs = vec![[0.0; 3]; n_cvs];
    for (row, (&u, &pt)) in params.iter().zip(points.iter()).enumerate() {
        let span = find_span(n_cvs - 1, P, u, &knots);
        let basis = basis_funs_ders(span, u, P, 0, &knots);
        for (j, &val) in basis[0].iter().enumerate() {
            matrix[row][span - P + j] = val;
        }
        rhs[row] = pt;
    }

    // Natural end conditions: C''(0) = 0 and C''(1) = 0.
    let span_start = find_span(n_cvs - 1, P, 0.0, &knots);
    let d_start = basis_funs_ders(span_start, 0.0, P, 2, &knots);
    for (j, &val) in d_start[2].iter().enumerate() {
        matrix[m][span_start - P + j] = val;
    }
    let span_end = find_span(n_cvs - 1, P, 1.0, &knots);
    let d_end = basis_funs_ders(span_end, 1.0, P, 2, &knots);
    for (j, &val) in d_end[2].iter().enumerate() {
        matrix[m + 1][span_end - P + j] = val;
    }

    let control_points = solve_linear_system_3d(matrix, rhs)?;
    NurbsCurve3D::from_explicit(P, control_points, None, knots)
}

fn build_global_edit_point_curve(
    degree: usize,
    points: &[[f64; 3]],
    params: &[f64],
) -> Result<NurbsCurve3D, String> {
    let knots = averaged_knots(params, degree);
    let n = points.len();
    let mut matrix = vec![vec![0.0; n]; n];
    for (row, &u) in params.iter().enumerate() {
        let span = find_span(n - 1, degree, u, &knots);
        let basis = basis_funs_ders(span, u, degree, 0, &knots);
        for (j, &val) in basis[0].iter().enumerate() {
            matrix[row][span - degree + j] = val;
        }
    }
    let control_points = solve_linear_system_3d(matrix, points.to_vec())?;
    NurbsCurve3D::from_explicit(degree, control_points, None, knots)
}

/// Compute strictly increasing `[0.0, ..., 1.0]` edit-point parameters for `knot_spacing`.
pub(crate) fn edit_point_parameters(
    points: &[[f64; 3]],
    spacing: KnotSpacing,
) -> Result<Vec<f64>, String> {
    for (idx, p) in points.iter().enumerate() {
        if p.iter().any(|c| !c.is_finite()) {
            return Err(format!("edit point {idx} has non-finite coordinates {p:?}"));
        }
    }
    let segs = points.len().saturating_sub(1);
    let mut weights = Vec::with_capacity(segs);
    let mut total = 0.0;
    for (idx, pair) in points.windows(2).enumerate() {
        let d = vec3::dist(pair[0], pair[1]);
        if d <= GEOM_EPS {
            return Err(format!(
                "consecutive edit points {idx} and {} coincide (distance {d})",
                idx + 1
            ));
        }
        let w = match spacing {
            KnotSpacing::Chord => d,
            KnotSpacing::Centripetal => d.sqrt(),
            KnotSpacing::Uniform => 1.0,
        };
        weights.push(w);
        total += w;
    }
    Ok(normalize_cumulative_weights(&weights, total))
}

/// Lenient control-polygon parameterization for CV curves (permits repeated CVs for sharp corners).
fn cv_polygon_parameters(cvs: &[[f64; 3]], spacing: KnotSpacing) -> Vec<f64> {
    let segs = cvs.len().saturating_sub(1);
    if segs == 0 {
        return vec![0.0];
    }
    let mut weights = Vec::with_capacity(segs);
    let mut total = 0.0;
    for pair in cvs.windows(2) {
        let d = vec3::dist(pair[0], pair[1]);
        let w = match spacing {
            KnotSpacing::Chord => d,
            KnotSpacing::Centripetal => d.sqrt(),
            KnotSpacing::Uniform => 1.0,
        };
        weights.push(w);
        total += w;
    }
    if !total.is_finite() || total <= GEOM_EPS {
        return (0..cvs.len()).map(|i| i as f64 / segs as f64).collect();
    }
    // Keep strictly positive spacing on repeated CVs so averaged knots remain valid.
    let floor = total * crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    let mut adj_total = 0.0;
    for w in &mut weights {
        if *w < floor {
            *w = floor;
        }
        adj_total += *w;
    }
    normalize_cumulative_weights(&weights, adj_total)
}

fn normalize_cumulative_weights(weights: &[f64], total: f64) -> Vec<f64> {
    let mut params = Vec::with_capacity(weights.len() + 1);
    params.push(0.0);
    let mut acc = 0.0;
    for &w in &weights[..weights.len().saturating_sub(1)] {
        acc += w;
        params.push(acc / total);
    }
    params.push(1.0);
    params
}

#[cfg(test)]
#[path = "curves_options_tests.rs"]
mod tests;
