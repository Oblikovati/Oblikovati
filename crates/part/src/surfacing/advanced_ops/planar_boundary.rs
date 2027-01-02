// SPDX-License-Identifier: GPL-2.0-only
//! The test that a boundary is planar, for a patch that permits no other one (#4405).
use super::planar_offset::{best_fit_plane, sample_smooth_boundary};
use crate::{surfacing::NurbsCurve3D, vec3};

/// How far a planar boundary can leave its plane in cm.
const PLANAR_CM: f64 = 1.0e-3; // tol:class-a-g0 — 0.01 mm

/// Refuse curves that no plane contains. The plane is the best one for all of the curves.
///
/// Example: `require_planar(&[circle])?;`
pub(crate) fn require_planar(curves: &[NurbsCurve3D]) -> Result<(), String> {
    let samples: Vec<_> = curves.iter().flat_map(sample_smooth_boundary).collect();
    let (centre, normal) = best_fit_plane(&samples)?;
    let heights = samples
        .iter()
        .map(|at| vec3::dot(vec3::sub(*at, centre), normal).abs());
    let farthest = heights.fold(0.0, f64::max);
    match farthest <= PLANAR_CM {
        true => Ok(()),
        false => Err(format!(
            "a boundary that is {:.3} mm away from its plane: expected planar curves, not more than {} mm away",
            10.0 * farthest,
            10.0 * PLANAR_CM
        )),
    }
}

#[cfg(test)]
#[path = "planar_boundary_tests.rs"]
mod tests;
