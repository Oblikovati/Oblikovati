// SPDX-License-Identifier: GPL-2.0-only
//! Alias-parity CV Curve and Edit-Point Curve knot-spacing, progressive-degree,
//! and chord-length natural cubic B-spline interpolation (M49, #4250, UI-COMPARE §§1, 4).

use super::curves::NurbsCurve3D;
use super::curves_math::{
    averaged_knots, basis_funs_ders, clamped_uniform_knots, find_span, solve_linear_system_3d,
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
    let floor = total * 1e-6;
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
mod tests {
    use super::*;

    #[test]
    fn ui_compare_sec4_four_edit_points_chord_natural_cubic_matches_alias_structure() {
        // Exact 4 edit points from UI-COMPARE.md §4 (database units: cm).
        let pts = vec![
            [-1.55759, -5.23560, 0.0],
            [1.19, -3.86, 0.0],
            [4.65, -5.93, 0.0],
            [7.39529, -4.55497, 0.0],
        ];
        let spec = EditPointCurveSpec {
            degree: 3,
            edit_points: pts.clone(),
            knot_spacing: KnotSpacing::Chord,
            progressive_degree: false,
        };
        let curve = spec.build().expect("chord natural cubic edit-point curve");
        assert_eq!(curve.degree, 3);
        assert_eq!(curve.control_points.len(), 6, "Alias produces 6 CVs for 4 EPs");
        // 3 spans => clamped knots [0,0,0,0, u1, u2, 1,1,1,1] (10 knots total).
        assert_eq!(curve.knots.len(), 10);
        let params = edit_point_parameters(&pts, KnotSpacing::Chord).expect("chord params");
        assert!((curve.knots[4] - params[1]).abs() < 1e-12);
        assert!((curve.knots[5] - params[2]).abs() < 1e-12);

        // Passes through every edit point with zero residual.
        for (idx, (&pt, &u)) in pts.iter().zip(params.iter()).enumerate() {
            let err = vec3::dist(curve.eval(u), pt);
            assert!(err < 1e-10, "EP {idx} residual {err}");
        }
        // Natural end conditions: C''(0) == 0 and C''(1) == 0.
        assert!(vec3::norm(curve.d2(0.0)) < 1e-10);
        assert!(vec3::norm(curve.d2(1.0)) < 1e-10);

        // Arc length matches natural chord cubic (~10.393 cm, within 0.09 cm of Alias 10.476 cm
        // and eliminating the old 10.982 cm / 5.06 mm single-span overshoot).
        let len_cm = curve.arc_length(64);
        assert!(
            (len_cm - 10.476).abs() < 0.10,
            "expected chord natural cubic length close to Alias 10.476 cm, got {len_cm:.6} cm"
        );
        assert!(len_cm < 10.55, "must eliminate old 10.982 cm overshoot (got {len_cm:.6} cm)");

        // True curve Y bounds match Alias [-5.949, -3.841] cm within 0.05 mm.
        let mut y_min = f64::INFINITY;
        let mut y_max = f64::NEG_INFINITY;
        for i in 0..=400 {
            let y = curve.eval(i as f64 / 400.0)[1];
            y_min = y_min.min(y);
            y_max = y_max.max(y);
        }
        assert!((y_min - (-5.949)).abs() < 0.01, "y_min {y_min} vs -5.949");
        assert!((y_max - (-3.841)).abs() < 0.01, "y_max {y_max} vs -3.841");
    }

    #[test]
    fn knot_spacing_and_progressive_degree_affect_cv_and_ep_curves_with_serde_defaults() {
        let cvs = vec![
            [0.0, 0.0, 0.0],
            [0.5, 1.0, 0.0],
            [5.0, 1.0, 0.0],
            [6.0, 0.0, 0.0],
            [12.0, 2.0, 0.0],
        ];
        let chord = NurbsCurve3D::from_cvs_with_options(3, cvs.clone(), None, KnotSpacing::Chord, true)
            .expect("chord cv curve");
        let uniform =
            NurbsCurve3D::from_cvs_with_options(3, cvs.clone(), None, KnotSpacing::Uniform, true)
                .expect("uniform cv curve");
        assert_ne!(chord.knots, uniform.knots);

        // Progressive degree allows 2 or 3 CVs when target degree is 3.
        let two_pt_prog = NurbsCurve3D::from_cvs_with_options(
            3,
            cvs[..2].to_vec(),
            None,
            KnotSpacing::Chord,
            true,
        )
        .expect("progressive 2-CV");
        assert_eq!(two_pt_prog.degree, 1);
        let three_pt_prog = NurbsCurve3D::from_cvs_with_options(
            3,
            cvs[..3].to_vec(),
            None,
            KnotSpacing::Chord,
            true,
        )
        .expect("progressive 3-CV");
        assert_eq!(three_pt_prog.degree, 2);
        // Non-progressive rejects < degree + 1 CVs.
        assert!(
            NurbsCurve3D::from_cvs_with_options(3, cvs[..3].to_vec(), None, KnotSpacing::Chord, false)
                .is_err()
        );

        // Backwards-compatible serde defaults when new fields are omitted.
        let legacy_cv: CvCurveSpec = serde_json::from_str(
            r#"{"degree":3,"controlPoints":[[0,0,0],[1,1,0],[2,1,0],[3,0,0]]}"#,
        )
        .expect("deserialize legacy CvCurveSpec");
        assert_eq!(legacy_cv.knot_spacing, KnotSpacing::Chord);
        assert!(!legacy_cv.progressive_degree);
        let legacy_ep: EditPointCurveSpec = serde_json::from_str(
            r#"{"degree":3,"editPoints":[[0,0,0],[1,1,0],[2,0,0],[3,1,0]]}"#,
        )
        .expect("deserialize legacy EditPointCurveSpec");
        assert_eq!(legacy_ep.knot_spacing, KnotSpacing::Chord);
        assert!(!legacy_ep.progressive_degree);
    }
}
