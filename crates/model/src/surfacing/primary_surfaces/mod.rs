// SPDX-License-Identifier: GPL-2.0-only
//! Primary Class-A NURBS surface generation: tensor-product `NurbsSurfacePatch`, Skin (loft),
//! Square (Coons patch), Monorail/Birail sweep, Revolve, and exact NURBS Primitives
//! (Milestone M49 P1, #4251).

pub(crate) mod basis;
pub mod coons;
pub mod patch;
pub mod primitives;
pub mod rail;
pub mod revolve;
pub mod skin;

#[cfg(test)]
mod tests;

pub use coons::square_coons_patch;
pub use patch::NurbsSurfacePatch;
pub use primitives::{primitive_cylinder, primitive_plane, primitive_sphere};
pub use rail::rail_surface;
pub use revolve::revolve_nurbs_surface;
pub use skin::skin_surface;

use basis::{
    basis_functions, basis_functions_and_deriv, compress_knots, elevate_degree_4d, find_span,
    insert_knot_4d, validate_clamped_knots,
};
use serde::{Deserialize, Serialize};
use std::fmt;

/// Error returned by primary NURBS surface builders and patch validation.
#[derive(Clone, Debug, PartialEq)]
pub enum PrimarySurfaceError {
    InvalidInput(String),
    CornerMismatch {
        corner: &'static str,
        distance: f64,
        tolerance: f64,
    },
    DegenerateGeometry(String),
}

impl fmt::Display for PrimarySurfaceError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid primary surface input: {msg}"),
            Self::CornerMismatch {
                corner,
                distance,
                tolerance,
            } => write!(
                f,
                "Coons boundary corner {corner} does not close (gap {distance:.3e} > tolerance {tolerance:.3e})"
            ),
            Self::DegenerateGeometry(msg) => write!(f, "degenerate surface geometry: {msg}"),
        }
    }
}

impl std::error::Error for PrimarySurfaceError {}

/// Open clamped 3D NURBS curve used as profile, boundary, or rail input for primary surfaces.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NurbsCurve3d {
    pub degree: usize,
    pub knots: Vec<f64>,
    pub control_points: Vec<[f64; 3]>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weights: Option<Vec<f64>>,
}

impl NurbsCurve3d {
    /// Construct and validate an open clamped 3D NURBS curve.
    ///
    /// Example: `NurbsCurve3d::new(1, vec![0.0, 0.0, 1.0, 1.0], vec![[0.0; 3], [1.0, 0.0, 0.0]], None)?`
    pub fn new(
        degree: usize,
        knots: Vec<f64>,
        control_points: Vec<[f64; 3]>,
        weights: Option<Vec<f64>>,
    ) -> Result<Self, PrimarySurfaceError> {
        if control_points.len() < 2 {
            return Err(PrimarySurfaceError::InvalidInput(format!(
                "curve needs at least 2 control points, got {}",
                control_points.len()
            )));
        }
        if control_points
            .iter()
            .any(|p| p.iter().any(|c| !c.is_finite()))
        {
            return Err(PrimarySurfaceError::InvalidInput(
                "curve control points must be finite".into(),
            ));
        }
        validate_clamped_knots(&knots, degree, control_points.len(), "curve.knots")?;
        if let Some(ref w) = weights {
            if w.len() != control_points.len() {
                return Err(PrimarySurfaceError::InvalidInput(format!(
                    "curve weights length {} must match control points length {}",
                    w.len(),
                    control_points.len()
                )));
            }
            if w.iter().any(|&v| !v.is_finite() || v <= 1e-12) {
                return Err(PrimarySurfaceError::InvalidInput(
                    "curve weights must be finite and positive".into(),
                ));
            }
        }
        Ok(Self {
            degree,
            knots,
            control_points,
            weights,
        })
    }

    /// Construct a degree-1 straight line segment curve on `[0.0, 1.0]`.
    pub fn line(start: [f64; 3], end: [f64; 3]) -> Self {
        Self {
            degree: 1,
            knots: vec![0.0, 0.0, 1.0, 1.0],
            control_points: vec![start, end],
            weights: None,
        }
    }

    /// Construct a clamped single-span Bezier curve on `[0.0, 1.0]` from its control points.
    pub fn from_bezier(control_points: Vec<[f64; 3]>) -> Result<Self, PrimarySurfaceError> {
        if control_points.len() < 2 {
            return Err(PrimarySurfaceError::InvalidInput(
                "bezier curve needs at least 2 control points".into(),
            ));
        }
        let degree = control_points.len() - 1;
        let mut knots = vec![0.0; degree + 1];
        knots.extend(std::iter::repeat_n(1.0, degree + 1));
        Self::new(degree, knots, control_points, None)
    }

    /// Valid parameter domain `[t_min, t_max]`.
    pub fn domain(&self) -> (f64, f64) {
        (
            self.knots[self.degree],
            self.knots[self.control_points.len()],
        )
    }

    /// Return a copy whose knot vector is affinely normalized to `[0.0, 1.0]`.
    pub fn normalized_domain(&self) -> Self {
        let (t0, t1) = self.domain();
        let span = t1 - t0;
        let knots = if span.abs() > 1e-15 {
            self.knots.iter().map(|&k| (k - t0) / span).collect()
        } else {
            self.knots.clone()
        };
        Self {
            degree: self.degree,
            knots,
            control_points: self.control_points.clone(),
            weights: self.weights.clone(),
        }
    }

    /// Evaluate the 3D point `C(t)` via rational/non-rational Cox-de Boor.
    pub fn eval(&self, t: f64) -> [f64; 3] {
        let n = self.control_points.len();
        let (t0, t1) = self.domain();
        let tc = t.clamp(t0, t1);
        let span = find_span(n, self.degree, tc, &self.knots);
        let basis = basis_functions(span, tc, self.degree, &self.knots);
        let mut num = [0.0; 3];
        let mut den = 0.0;
        for (j, &nj) in basis.iter().enumerate() {
            let idx = span - self.degree + j;
            let w = self.weights.as_ref().map_or(1.0, |ws| ws[idx]);
            let coeff = nj * w;
            let p = self.control_points[idx];
            num[0] += coeff * p[0];
            num[1] += coeff * p[1];
            num[2] += coeff * p[2];
            den += coeff;
        }
        if den.abs() > 1e-15 {
            [num[0] / den, num[1] / den, num[2] / den]
        } else {
            num
        }
    }

    /// Evaluate the exact first derivative `C'(t)` at parameter `t`.
    pub fn derivative(&self, t: f64) -> [f64; 3] {
        let n = self.control_points.len();
        let (t0, t1) = self.domain();
        let tc = t.clamp(t0, t1);
        let span = find_span(n, self.degree, tc, &self.knots);
        let (basis, dbasis) = basis_functions_and_deriv(span, tc, self.degree, &self.knots);
        let mut a = [0.0; 3];
        let mut da = [0.0; 3];
        let mut w_sum = 0.0;
        let mut dw_sum = 0.0;
        for j in 0..=self.degree {
            let idx = span - self.degree + j;
            let w = self.weights.as_ref().map_or(1.0, |ws| ws[idx]);
            let p = self.control_points[idx];
            let c = basis[j] * w;
            let dc = dbasis[j] * w;
            for k in 0..3 {
                a[k] += c * p[k];
                da[k] += dc * p[k];
            }
            w_sum += c;
            dw_sum += dc;
        }
        if w_sum.abs() <= 1e-15 {
            return da;
        }
        let inv_w2 = 1.0 / (w_sum * w_sum);
        [
            (da[0] * w_sum - a[0] * dw_sum) * inv_w2,
            (da[1] * w_sum - a[1] * dw_sum) * inv_w2,
            (da[2] * w_sum - a[2] * dw_sum) * inv_w2,
        ]
    }

    pub(crate) fn to_homogeneous(&self) -> Vec<[f64; 4]> {
        self.control_points
            .iter()
            .enumerate()
            .map(|(i, p)| {
                let w = self.weights.as_ref().map_or(1.0, |ws| ws[i]);
                [p[0] * w, p[1] * w, p[2] * w, w]
            })
            .collect()
    }

    pub(crate) fn from_homogeneous(
        degree: usize,
        knots: Vec<f64>,
        pw: &[[f64; 4]],
        rational: bool,
    ) -> Self {
        let mut control_points = Vec::with_capacity(pw.len());
        let mut weights = if rational {
            Some(Vec::with_capacity(pw.len()))
        } else {
            None
        };
        for h in pw {
            let w = h[3];
            control_points.push([h[0] / w, h[1] / w, h[2] / w]);
            if let Some(ref mut ws) = weights {
                ws.push(w);
            }
        }
        Self {
            degree,
            knots,
            control_points,
            weights,
        }
    }
}

/// Make a slice of 3D NURBS curves compatible on `[0.0, 1.0]` with identical degree and knot vector
/// via exact degree elevation and Boehm knot insertion (Piegl & Tiller Section 10.3).
pub(crate) fn make_curves_compatible(
    curves: &[NurbsCurve3d],
) -> Result<Vec<NurbsCurve3d>, PrimarySurfaceError> {
    if curves.is_empty() {
        return Err(PrimarySurfaceError::InvalidInput(
            "expected at least one curve".into(),
        ));
    }
    let any_rational = curves.iter().any(|c| c.weights.is_some());
    let mut normalized = Vec::with_capacity(curves.len());
    for c in curves {
        validate_clamped_knots(&c.knots, c.degree, c.control_points.len(), "section.knots")?;
        normalized.push(c.normalized_domain());
    }
    let max_deg = normalized.iter().map(|c| c.degree).max().unwrap_or(1);

    // Step 1: Elevate each curve to `max_deg`.
    let mut elevated: Vec<(Vec<f64>, Vec<[f64; 4]>)> = Vec::with_capacity(normalized.len());
    for c in &normalized {
        let pw = c.to_homogeneous();
        let (_, ek, epw) = elevate_degree_4d(c.degree, &c.knots, &pw, max_deg - c.degree);
        elevated.push((ek, epw));
    }

    // Step 2: Merge all unique interior knots with their maximum multiplicity.
    let mut merged: Vec<(f64, usize)> = Vec::new();
    for (ek, _) in &elevated {
        let (uk, um) = compress_knots(ek);
        for (&k, &m) in uk.iter().zip(&um) {
            if let Some(entry) = merged.iter_mut().find(|(mk, _)| (*mk - k).abs() <= 1e-9) {
                entry.1 = entry.1.max(m);
            } else {
                merged.push((k, m));
            }
        }
    }
    merged.sort_by(|a, b| a.0.total_cmp(&b.0));

    // Step 3: Insert missing knots into each curve.
    let mut result = Vec::with_capacity(elevated.len());
    for (mut ek, mut epw) in elevated {
        let (uk, um) = compress_knots(&ek);
        for &(target_k, target_m) in &merged {
            let cur_m = uk
                .iter()
                .zip(&um)
                .find(|&(&k, _)| (k - target_k).abs() <= 1e-9)
                .map_or(0, |(_, &m)| m);
            for _ in cur_m..target_m {
                let (nk, npw) = insert_knot_4d(max_deg, &ek, &epw, target_k);
                ek = nk;
                epw = npw;
            }
        }
        result.push(NurbsCurve3d::from_homogeneous(
            max_deg,
            ek,
            &epw,
            any_rational,
        ));
    }
    Ok(result)
}

pub(crate) fn vec_add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

pub(crate) fn vec_sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

pub(crate) fn vec_scale(a: [f64; 3], s: f64) -> [f64; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

pub(crate) fn vec_dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

pub(crate) fn vec_cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

pub(crate) fn vec_norm(a: [f64; 3]) -> f64 {
    vec_dot(a, a).sqrt()
}

pub(crate) fn vec_dist(a: [f64; 3], b: [f64; 3]) -> f64 {
    vec_norm(vec_sub(a, b))
}

pub(crate) fn vec_normalize(a: [f64; 3]) -> Option<[f64; 3]> {
    let n = vec_norm(a);
    if !n.is_finite() || n < 1e-12 {
        return None;
    }
    Some([a[0] / n, a[1] / n, a[2] / n])
}

/// Build an arbitrary unit vector orthogonal to unit vector `dir`.
pub(crate) fn orthogonal_unit(dir: [f64; 3]) -> [f64; 3] {
    let candidate = if dir[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    vec_normalize(vec_cross(dir, candidate)).unwrap_or([0.0, 0.0, 1.0])
}
