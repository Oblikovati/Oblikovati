// SPDX-License-Identifier: GPL-2.0-only
//! 3D trivariate Bernstein/Bézier Free-Form Deformation (FFD) lattice rig
//! (Sederberg & Parry, 1986; Milestone M49 P4, #4259).

use super::DeformError;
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
        validate_lattice_bounds(min, max, nx, ny, nz)?;
        let control_points = uniform_lattice_points(min, max, nx, ny, nz);
        Ok(Self {
            min,
            max,
            nx,
            ny,
            nz,
            control_points,
        })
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
        let bx = bernstein_basis(
            self.nx - 1,
            (p[0] - self.min[0]) / (self.max[0] - self.min[0]),
        );
        let by = bernstein_basis(
            self.ny - 1,
            (p[1] - self.min[1]) / (self.max[1] - self.min[1]),
        );
        let bz = bernstein_basis(
            self.nz - 1,
            (p[2] - self.min[2]) / (self.max[2] - self.min[2]),
        );
        let mut out = [0.0; 3];
        for (i, &bi) in bx.iter().enumerate() {
            for (j, &bj) in by.iter().enumerate() {
                let row = &self.control_points[(i * self.ny + j) * self.nz..];
                accum_z_row(&mut out, row, &bz, bi * bj);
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

    /// Deform a tensor-product NURBS surface patch by transforming its control vertex grid
    /// through the lattice, preserving degrees, knot vectors, and rational weights.
    ///
    /// Example: `let deformed = ffd.deform_surface(&patch)?;`
    pub fn deform_surface(
        &self,
        patch: &NurbsSurfacePatch,
    ) -> Result<NurbsSurfacePatch, DeformError> {
        self.validate()?;
        let cv_grid = patch
            .cv_grid
            .iter()
            .map(|row| self.deform_cv_row(row))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(NurbsSurfacePatch::new(
            patch.u_degree,
            patch.v_degree,
            patch.u_knots.clone(),
            patch.v_knots.clone(),
            cv_grid,
            patch.weights.clone(),
        )?)
    }

    fn deform_cv_row(&self, row: &[[f64; 3]]) -> Result<Vec<[f64; 3]>, DeformError> {
        row.iter()
            .map(|&pt| {
                let q = self.deform_point(pt);
                if q.iter().any(|c| !c.is_finite()) {
                    return Err(DeformError::InvalidInput(
                        "deformed surface control point is non-finite".into(),
                    ));
                }
                Ok(q)
            })
            .collect()
    }

    fn validate(&self) -> Result<(), DeformError> {
        validate_lattice_bounds(self.min, self.max, self.nx, self.ny, self.nz)?;
        let expected = self.nx * self.ny * self.nz;
        if self.control_points.len() != expected {
            return Err(DeformError::InvalidInput(format!(
                "lattice control_points length {} does not match nx*ny*nz ({expected})",
                self.control_points.len()
            )));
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

fn validate_lattice_bounds(
    min: [f64; 3],
    max: [f64; 3],
    nx: usize,
    ny: usize,
    nz: usize,
) -> Result<(), DeformError> {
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
    Ok(())
}

fn uniform_lattice_points(
    min: [f64; 3],
    max: [f64; 3],
    nx: usize,
    ny: usize,
    nz: usize,
) -> Vec<[f64; 3]> {
    let mut pts = Vec::with_capacity(nx * ny * nz);
    let step = [
        (max[0] - min[0]) / (nx - 1) as f64,
        (max[1] - min[1]) / (ny - 1) as f64,
        (max[2] - min[2]) / (nz - 1) as f64,
    ];
    for i in 0..nx {
        for j in 0..ny {
            for k in 0..nz {
                pts.push([
                    min[0] + i as f64 * step[0],
                    min[1] + j as f64 * step[1],
                    min[2] + k as f64 * step[2],
                ]);
            }
        }
    }
    pts
}

fn accum_z_row(out: &mut [f64; 3], row: &[[f64; 3]], bz: &[f64], bij: f64) {
    for (k, &bk) in bz.iter().enumerate() {
        let w = bij * bk;
        out[0] += w * row[k][0];
        out[1] += w * row[k][1];
        out[2] += w * row[k][2];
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
