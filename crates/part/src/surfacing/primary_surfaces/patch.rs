// SPDX-License-Identifier: GPL-2.0-only
//! Tensor-product NURBS surface patch representation with exact Cox-de Boor evaluation,
//! analytical partial derivatives, unit surface normal, and ADR-0044 `BrepBodyModel` export
//! (Milestone M49 P1, #4251).

use super::{
    PrimarySurfaceError,
    basis::{
        MAX_STACK_DEGREE, basis_functions, basis_functions_and_deriv,
        basis_functions_and_deriv_into, basis_functions_into, find_span, validate_clamped_knots,
    },
    vec_cross, vec_norm,
};
use serde::{Deserialize, Serialize};

/// Tensor-product NURBS surface patch in U-major grid layout (`cv_grid[iu][iv]`).
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct NurbsSurfacePatch {
    pub u_degree: usize,
    pub v_degree: usize,
    pub u_knots: Vec<f64>,
    pub v_knots: Vec<f64>,
    /// Control vertex grid indexed `[iu][iv]` (`poles_u` rows of `poles_v` 3D points).
    pub cv_grid: Vec<Vec<[f64; 3]>>,
    /// Optional positive rational weights with identical `[iu][iv]` dimensions.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weights: Option<Vec<Vec<f64>>>,
}

impl NurbsSurfacePatch {
    /// Construct and validate a tensor-product NURBS surface patch.
    ///
    /// Example:
    /// ```ignore
    /// let patch = NurbsSurfacePatch::new(1, 1, vec![0.0, 0.0, 1.0, 1.0], vec![0.0, 0.0, 1.0, 1.0], grid, None)?;
    /// ```ignore
    pub fn new(
        u_degree: usize,
        v_degree: usize,
        u_knots: Vec<f64>,
        v_knots: Vec<f64>,
        cv_grid: Vec<Vec<[f64; 3]>>,
        weights: Option<Vec<Vec<f64>>>,
    ) -> Result<Self, PrimarySurfaceError> {
        let degs = (u_degree, v_degree);
        validate_patch_inputs(degs, (&u_knots, &v_knots), &cv_grid, weights.as_deref())?;
        Ok(Self {
            u_degree,
            v_degree,
            u_knots,
            v_knots,
            cv_grid,
            weights,
        })
    }

    /// Number of control points in U.
    pub fn poles_u(&self) -> usize {
        self.cv_grid.len()
    }

    /// Number of control points in V.
    pub fn poles_v(&self) -> usize {
        self.cv_grid.first().map_or(0, Vec::len)
    }

    /// Valid U parameter domain `[u_min, u_max]`.
    pub fn u_domain(&self) -> (f64, f64) {
        (self.u_knots[self.u_degree], self.u_knots[self.poles_u()])
    }

    /// Valid V parameter domain `[v_min, v_max]`.
    pub fn v_domain(&self) -> (f64, f64) {
        (self.v_knots[self.v_degree], self.v_knots[self.poles_v()])
    }

    /// The place inside the domain, and the knot span of each direction there.
    ///
    /// Example: `let (u, v, row, column) = patch.clamped_spans(0.5, 0.5);`
    pub(crate) fn clamped_spans(&self, u: f64, v: f64) -> (f64, f64, usize, usize) {
        let ((u0, u1), (v0, v1)) = (self.u_domain(), self.v_domain());
        let (uc, vc) = (u.clamp(u0, u1), v.clamp(v0, v1));
        let uspan = find_span(self.poles_u(), self.u_degree, uc, &self.u_knots);
        let vspan = find_span(self.poles_v(), self.v_degree, vc, &self.v_knots);
        (uc, vc, uspan, vspan)
    }

    /// Evaluate the 3D surface point `S(u, v)` via tensor-product Cox-de Boor.
    ///
    /// Example: `let p = patch.eval(0.5, 0.5);`
    pub fn eval(&self, u: f64, v: f64) -> [f64; 3] {
        let (uc, vc, uspan, vspan) = self.clamped_spans(u, v);
        if self.u_degree <= MAX_STACK_DEGREE && self.v_degree <= MAX_STACK_DEGREE {
            let (mut bu, mut bv) = ([0.0; MAX_STACK_DEGREE + 1], [0.0; MAX_STACK_DEGREE + 1]);
            basis_functions_into(uspan, uc, self.u_degree, &self.u_knots, &mut bu);
            basis_functions_into(vspan, vc, self.v_degree, &self.v_knots, &mut bv);
            return self.eval_from_basis(
                uspan,
                vspan,
                &bu[..=self.u_degree],
                &bv[..=self.v_degree],
            );
        }
        let bu = basis_functions(uspan, uc, self.u_degree, &self.u_knots);
        let bv = basis_functions(vspan, vc, self.v_degree, &self.v_knots);
        self.eval_from_basis(uspan, vspan, &bu, &bv)
    }

    /// Evaluate `(S(u, v), dS/du, dS/dv)` in a single allocation-free pass for standard degrees.
    ///
    /// Example: `let (pt, du, dv) = patch.eval_with_partials(0.5, 0.5);`
    pub fn eval_with_partials(&self, u: f64, v: f64) -> ([f64; 3], [f64; 3], [f64; 3]) {
        let (uc, vc, uspan, vspan) = self.clamped_spans(u, v);
        if self.u_degree <= MAX_STACK_DEGREE && self.v_degree <= MAX_STACK_DEGREE {
            return self.eval_partials_stack((uc, vc), (uspan, vspan));
        }
        let (bu, dbu) = basis_functions_and_deriv(uspan, uc, self.u_degree, &self.u_knots);
        let (bv, dbv) = basis_functions_and_deriv(vspan, vc, self.v_degree, &self.v_knots);
        self.eval_partials_from_basis((uspan, vspan), (&bu, &dbu), (&bv, &dbv))
    }

    fn eval_partials_stack(
        &self,
        (uc, vc): (f64, f64),
        (uspan, vspan): (usize, usize),
    ) -> ([f64; 3], [f64; 3], [f64; 3]) {
        let (mut bu, mut dbu) = ([0.0; MAX_STACK_DEGREE + 1], [0.0; MAX_STACK_DEGREE + 1]);
        let (mut bv, mut dbv) = ([0.0; MAX_STACK_DEGREE + 1], [0.0; MAX_STACK_DEGREE + 1]);
        basis_functions_and_deriv_into(uspan, uc, self.u_degree, &self.u_knots, &mut bu, &mut dbu);
        basis_functions_and_deriv_into(vspan, vc, self.v_degree, &self.v_knots, &mut bv, &mut dbv);
        let (u_end, v_end) = (self.u_degree, self.v_degree);
        self.eval_partials_from_basis(
            (uspan, vspan),
            (&bu[..=u_end], &dbu[..=u_end]),
            (&bv[..=v_end], &dbv[..=v_end]),
        )
    }

    /// Evaluate both the 3D surface point `S(u, v)` and unit normal in a single pass.
    /// Returns `None` at a degenerate point.
    ///
    /// Example: `let (pt, n) = patch.eval_point_and_normal(0.5, 0.5)?;`
    pub fn eval_point_and_normal(&self, u: f64, v: f64) -> Option<([f64; 3], [f64; 3])> {
        let (pt, du, dv) = self.eval_with_partials(u, v);
        let cross = vec_cross(du, dv);
        let len = vec_norm(cross);
        if len < crate::tolerances::SINGULARITY_TOL {
            return None;
        }
        Some((pt, [cross[0] / len, cross[1] / len, cross[2] / len]))
    }

    /// Evaluate the exact partial derivative `dS/du` at `(u, v)`.
    ///
    /// Example: `let t_u = patch.du(0.5, 0.5);`
    pub fn du(&self, u: f64, v: f64) -> [f64; 3] {
        self.eval_with_partials(u, v).1
    }

    /// Evaluate the exact partial derivative `dS/dv` at `(u, v)`.
    ///
    /// Example: `let t_v = patch.dv(0.5, 0.5);`
    pub fn dv(&self, u: f64, v: f64) -> [f64; 3] {
        self.eval_with_partials(u, v).2
    }

    /// Evaluate the unit surface normal `(du x dv) / |du x dv|` at `(u, v)`.
    /// Returns `None` at a degenerate point (e.g., a sphere pole).
    ///
    /// Example: `let n = patch.normal(0.5, 0.5);`
    pub fn normal(&self, u: f64, v: f64) -> Option<[f64; 3]> {
        self.eval_point_and_normal(u, v).map(|(_, n)| n)
    }

    fn weight_at(&self, iu: usize, iv: usize) -> f64 {
        self.weights.as_ref().map_or(1.0, |w| w[iu][iv])
    }

    fn eval_from_basis(&self, uspan: usize, vspan: usize, bu: &[f64], bv: &[f64]) -> [f64; 3] {
        let (mut num, mut den) = ([0.0; 3], 0.0);
        for (a, &na) in bu.iter().enumerate() {
            let iu = uspan - self.u_degree + a;
            for (b, &mb) in bv.iter().enumerate() {
                let iv = vspan - self.v_degree + b;
                let c = na * mb * self.weight_at(iu, iv);
                let p = self.cv_grid[iu][iv];
                (num, den) = (
                    [num[0] + c * p[0], num[1] + c * p[1], num[2] + c * p[2]],
                    den + c,
                );
            }
        }
        if den.abs() > crate::tolerances::MACHINE_GUARD_TOL {
            [num[0] / den, num[1] / den, num[2] / den]
        } else {
            num
        }
    }

    fn eval_partials_from_basis(
        &self,
        (uspan, vspan): (usize, usize),
        (bu, dbu): (&[f64], &[f64]),
        (bv, dbv): (&[f64], &[f64]),
    ) -> ([f64; 3], [f64; 3], [f64; 3]) {
        let mut acc = PartialAccum::default();
        for (a, (&na, &dna)) in bu.iter().zip(dbu).enumerate() {
            let iu = uspan - self.u_degree + a;
            for (b, (&mb, &dmb)) in bv.iter().zip(dbv).enumerate() {
                let iv = vspan - self.v_degree + b;
                let w = self.weight_at(iu, iv);
                acc.add(
                    self.cv_grid[iu][iv],
                    (na * mb * w, dna * mb * w, na * dmb * w),
                );
            }
        }
        acc.finish()
    }
}

#[derive(Default)]
struct PartialAccum {
    a: [f64; 3],
    au: [f64; 3],
    av: [f64; 3],
    w: f64,
    wu: f64,
    wv: f64,
}

impl PartialAccum {
    fn add(&mut self, p: [f64; 3], (c, cu, cv): (f64, f64, f64)) {
        for i in 0..3 {
            self.a[i] += c * p[i];
            self.au[i] += cu * p[i];
            self.av[i] += cv * p[i];
        }
        (self.w, self.wu, self.wv) = (self.w + c, self.wu + cu, self.wv + cv);
    }

    fn finish(self) -> ([f64; 3], [f64; 3], [f64; 3]) {
        if self.w.abs() <= crate::tolerances::MACHINE_GUARD_TOL {
            return (self.a, self.au, self.av);
        }
        let inv = 1.0 / self.w;
        let pt = [0, 1, 2].map(|i| self.a[i] * inv);
        let du = [0, 1, 2].map(|i| (self.au[i] - pt[i] * self.wu) * inv);
        let dv = [0, 1, 2].map(|i| (self.av[i] - pt[i] * self.wv) * inv);
        (pt, du, dv)
    }
}

fn validate_patch_inputs(
    (u_deg, v_deg): (usize, usize),
    (uk, vk): (&[f64], &[f64]),
    cv_grid: &[Vec<[f64; 3]>],
    weights: Option<&[Vec<f64>]>,
) -> Result<(), PrimarySurfaceError> {
    let (pu, pv) = validate_cv_grid(cv_grid)?;
    validate_clamped_knots(uk, u_deg, pu, "u_knots")?;
    validate_clamped_knots(vk, v_deg, pv, "v_knots")?;
    if let Some(w) = weights {
        validate_weight_grid(w, pu, pv)?;
    }
    Ok(())
}

fn validate_cv_grid(cv_grid: &[Vec<[f64; 3]>]) -> Result<(usize, usize), PrimarySurfaceError> {
    let poles_u = cv_grid.len();
    if poles_u < 2 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cv_grid must have at least 2 U rows, got {poles_u}"
        )));
    }
    let poles_v = cv_grid[0].len();
    if poles_v < 2 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cv_grid must have at least 2 V columns, got {poles_v}"
        )));
    }
    for (iu, row) in cv_grid.iter().enumerate() {
        validate_cv_row(iu, row, poles_v)?;
    }
    Ok((poles_u, poles_v))
}

fn validate_cv_row(iu: usize, row: &[[f64; 3]], poles_v: usize) -> Result<(), PrimarySurfaceError> {
    if row.len() != poles_v {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cv_grid row {iu} has length {}, expected {poles_v}",
            row.len()
        )));
    }
    if row.iter().any(|p| p.iter().any(|c| !c.is_finite())) {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cv_grid row {iu} contains non-finite coordinates"
        )));
    }
    Ok(())
}

fn validate_weight_grid(
    w_grid: &[Vec<f64>],
    poles_u: usize,
    poles_v: usize,
) -> Result<(), PrimarySurfaceError> {
    if w_grid.len() != poles_u {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "weights has {} U rows, expected {poles_u}",
            w_grid.len()
        )));
    }
    for (iu, w_row) in w_grid.iter().enumerate() {
        validate_weight_row(iu, w_row, poles_v)?;
    }
    Ok(())
}

fn validate_weight_row(iu: usize, w_row: &[f64], pv: usize) -> Result<(), PrimarySurfaceError> {
    if w_row.len() != pv {
        let len = w_row.len();
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "weights row {iu} has length {len}, expected {pv}"
        )));
    }
    if w_row
        .iter()
        .any(|&w| !w.is_finite() || w <= crate::tolerances::SINGULARITY_TOL)
    {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "weights row {iu} contains non-positive or non-finite weight"
        )));
    }
    Ok(())
}
