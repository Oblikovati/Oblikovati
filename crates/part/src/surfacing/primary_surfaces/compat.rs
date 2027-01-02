// SPDX-License-Identifier: GPL-2.0-only
//! Curve compatibility (exact degree elevation and Boehm knot refinement) and helper
//! constructors/conversions on the canonical `NurbsCurve3D` for primary surface builders
//! (Milestone M49, #4248, #4251, #4261).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    basis::{compress_knots, elevate_degree_4d, insert_knot_4d, validate_clamped_knots},
};
use crate::surfacing::curves::NurbsCurve3D;

impl NurbsSurfacePatch {
    /// The same shape with the parameter range from 0 to 1 in both directions.
    ///
    /// Example: `let unit = patch.normalized_domain()?;`
    pub fn normalized_domain(&self) -> Result<Self, String> {
        let unit = |knots: &[f64], (start, end): (f64, f64)| {
            let scaled = knots.iter().map(|knot| (knot - start) / (end - start));
            scaled.collect::<Vec<f64>>()
        };
        let (u_knots, v_knots) = (
            unit(&self.u_knots, self.u_domain()),
            unit(&self.v_knots, self.v_domain()),
        );
        let (grid, weights) = (self.cv_grid.clone(), self.weights.clone());
        let made = Self::new(
            self.u_degree,
            self.v_degree,
            u_knots,
            v_knots,
            grid,
            weights,
        );
        made.map_err(|cause| cause.to_string())
    }
}

impl NurbsCurve3D {
    /// Construct a degree-1 straight line segment curve on `[0.0, 1.0]`.
    ///
    /// Example: `let seg = NurbsCurve3D::line([0.0; 3], [10.0, 0.0, 0.0]);`
    pub fn line(start: [f64; 3], end: [f64; 3]) -> Self {
        Self {
            degree: 1,
            control_points: vec![start, end],
            weights: None,
            knots: vec![0.0, 0.0, 1.0, 1.0],
            periodic: false,
        }
    }

    /// Construct a clamped single-span Bezier curve on `[0.0, 1.0]` from its control points.
    ///
    /// Example: `let bez = NurbsCurve3D::from_bezier(vec![[0.0; 3], [5.0, 2.0, 0.0], [10.0, 0.0, 0.0]])?;`
    pub fn from_bezier(control_points: Vec<[f64; 3]>) -> Result<Self, String> {
        if control_points.len() < 2 {
            return Err("bezier curve needs at least 2 control points".into());
        }
        let degree = control_points.len() - 1;
        Self::from_cvs(degree, control_points, None)
    }

    /// Return a copy whose knot vector is affinely normalized to `[0.0, 1.0]`.
    ///
    /// Example: `let norm = curve.normalized_domain();`
    pub fn normalized_domain(&self) -> Self {
        let (t0, t1) = self.domain();
        let span = t1 - t0;
        let knots = if span.abs() > crate::tolerances::MACHINE_GUARD_TOL {
            self.knots.iter().map(|&k| (k - t0) / span).collect()
        } else {
            self.knots.clone()
        };
        Self {
            degree: self.degree,
            control_points: self.control_points.clone(),
            weights: self.weights.clone(),
            knots,
            periodic: self.periodic,
        }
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
        let control_points = pw
            .iter()
            .map(|h| [h[0] / h[3], h[1] / h[3], h[2] / h[3]])
            .collect();
        let weights = rational.then(|| pw.iter().map(|h| h[3]).collect());
        Self {
            degree,
            control_points,
            weights,
            knots,
            periodic: false,
        }
    }
}

/// Make a slice of 3D NURBS curves compatible on `[0.0, 1.0]` with identical degree and knot vector
/// via exact degree elevation and Boehm knot insertion (Piegl & Tiller Section 10.3).
pub(crate) fn make_curves_compatible(
    curves: &[NurbsCurve3D],
) -> Result<Vec<NurbsCurve3D>, PrimarySurfaceError> {
    if curves.is_empty() {
        return Err(PrimarySurfaceError::InvalidInput(
            "expected at least one curve".into(),
        ));
    }
    let any_rational = curves.iter().any(|c| c.weights.is_some());
    let normalized = validate_and_normalize_curves(curves)?;
    let max_deg = normalized.iter().map(|c| c.degree).max().unwrap_or(1);
    let elevated = elevate_all_curves(&normalized, max_deg);
    let merged = merge_knot_vectors(&elevated);
    Ok(elevated
        .into_iter()
        .map(|(ek, epw)| refine_to_merged_knots(max_deg, ek, epw, &merged, any_rational))
        .collect())
}

fn validate_and_normalize_curves(
    curves: &[NurbsCurve3D],
) -> Result<Vec<NurbsCurve3D>, PrimarySurfaceError> {
    curves
        .iter()
        .map(|c| {
            validate_clamped_knots(&c.knots, c.degree, c.control_points.len(), "section.knots")?;
            Ok(c.normalized_domain())
        })
        .collect()
}

fn elevate_all_curves(curves: &[NurbsCurve3D], max_deg: usize) -> Vec<(Vec<f64>, Vec<[f64; 4]>)> {
    curves
        .iter()
        .map(|c| {
            let pw = c.to_homogeneous();
            let (_, ek, epw) = elevate_degree_4d(c.degree, &c.knots, &pw, max_deg - c.degree);
            (ek, epw)
        })
        .collect()
}

fn merge_knot_vectors(elevated: &[(Vec<f64>, Vec<[f64; 4]>)]) -> Vec<(f64, usize)> {
    let mut merged: Vec<(f64, usize)> = Vec::new();
    for (ek, _) in elevated {
        let (uk, um) = compress_knots(ek);
        for (&k, &m) in uk.iter().zip(&um) {
            if let Some(entry) = merged
                .iter_mut()
                .find(|(mk, _)| (*mk - k).abs() <= crate::tolerances::DIRECTION_TOL)
            {
                entry.1 = entry.1.max(m);
            } else {
                merged.push((k, m));
            }
        }
    }
    merged.sort_by(|a, b| a.0.total_cmp(&b.0));
    merged
}

/// The same curve with each inner knot as often as the degree, thus each span is a Bezier curve.
pub(super) fn with_bezier_spans(curve: &NurbsCurve3D) -> NurbsCurve3D {
    let (unique, counts) = compress_knots(&curve.knots);
    let last = unique.len() - 1;
    let full = |at: usize| {
        if at == 0 || at == last {
            counts[at]
        } else {
            curve.degree
        }
    };
    let merged: Vec<_> = (0..unique.len()).map(|at| (unique[at], full(at))).collect();
    let (knots, poles) = (curve.knots.clone(), curve.to_homogeneous());
    refine_to_merged_knots(curve.degree, knots, poles, &merged, curve.weights.is_some())
}

fn refine_to_merged_knots(
    max_deg: usize,
    mut ek: Vec<f64>,
    mut epw: Vec<[f64; 4]>,
    merged: &[(f64, usize)],
    any_rational: bool,
) -> NurbsCurve3D {
    let (uk, um) = compress_knots(&ek);
    for &(target_k, target_m) in merged {
        let cur_m = uk
            .iter()
            .zip(&um)
            .find(|&(&k, _)| (k - target_k).abs() <= crate::tolerances::DIRECTION_TOL)
            .map_or(0, |(_, &m)| m);
        for _ in cur_m..target_m {
            (ek, epw) = insert_knot_4d(max_deg, &ek, &epw, target_k);
        }
    }
    NurbsCurve3D::from_homogeneous(max_deg, ek, &epw, any_rational)
}
