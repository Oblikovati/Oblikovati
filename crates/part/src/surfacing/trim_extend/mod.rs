// SPDX-License-Identifier: GPL-2.0-only
//! Surface trimming, untrimming, curve-on-surface projection/intersection, and Class-A surface
//! extension (Milestone M49 P2, #4253).

pub mod cos;
mod cos_compose;
mod cos_fit;
mod cos_intersect;
mod cos_offset;
mod curve_loop;
mod edge_distance;
pub mod extend;
mod extend_helpers;
mod extend_merge;
mod face_polygons;
mod open_cut;
mod straight_runs;
pub mod trim;
pub mod trim_3d;
pub mod trim_chain;
mod trim_regions;
mod uv_arrangement;
mod uv_notch;
mod uv_poly;

#[cfg(test)]
mod cos_fit_tests;
#[cfg(test)]
mod cos_offset_tests;
#[cfg(test)]
mod extension_tests;
#[cfg(test)]
mod open_cut_tests;
#[cfg(test)]
mod straight_runs_tests;
#[cfg(test)]
mod tests;
#[cfg(test)]
mod tests_uv_notch;
#[cfg(test)]
mod trim_stage_tests;

pub use cos::{CurveOnSurface2D, project_curve_onto_surface};
pub(crate) use cos_compose::{foot_on_patch, space_curve};
pub use cos_intersect::surface_plane_section_curve;
pub use cos_offset::offset_curve_on_surface;
pub(crate) use curve_loop::trim_surface_along_curve;
pub(crate) use edge_distance::{distance_to_edge, side_ahead};
pub use extend::{ExtendMode, extend_surface_edge, extension_of_edge};
pub(crate) use extend_helpers::{reverse_u_preserving_domain, transpose_patch};
pub use trim::{TrimKeepRegion, UntrimStages, trim_surface_with_uv_loop, untrim_surface_stages};
pub(crate) use trim::{UvRegion, signed_area_2d, trim_surface_to_regions};
pub use trim_3d::{trim_surface_by_3d_curve, trim_surface_by_plane};
pub(crate) use trim_chain::trim_body_by_uv_line;
pub use trim_chain::{trim_body_by_3d_curve, trim_body_by_plane, trim_body_with_uv_loop};

pub use trim_regions::{RegionAction, RegionPin};
pub(crate) use trim_regions::{TrimLine, require_short_projection, trim_body_at_pins};
pub(crate) use uv_poly::point_in_polygon;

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
        let msg = format!("linear system dimension mismatch: A={n}, b={}", b.len());
        return Err(TrimExtendError::InvalidInput(msg));
    }
    for col in 0..n {
        eliminate_dense_col(&mut a, &mut b, col)?;
    }
    Ok(back_substitute_dense(&a, &b))
}

fn eliminate_dense_col(
    a: &mut [Vec<f64>],
    b: &mut [Vec<f64>],
    col: usize,
) -> Result<(), TrimExtendError> {
    let (pivot_row, max_val) = a[col..]
        .iter()
        .enumerate()
        .map(|(i, row)| (col + i, row[col].abs()))
        .max_by(|x, y| x.1.total_cmp(&y.1))
        .unwrap_or((col, 0.0));
    if max_val < crate::tolerances::ULTRA_FINE_TOL {
        let msg = format!("singular matrix at column {col} (pivot {max_val:.3e})");
        return Err(TrimExtendError::SolverDidNotConverge(msg));
    }
    a.swap(col, pivot_row);
    b.swap(col, pivot_row);
    eliminate_dense_rows(a, b, col);
    Ok(())
}

fn eliminate_dense_rows(a: &mut [Vec<f64>], b: &mut [Vec<f64>], col: usize) {
    let (n, rhs_cols) = (a.len(), b[0].len());
    let (head_a, tail_a) = a.split_at_mut(col + 1);
    let (head_b, tail_b) = b.split_at_mut(col + 1);
    let (pivot_a, pivot_b, pivot) = (&head_a[col], &head_b[col], head_a[col][col]);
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

fn back_substitute_dense(a: &[Vec<f64>], b: &[Vec<f64>]) -> Vec<Vec<f64>> {
    let (n, rhs_cols) = (a.len(), b[0].len());
    let mut x = vec![vec![0.0; rhs_cols]; n];
    for i in (0..n).rev() {
        for c in 0..rhs_cols {
            let sum: f64 = ((i + 1)..n).map(|k| a[i][k] * x[k][c]).sum();
            x[i][c] = (b[i][c] - sum) / a[i][i];
        }
    }
    x
}
