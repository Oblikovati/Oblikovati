// SPDX-License-Identifier: GPL-2.0-only
//! Non-destructive UVN control-vertex sculpting (`SurfacingOperation::CvSculpt`, M49 #4249, #4253).

use super::SurfacingOperation;
use crate::surfacing::{
    cv_edit::ProportionalFalloff,
    primary_surfaces::{NurbsSurfacePatch, PrimarySurfaceError},
};
use crate::vec3;
use serde::{Deserialize, Serialize};

const FRAME_EPS: f64 = 1e-10;

/// Single control-vertex local UVN displacement stored in `SurfacingOperation::CvSculpt`.
///
/// `delta_uvn` is `[du, dv, dn]` in model units (cm), applied along the normalized local
/// `(dS/du, dS/dv, normal)` frame evaluated at the CV's Greville abscissa `(u_i, v_j)`.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CvSculptOffset {
    pub u_index: usize,
    pub v_index: usize,
    pub delta_uvn: [f64; 3],
}

/// The area around a moved control vertex in which the other vertices follow it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct CvSculptReach {
    /// The distance in cm from the moved vertex at which a vertex does not move.
    pub radius: f64,
    pub shape: ProportionalFalloff,
}

impl CvSculptReach {
    /// The offset of each vertex of `base` that is in the area around `moved`, with `moved` too.
    fn spread(self, base: &NurbsSurfacePatch, moved: &CvSculptOffset) -> Vec<CvSculptOffset> {
        let center = base.cv_grid[moved.u_index][moved.v_index];
        let rows = base.cv_grid.iter().enumerate();
        let vertices =
            rows.flat_map(|(u, row)| row.iter().enumerate().map(move |(v, at)| (u, v, at)));
        let offsets = vertices.map(|(u_index, v_index, at)| {
            let weight = self.shape.weight(vec3::dist(*at, center), self.radius);
            let delta_uvn = vec3::scale(moved.delta_uvn, weight);
            CvSculptOffset {
                u_index,
                v_index,
                delta_uvn,
            }
        });
        offsets.filter(|it| it.delta_uvn != [0.0; 3]).collect()
    }
}

fn validate_cv_offset(
    nu: usize,
    nv: usize,
    idx: usize,
    off: &CvSculptOffset,
) -> Result<(), PrimarySurfaceError> {
    if off.u_index >= nu || off.v_index >= nv {
        let (u, v) = (off.u_index, off.v_index);
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cvSculpt offsets[{idx}] ({u}, {v}): out of bounds for {nu}x{nv} CV grid"
        )));
    }
    if !off.delta_uvn.iter().all(|v| v.is_finite()) {
        let d = off.delta_uvn;
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cvSculpt offsets[{idx}] deltaUvn {d:?}: expected finite displacements"
        )));
    }
    Ok(())
}

fn apply_cv_offset(
    base_surface: &NurbsSurfacePatch,
    cv_grid: &mut [Vec<[f64; 3]>],
    idx: usize,
    off: &CvSculptOffset,
) -> Result<(), PrimarySurfaceError> {
    validate_cv_offset(base_surface.poles_u(), base_surface.poles_v(), idx, off)?;
    let (e_u, e_v, e_n) = local_cv_uvn_frame(base_surface, off.u_index, off.v_index);
    let du = vec3::scale(e_u, off.delta_uvn[0]);
    let dv = vec3::scale(e_v, off.delta_uvn[1]);
    let dn = vec3::scale(e_n, off.delta_uvn[2]);
    let disp = vec3::add(vec3::add(du, dv), dn);
    cv_grid[off.u_index][off.v_index] = vec3::add(cv_grid[off.u_index][off.v_index], disp);
    Ok(())
}

fn rebuild_sculpted_patch(
    base: &NurbsSurfacePatch,
    cv_grid: Vec<Vec<[f64; 3]>>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    NurbsSurfacePatch::new(
        base.u_degree,
        base.v_degree,
        base.u_knots.clone(),
        base.v_knots.clone(),
        cv_grid,
        base.weights.clone(),
    )
}

/// The offset of the vertex that the user moved, and of the vertices that follow it.
fn with_followers(
    base: &NurbsSurfacePatch,
    moved: &CvSculptOffset,
    falloff: Option<CvSculptReach>,
) -> Vec<CvSculptOffset> {
    falloff.map_or_else(|| vec![*moved], |reach| reach.spread(base, moved))
}

/// Evaluate `SurfacingOperation::CvSculpt` by displacing each addressed CV in its local UVN frame.
///
/// Example: `let sculpted = eval_cv_sculpt(&operation)?;`
pub(super) fn eval_cv_sculpt(
    op: &SurfacingOperation,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let SurfacingOperation::CvSculpt {
        base_surface,
        offsets,
        falloff,
    } = op
    else {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "expected a CV sculpt, got {op:?}"
        )));
    };
    move_cvs(base_surface, offsets, *falloff)
}

fn move_cvs(
    base_surface: &NurbsSurfacePatch,
    offsets: &[CvSculptOffset],
    falloff: Option<CvSculptReach>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let (nu, nv) = (base_surface.poles_u(), base_surface.poles_v());
    if nu < 2 || nv < 2 {
        return Err(PrimarySurfaceError::InvalidInput(format!(
            "cvSculpt base_surface grid ({nu}x{nv}): expected at least 2x2 CVs"
        )));
    }
    let mut cv_grid = base_surface.cv_grid.clone();
    for (idx, off) in offsets.iter().enumerate() {
        validate_cv_offset(nu, nv, idx, off)?;
        for one in with_followers(base_surface, off, falloff) {
            apply_cv_offset(base_surface, &mut cv_grid, idx, &one)?;
        }
    }
    rebuild_sculpted_patch(base_surface, cv_grid)
}

/// Compute the Greville abscissa for control vertex `index` in a degree-`degree` knot vector.
fn greville_abscissa(knots: &[f64], degree: usize, index: usize, domain: (f64, f64)) -> f64 {
    if degree == 0 || index + degree >= knots.len() {
        return domain.0;
    }
    let sum: f64 = knots[(index + 1)..=(index + degree)].iter().sum();
    (sum / degree as f64).clamp(domain.0, domain.1)
}

/// Compute the normalized `(e_u, e_v, e_n)` frame at the Greville abscissa of CV
/// `(u_index, v_index)`, falling back smoothly toward patch interior and control hull at
/// degenerate poles.
pub fn local_cv_uvn_frame(
    patch: &NurbsSurfacePatch,
    u_index: usize,
    v_index: usize,
) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let (u_dom, v_dom) = (patch.u_domain(), patch.v_domain());
    let u = greville_abscissa(&patch.u_knots, patch.u_degree, u_index, u_dom);
    let v = greville_abscissa(&patch.v_knots, patch.v_degree, v_index, v_dom);
    let (u_mid, v_mid) = (0.5 * (u_dom.0 + u_dom.1), 0.5 * (v_dom.0 + v_dom.1));
    for alpha in [0.0, 1e-3, 1e-2, 5e-2] {
        if let Some(frame) =
            frame_from_partials(patch, u + alpha * (u_mid - u), v + alpha * (v_mid - v))
        {
            return frame;
        }
    }
    frame_from_hull(patch, u_index, v_index)
}

fn frame_from_partials(
    patch: &NurbsSurfacePatch,
    u: f64,
    v: f64,
) -> Option<([f64; 3], [f64; 3], [f64; 3])> {
    let (_, du, dv) = patch.eval_with_partials(u, v);
    let e_u = vec3::normalize(du, FRAME_EPS)?;
    let e_v = vec3::normalize(dv, FRAME_EPS)?;
    let e_n = vec3::normalize(vec3::cross(e_u, e_v), FRAME_EPS)?;
    Some((e_u, e_v, e_n))
}

fn frame_from_hull(
    patch: &NurbsSurfacePatch,
    iu: usize,
    iv: usize,
) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let (nu, nv) = (patch.poles_u(), patch.poles_v());
    let raw_u = vec3::sub(
        patch.cv_grid[(iu + 1).min(nu - 1)][iv],
        patch.cv_grid[iu.saturating_sub(1)][iv],
    );
    let raw_v = vec3::sub(
        patch.cv_grid[iu][(iv + 1).min(nv - 1)],
        patch.cv_grid[iu][iv.saturating_sub(1)],
    );
    let e_u = vec3::normalize(raw_u, FRAME_EPS).unwrap_or([1.0, 0.0, 0.0]);
    let e_v = vec3::normalize(raw_v, FRAME_EPS).unwrap_or_else(|| orthogonal_axis(e_u));
    let e_n =
        vec3::normalize(vec3::cross(e_u, e_v), FRAME_EPS).unwrap_or_else(|| orthogonal_axis(e_u));
    (e_u, e_v, e_n)
}

fn orthogonal_axis(dir: [f64; 3]) -> [f64; 3] {
    let hint = if dir[2].abs() < 0.9 {
        [0.0, 0.0, 1.0]
    } else {
        [1.0, 0.0, 0.0]
    };
    vec3::normalize(vec3::cross(dir, hint), FRAME_EPS).unwrap_or([0.0, 1.0, 0.0])
}
