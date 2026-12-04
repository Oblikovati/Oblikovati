// SPDX-License-Identifier: GPL-2.0-only
//! Tensor-product NURBS surface patch representation with exact Cox-de Boor evaluation,
//! analytical partial derivatives, unit surface normal, and ADR-0044 `BrepBodyModel` export
//! (Milestone M49 P1, #4251).

use super::{
    PrimarySurfaceError,
    basis::{basis_functions, basis_functions_and_deriv, find_span, validate_clamped_knots},
    vec_cross, vec_norm,
};
use crate::feature::non_parametric_base::{
    BrepBodyModel, BrepFaceModel, BrepLumpModel, BrepShellModel, BrepSurfaceModel, BsplinePoint3,
    BsplineSurfaceModel,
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
    /// ```
    pub fn new(
        u_degree: usize,
        v_degree: usize,
        u_knots: Vec<f64>,
        v_knots: Vec<f64>,
        cv_grid: Vec<Vec<[f64; 3]>>,
        weights: Option<Vec<Vec<f64>>>,
    ) -> Result<Self, PrimarySurfaceError> {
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
        }
        validate_clamped_knots(&u_knots, u_degree, poles_u, "u_knots")?;
        validate_clamped_knots(&v_knots, v_degree, poles_v, "v_knots")?;
        if let Some(ref w_grid) = weights {
            if w_grid.len() != poles_u {
                return Err(PrimarySurfaceError::InvalidInput(format!(
                    "weights has {} U rows, expected {poles_u}",
                    w_grid.len()
                )));
            }
            for (iu, w_row) in w_grid.iter().enumerate() {
                if w_row.len() != poles_v {
                    return Err(PrimarySurfaceError::InvalidInput(format!(
                        "weights row {iu} has length {}, expected {poles_v}",
                        w_row.len()
                    )));
                }
                if w_row.iter().any(|&w| !w.is_finite() || w <= 1e-12) {
                    return Err(PrimarySurfaceError::InvalidInput(format!(
                        "weights row {iu} contains non-positive or non-finite weight"
                    )));
                }
            }
        }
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

    /// Evaluate the 3D surface point `S(u, v)` via tensor-product Cox-de Boor.
    ///
    /// Example: `let p = patch.eval(0.5, 0.5);`
    pub fn eval(&self, u: f64, v: f64) -> [f64; 3] {
        let nu = self.poles_u();
        let nv = self.poles_v();
        let (u_min, u_max) = self.u_domain();
        let (v_min, v_max) = self.v_domain();
        let uc = u.clamp(u_min, u_max);
        let vc = v.clamp(v_min, v_max);
        let uspan = find_span(nu, self.u_degree, uc, &self.u_knots);
        let vspan = find_span(nv, self.v_degree, vc, &self.v_knots);
        let bu = basis_functions(uspan, uc, self.u_degree, &self.u_knots);
        let bv = basis_functions(vspan, vc, self.v_degree, &self.v_knots);

        let mut num = [0.0; 3];
        let mut den = 0.0;
        for (a, &na) in bu.iter().enumerate() {
            let iu = uspan - self.u_degree + a;
            for (b, &mb) in bv.iter().enumerate() {
                let iv = vspan - self.v_degree + b;
                let w = self.weight_at(iu, iv);
                let coeff = na * mb * w;
                let p = self.cv_grid[iu][iv];
                num[0] += coeff * p[0];
                num[1] += coeff * p[1];
                num[2] += coeff * p[2];
                den += coeff;
            }
        }
        if den.abs() > 1e-15 {
            [num[0] / den, num[1] / den, num[2] / den]
        } else {
            num
        }
    }

    /// Evaluate the exact partial derivative `dS/du` at `(u, v)`.
    ///
    /// Example: `let t_u = patch.du(0.5, 0.5);`
    pub fn du(&self, u: f64, v: f64) -> [f64; 3] {
        let nu = self.poles_u();
        let nv = self.poles_v();
        let (u_min, u_max) = self.u_domain();
        let (v_min, v_max) = self.v_domain();
        let uc = u.clamp(u_min, u_max);
        let vc = v.clamp(v_min, v_max);
        let uspan = find_span(nu, self.u_degree, uc, &self.u_knots);
        let vspan = find_span(nv, self.v_degree, vc, &self.v_knots);
        let (bu, dbu) = basis_functions_and_deriv(uspan, uc, self.u_degree, &self.u_knots);
        let bv = basis_functions(vspan, vc, self.v_degree, &self.v_knots);
        self.rational_first_deriv(uspan, vspan, &bu, &dbu, &bv, true)
    }

    /// Evaluate the exact partial derivative `dS/dv` at `(u, v)`.
    ///
    /// Example: `let t_v = patch.dv(0.5, 0.5);`
    pub fn dv(&self, u: f64, v: f64) -> [f64; 3] {
        let nu = self.poles_u();
        let nv = self.poles_v();
        let (u_min, u_max) = self.u_domain();
        let (v_min, v_max) = self.v_domain();
        let uc = u.clamp(u_min, u_max);
        let vc = v.clamp(v_min, v_max);
        let uspan = find_span(nu, self.u_degree, uc, &self.u_knots);
        let vspan = find_span(nv, self.v_degree, vc, &self.v_knots);
        let bu = basis_functions(uspan, uc, self.u_degree, &self.u_knots);
        let (bv, dbv) = basis_functions_and_deriv(vspan, vc, self.v_degree, &self.v_knots);
        self.rational_first_deriv(uspan, vspan, &bu, &bv, &dbv, false)
    }

    /// Evaluate the unit surface normal `(du x dv) / |du x dv|` at `(u, v)`.
    /// Returns `None` at a degenerate point (e.g., a sphere pole).
    ///
    /// Example: `let n = patch.normal(0.5, 0.5);`
    pub fn normal(&self, u: f64, v: f64) -> Option<[f64; 3]> {
        let cross = vec_cross(self.du(u, v), self.dv(u, v));
        let len = vec_norm(cross);
        if len < 1e-12 {
            return None;
        }
        Some([cross[0] / len, cross[1] / len, cross[2] / len])
    }

    /// Convert to an ADR-0044 `BsplineSurfaceModel` (flat U-major poles and expanded knots).
    pub fn to_bspline_surface_model(&self) -> BsplineSurfaceModel {
        let poles_u = self.poles_u();
        let poles_v = self.poles_v();
        let mut poles = Vec::with_capacity(poles_u * poles_v);
        for row in &self.cv_grid {
            for p in row {
                poles.push(BsplinePoint3 {
                    x: p[0],
                    y: p[1],
                    z: p[2],
                });
            }
        }
        let weights = self.weights.as_ref().map(|w_grid| {
            let mut flat = Vec::with_capacity(poles_u * poles_v);
            for row in w_grid {
                flat.extend_from_slice(row);
            }
            flat
        });
        BsplineSurfaceModel {
            degree_u: self.u_degree as i32,
            degree_v: self.v_degree as i32,
            poles_u: poles_u as i32,
            poles_v: poles_v as i32,
            poles,
            weights,
            knots_u: self.u_knots.clone(),
            knots_v: self.v_knots.clone(),
            periodic_u: false,
            periodic_v: false,
        }
    }

    /// Convert this patch into an untrimmed ADR-0044 `BrepBodyModel` sheet body
    /// suitable for `TransientBrepRegistry::create_from_model_definition`.
    ///
    /// Example: `let body = patch.to_brep_body_model();`
    pub fn to_brep_body_model(&self) -> BrepBodyModel {
        BrepBodyModel {
            solid: false,
            vertices: Vec::new(),
            edges: Vec::new(),
            faces: vec![BrepFaceModel {
                surface: BrepSurfaceModel {
                    kind: "bspline".to_string(),
                    bspline: Some(self.to_bspline_surface_model()),
                    ..Default::default()
                },
                ..Default::default()
            }],
            lumps: vec![BrepLumpModel {
                shells: vec![BrepShellModel { faces: vec![0] }],
                wires: Vec::new(),
            }],
        }
    }

    /// Reconstruct a validated `NurbsSurfacePatch` from an ADR-0044 `BsplineSurfaceModel`
    /// (flat U-major poles and optional weights).
    ///
    /// Example: `let patch = NurbsSurfacePatch::from_bspline_surface_model(&bspline)?;`
    pub fn from_bspline_surface_model(
        model: &BsplineSurfaceModel,
    ) -> Result<Self, PrimarySurfaceError> {
        let u_degree = usize::try_from(model.degree_u).map_err(|_| {
            PrimarySurfaceError::InvalidInput(format!(
                "bspline surface degree_u ({}) must be non-negative",
                model.degree_u
            ))
        })?;
        let v_degree = usize::try_from(model.degree_v).map_err(|_| {
            PrimarySurfaceError::InvalidInput(format!(
                "bspline surface degree_v ({}) must be non-negative",
                model.degree_v
            ))
        })?;
        let poles_u = usize::try_from(model.poles_u).map_err(|_| {
            PrimarySurfaceError::InvalidInput(format!(
                "bspline surface poles_u ({}) must be non-negative",
                model.poles_u
            ))
        })?;
        let poles_v = usize::try_from(model.poles_v).map_err(|_| {
            PrimarySurfaceError::InvalidInput(format!(
                "bspline surface poles_v ({}) must be non-negative",
                model.poles_v
            ))
        })?;
        let expected_poles = poles_u.checked_mul(poles_v).ok_or_else(|| {
            PrimarySurfaceError::InvalidInput("bspline surface pole count overflow".into())
        })?;
        if model.poles.len() != expected_poles {
            return Err(PrimarySurfaceError::InvalidInput(format!(
                "bspline surface poles length {} does not match poles_u * poles_v ({poles_u} * {poles_v} = {expected_poles})",
                model.poles.len()
            )));
        }
        let mut cv_grid = Vec::with_capacity(poles_u);
        for iu in 0..poles_u {
            let start = iu * poles_v;
            let row = model.poles[start..start + poles_v]
                .iter()
                .map(|p| [p.x, p.y, p.z])
                .collect();
            cv_grid.push(row);
        }
        let weights = match &model.weights {
            Some(flat_w) => {
                if flat_w.len() != expected_poles {
                    return Err(PrimarySurfaceError::InvalidInput(format!(
                        "bspline surface weights length {} does not match poles_u * poles_v ({expected_poles})",
                        flat_w.len()
                    )));
                }
                let mut w_grid = Vec::with_capacity(poles_u);
                for iu in 0..poles_u {
                    let start = iu * poles_v;
                    w_grid.push(flat_w[start..start + poles_v].to_vec());
                }
                Some(w_grid)
            }
            None => None,
        };
        Self::new(
            u_degree,
            v_degree,
            model.knots_u.clone(),
            model.knots_v.clone(),
            cv_grid,
            weights,
        )
    }

    /// Extract the first B-spline surface face from an ADR-0044 `BrepBodyModel` as a
    /// `NurbsSurfacePatch`, enabling round-trip surfacing tool chaining.
    ///
    /// Example: `let patch = NurbsSurfacePatch::from_brep_body_first_surface(&body)?;`
    pub fn from_brep_body_first_surface(body: &BrepBodyModel) -> Result<Self, PrimarySurfaceError> {
        let bs = body
            .faces
            .iter()
            .find_map(|face| face.surface.bspline.as_ref())
            .ok_or_else(|| {
                PrimarySurfaceError::InvalidInput(
                    "BrepBodyModel contains no B-spline surface face".into(),
                )
            })?;
        Self::from_bspline_surface_model(bs)
    }

    fn weight_at(&self, iu: usize, iv: usize) -> f64 {
        self.weights.as_ref().map_or(1.0, |w| w[iu][iv])
    }

    fn rational_first_deriv(
        &self,
        uspan: usize,
        vspan: usize,
        bu: &[f64],
        second: &[f64],
        third: &[f64],
        is_u: bool,
    ) -> [f64; 3] {
        let (dbu, bv, dbv) = if is_u {
            (second, third, &[][..])
        } else {
            (&[][..], second, third)
        };
        let mut a_sum = [0.0; 3];
        let mut da_sum = [0.0; 3];
        let mut w_sum = 0.0;
        let mut dw_sum = 0.0;
        for (a, &na) in bu.iter().enumerate() {
            let iu = uspan - self.u_degree + a;
            let dna = if is_u { dbu[a] } else { 0.0 };
            for (b, &mb) in bv.iter().enumerate() {
                let iv = vspan - self.v_degree + b;
                let dmb = if is_u { 0.0 } else { dbv[b] };
                let w = self.weight_at(iu, iv);
                let p = self.cv_grid[iu][iv];
                let c = na * mb * w;
                let dc = if is_u { dna * mb * w } else { na * dmb * w };
                for k in 0..3 {
                    a_sum[k] += c * p[k];
                    da_sum[k] += dc * p[k];
                }
                w_sum += c;
                dw_sum += dc;
            }
        }
        if w_sum.abs() <= 1e-15 {
            return da_sum;
        }
        let inv_w2 = 1.0 / (w_sum * w_sum);
        [
            (da_sum[0] * w_sum - a_sum[0] * dw_sum) * inv_w2,
            (da_sum[1] * w_sum - a_sum[1] * dw_sum) * inv_w2,
            (da_sum[2] * w_sum - a_sum[2] * dw_sum) * inv_w2,
        ]
    }
}
