// SPDX-License-Identifier: GPL-2.0-only
//! Surface trimming, untrimming, curve-on-surface projection/intersection, and Class-A surface
//! extension (Milestone M49 P2, #4253).

pub mod cos;
mod cos_fit;
mod cos_intersect;
pub mod extend;
mod extend_helpers;
pub mod trim;
pub mod trim_3d;
pub mod trim_chain;
mod uv_notch;
mod uv_poly;

#[cfg(test)]
mod cos_fit_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_uv_notch;

pub use cos::{CurveOnSurface2D, project_curve_onto_surface};
pub use cos_intersect::surface_plane_section_curve;
pub use extend::{ExtendMode, extend_surface_edge};
pub use trim::{TrimKeepRegion, UntrimStages, trim_surface_with_uv_loop, untrim_surface_stages};
pub use trim_3d::{trim_surface_by_3d_curve, trim_surface_by_plane};
pub use trim_chain::{trim_body_by_3d_curve, trim_body_by_plane, trim_body_with_uv_loop};

use super::primary_surfaces::PrimarySurfaceError;
use std::fmt;

/// Error returned by M49 P2 surface trim, extend, COS, and shell orientation operations.
#[derive(Clone, Debug, PartialEq)]
pub enum TrimExtendError {
    InvalidInput(String),
    SolverDidNotConverge(String),
    NoIntersection(String),
    GeometryError(String),
}

impl fmt::Display for TrimExtendError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::InvalidInput(msg) => write!(f, "invalid trim/extend input: {msg}"),
            Self::SolverDidNotConverge(msg) => {
                write!(f, "surfacing solver did not converge: {msg}")
            }
            Self::NoIntersection(msg) => write!(f, "no surface intersection found: {msg}"),
            Self::GeometryError(msg) => write!(f, "surfacing geometry error: {msg}"),
        }
    }
}

impl std::error::Error for TrimExtendError {}

impl From<PrimarySurfaceError> for TrimExtendError {
    fn from(err: PrimarySurfaceError) -> Self {
        Self::GeometryError(err.to_string())
    }
}

/// Solve an `n x n` dense linear system `A x = b` via Gaussian elimination with partial pivoting.
pub(crate) fn solve_dense_system(
    mut a: Vec<Vec<f64>>,
    mut b: Vec<Vec<f64>>,
) -> Result<Vec<Vec<f64>>, TrimExtendError> {
    let n = a.len();
    if n == 0 || b.len() != n {
        return Err(TrimExtendError::InvalidInput(format!(
            "linear system dimension mismatch: A={n}, b={}",
            b.len()
        )));
    }
    let rhs_cols = b[0].len();
    for col in 0..n {
        let mut pivot_row = col;
        let mut max_val = a[col][col].abs();
        for (row, a_row) in a.iter().enumerate().skip(col + 1) {
            let v = a_row[col].abs();
            if v > max_val {
                max_val = v;
                pivot_row = row;
            }
        }
        if max_val < crate::tolerances::ULTRA_FINE_TOL {
            return Err(TrimExtendError::SolverDidNotConverge(format!(
                "singular matrix at column {col} (pivot {max_val:.3e})"
            )));
        }
        if pivot_row != col {
            a.swap(col, pivot_row);
            b.swap(col, pivot_row);
        }
        let (head_a, tail_a) = a.split_at_mut(col + 1);
        let (head_b, tail_b) = b.split_at_mut(col + 1);
        let pivot_a = &head_a[col];
        let pivot_b = &head_b[col];
        let pivot = pivot_a[col];
        for (a_row, b_row) in tail_a.iter_mut().zip(tail_b.iter_mut()) {
            let factor = a_row[col] / pivot;
            if factor.abs() < crate::tolerances::SQUARED_LENGTH_TOL {
                continue;
            }
            for (dst, &src) in a_row[col..n].iter_mut().zip(&pivot_a[col..n]) {
                *dst -= factor * src;
            }
            for (dst, &src) in b_row[..rhs_cols].iter_mut().zip(&pivot_b[..rhs_cols]) {
                *dst -= factor * src;
            }
        }
    }
    let mut x = vec![vec![0.0; rhs_cols]; n];
    for i in (0..n).rev() {
        for c in 0..rhs_cols {
            let mut sum = b[i][c];
            for k in (i + 1)..n {
                sum -= a[i][k] * x[k][c];
            }
            x[i][c] = sum / a[i][i];
        }
    }
    Ok(x)
}
