// SPDX-License-Identifier: GPL-2.0-only
//! 3D trivariate Bernstein/Bézier Free-Form Deformation (FFD) lattice rig
//! (Sederberg & Parry, 1986; Milestone M49 P4, #4259).

use super::DeformError;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use serde::{Deserialize, Serialize};

const BOUND_EPS: f64 = 1e-12;

/// 3D trivariate Bernstein/Bézier control lattice of order `(nx, ny, nz)` over an
/// axis-aligned bounding box `[min, max]`.
///
/// Control points are stored in row-major `(i, j, k)` order with index `(i * ny + j) * nz + k`.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LatticeFfdBox {
    pub min: [f64; 3],
    pub max: [f64; 3],
    pub nx: usize,
    pub ny: usize,
    pub nz: usize,
    pub control_points: Vec<[f64; 3]>,
}

impl LatticeFfdBox {
    /// Construct an identity FFD lattice over `[min, max]` with order `(nx, ny, nz)`.
    ///
    /// Every axis must satisfy `min[a] < max[a]` and order `>= 2`.
    /// For an unmodified lattice, `eval_point(p) == p` to `< 1e-12`.
    ///
    /// Example: `let ffd = LatticeFfdBox::from_bounds([0.0; 3], [10.0, 10.0, 10.0], 3, 3, 2)?;`
    pub fn from_bounds(
        min: [f64; 3],
        max: [f64; 3],
        nx: usize,
        ny: usize,
        nz: usize,
    ) -> Result<Self, DeformError> {
        if min.iter().any(|c| !c.is_finite()) || max.iter().any(|c| !c.is_finite()) {
            return Err(DeformError::InvalidInput(
                "lattice bounds must be finite".into(),
            ));
        }
        for axis in 0..3 {
            if max[axis] - min[axis] <= BOUND_EPS {
                return Err(DeformError::InvalidInput(format!(
                    "lattice max[{axis}] ({}) must be strictly greater than min[{axis}] ({})",
                    max[axis], min[axis]
                )));
            }
        }
        if nx < 2 || ny < 2 || nz < 2 {
            return Err(DeformError::InvalidInput(format!(
                "lattice orders ({nx}, {ny}, {nz}) must each be >= 2"
            )));
        }

        let mut control_points = Vec::with_capacity(nx * ny * nz);
        let dx = (max[0] - min[0]) / (nx - 1) as f64;
        let dy = (max[1] - min[1]) / (ny - 1) as f64;
        let dz = (max[2] - min[2]) / (nz - 1) as f64;
        for i in 0..nx {
            let x = min[0] + i as f64 * dx;
            for j in 0..ny {
                let y = min[1] + j as f64 * dy;
                for k in 0..nz {
                    let z = min[2] + k as f64 * dz;
                    control_points.push([x, y, z]);
                }
            }
        }

        Ok(Self {
            min,
            max,
            nx,
            ny,
            nz,
            control_points,
        })
    }

    /// Return the 3D position of lattice control point `(i, j, k)`.
    ///
    /// Example: `let cp = ffd.lattice_point(1, 1, 0)?;`
    pub fn lattice_point(&self, i: usize, j: usize, k: usize) -> Result<[f64; 3], DeformError> {
        let idx = self.flat_index(i, j, k)?;
        Ok(self.control_points[idx])
    }

    /// Translate lattice control point `(i, j, k)` by `delta`.
    ///
    /// Example: `ffd.move_lattice_point(1, 1, 1, [0.0, 0.0, 2.5])?;`
    pub fn move_lattice_point(
        &mut self,
        i: usize,
        j: usize,
        k: usize,
        delta: [f64; 3],
    ) -> Result<(), DeformError> {
        if delta.iter().any(|c| !c.is_finite()) {
            return Err(DeformError::InvalidInput(
                "lattice displacement delta must be finite".into(),
            ));
        }
        let idx = self.flat_index(i, j, k)?;
        self.control_points[idx][0] += delta[0];
        self.control_points[idx][1] += delta[1];
        self.control_points[idx][2] += delta[2];
        Ok(())
    }

    /// Evaluate the trivariate Bernstein FFD mapping at world point `p`.
    ///
    /// Example: `let q = ffd.eval_point([5.0, 5.0, 5.0]);`
    pub fn eval_point(&self, p: [f64; 3]) -> [f64; 3] {
        let s = (p[0] - self.min[0]) / (self.max[0] - self.min[0]);
        let t = (p[1] - self.min[1]) / (self.max[1] - self.min[1]);
        let u = (p[2] - self.min[2]) / (self.max[2] - self.min[2]);

        let bx = bernstein_basis(self.nx - 1, s);
        let by = bernstein_basis(self.ny - 1, t);
        let bz = bernstein_basis(self.nz - 1, u);

        let mut out = [0.0; 3];
        for (i, &bi) in bx.iter().enumerate() {
            for (j, &bj) in by.iter().enumerate() {
                let bij = bi * bj;
                let row_offset = (i * self.ny + j) * self.nz;
                for (k, &bk) in bz.iter().enumerate() {
                    let w = bij * bk;
                    let cp = self.control_points[row_offset + k];
                    out[0] += w * cp[0];
                    out[1] += w * cp[1];
                    out[2] += w * cp[2];
                }
            }
        }
        out
    }

    /// Deform a 3D point through this FFD lattice (alias for `eval_point`).
    ///
    /// Example: `let q = ffd.deform_point([2.0, 3.0, 4.0]);`
    pub fn deform_point(&self, p: [f64; 3]) -> [f64; 3] {
        self.eval_point(p)
    }

    /// Deform a 3D NURBS curve by transforming its control points through the lattice,
    /// preserving degree, knot vector, rational weights, and periodicity.
    ///
    /// Example: `let deformed = ffd.deform_curve(&curve)?;`
    pub fn deform_curve(&self, curve: &NurbsCurve3D) -> Result<NurbsCurve3D, DeformError> {
        self.validate()?;
        let mut control_points = Vec::with_capacity(curve.control_points.len());
        for &pt in &curve.control_points {
            let deformed = self.deform_point(pt);
            if deformed.iter().any(|c| !c.is_finite()) {
                return Err(DeformError::InvalidInput(
                    "deformed curve control point is non-finite".into(),
                ));
            }
            control_points.push(deformed);
        }
        Ok(NurbsCurve3D {
            degree: curve.degree,
            control_points,
            weights: curve.weights.clone(),
            knots: curve.knots.clone(),
            periodic: curve.periodic,
        })
    }

    /// Deform a tensor-product NURBS surface patch by transforming its control vertex grid
    /// through the lattice, preserving degrees, knot vectors, and rational weights.
    ///
    /// Example: `let deformed = ffd.deform_surface(&patch)?;`
    pub fn deform_surface(
        &self,
        patch: &NurbsSurfacePatch,
    ) -> Result<NurbsSurfacePatch, DeformError> {
        self.validate()?;
        let mut cv_grid = Vec::with_capacity(patch.cv_grid.len());
        for row in &patch.cv_grid {
            let mut new_row = Vec::with_capacity(row.len());
            for &pt in row {
                let deformed = self.deform_point(pt);
                if deformed.iter().any(|c| !c.is_finite()) {
                    return Err(DeformError::InvalidInput(
                        "deformed surface control point is non-finite".into(),
                    ));
                }
                new_row.push(deformed);
            }
            cv_grid.push(new_row);
        }
        Ok(NurbsSurfacePatch::new(
            patch.u_degree,
            patch.v_degree,
            patch.u_knots.clone(),
            patch.v_knots.clone(),
            cv_grid,
            patch.weights.clone(),
        )?)
    }

    fn validate(&self) -> Result<(), DeformError> {
        if self.nx < 2 || self.ny < 2 || self.nz < 2 {
            return Err(DeformError::InvalidInput(format!(
                "lattice orders ({}, {}, {}) must each be >= 2",
                self.nx, self.ny, self.nz
            )));
        }
        let expected = self.nx * self.ny * self.nz;
        if self.control_points.len() != expected {
            return Err(DeformError::InvalidInput(format!(
                "lattice control_points length {} does not match nx*ny*nz ({expected})",
                self.control_points.len()
            )));
        }
        for axis in 0..3 {
            if !self.min[axis].is_finite()
                || !self.max[axis].is_finite()
                || self.max[axis] - self.min[axis] <= BOUND_EPS
            {
                return Err(DeformError::InvalidInput(format!(
                    "lattice bounds along axis {axis} are invalid"
                )));
            }
        }
        Ok(())
    }

    fn flat_index(&self, i: usize, j: usize, k: usize) -> Result<usize, DeformError> {
        if i >= self.nx || j >= self.ny || k >= self.nz {
            return Err(DeformError::IndexOutOfBounds {
                index: (i, j, k),
                order: (self.nx, self.ny, self.nz),
            });
        }
        Ok((i * self.ny + j) * self.nz + k)
    }
}

/// Evaluate all `degree + 1` Bernstein basis polynomials `B_{i, degree}(tau)` via
/// the recurrence relation (exact linear precision for all real `tau`).
fn bernstein_basis(degree: usize, tau: f64) -> Vec<f64> {
    let mut b = vec![0.0; degree + 1];
    b[0] = 1.0;
    let one_minus_tau = 1.0 - tau;
    for d in 1..=degree {
        let mut saved = 0.0;
        for val in b.iter_mut().take(d) {
            let temp = *val;
            *val = saved + one_minus_tau * temp;
            saved = tau * temp;
        }
        b[d] = saved;
    }
    b
}
