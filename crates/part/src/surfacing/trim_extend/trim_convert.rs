// SPDX-License-Identifier: GPL-2.0-only
//! Trim Convert: exact UV sub-domain extraction via Boehm knot insertion and domain clamping,
//! turning a trimmed UV sub-region into a clean 4-sided untrimmed `NurbsSurfacePatch`
//! (Milestone M49 P2, #4253).

use super::TrimExtendError;
use crate::surfacing::primary_surfaces::{NurbsSurfacePatch, basis::insert_knot_4d};

const KNOT_TOL: f64 = 1e-10;
const DOMAIN_TOL: f64 = 1e-9;

/// Convert a rectangular UV sub-region `[u_min, u_max] x [v_min, v_max]` of `patch` into a clean
/// 4-sided untrimmed [`NurbsSurfacePatch`] normalized to `[0, 1] x [0, 1]` via exact Boehm knot
/// insertion and sub-domain clamping.
///
/// The resulting patch reproduces the original surface geometry over the sub-region to machine
/// precision (`< 1e-6`, typically `< 1e-13`) for both polynomial and rational NURBS patches.
///
/// Example:
/// ```ignore
/// let sub = trim_convert_uv_region(&patch, 0.2, 0.8, 0.25, 0.75)?;
/// ```ignore
pub fn trim_convert_uv_region(
    patch: &NurbsSurfacePatch,
    u_min: f64,
    u_max: f64,
    v_min: f64,
    v_max: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    if !u_min.is_finite() || !u_max.is_finite() || !v_min.is_finite() || !v_max.is_finite() {
        return Err(TrimExtendError::InvalidInput(
            "UV sub-region bounds must be finite".into(),
        ));
    }
    let (pu0, pu1) = patch.u_domain();
    let (pv0, pv1) = patch.v_domain();
    if u_min < pu0 - DOMAIN_TOL || u_max > pu1 + DOMAIN_TOL || u_min >= u_max - DOMAIN_TOL {
        return Err(TrimExtendError::InvalidInput(format!(
            "invalid U sub-region [{u_min}, {u_max}] within patch U domain [{pu0}, {pu1}]"
        )));
    }
    if v_min < pv0 - DOMAIN_TOL || v_max > pv1 + DOMAIN_TOL || v_min >= v_max - DOMAIN_TOL {
        return Err(TrimExtendError::InvalidInput(format!(
            "invalid V sub-region [{v_min}, {v_max}] within patch V domain [{pv0}, {pv1}]"
        )));
    }
    let u0 = u_min.clamp(pu0, pu1);
    let u1 = u_max.clamp(pu0, pu1);
    let v0 = v_min.clamp(pv0, pv1);
    let v1 = v_max.clamp(pv0, pv1);

    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let is_rational = patch.weights.is_some();

    // Build homogeneous 4D grid [iu][iv].
    let mut pw_grid: Vec<Vec<[f64; 4]>> = Vec::with_capacity(nu);
    for iu in 0..nu {
        let mut row = Vec::with_capacity(nv);
        for iv in 0..nv {
            let p = patch.cv_grid[iu][iv];
            let w = patch.weights.as_ref().map_or(1.0, |wg| wg[iu][iv]);
            row.push([p[0] * w, p[1] * w, p[2] * w, w]);
        }
        pw_grid.push(row);
    }

    // Step 1: Extract [u0, u1] along each V-column (constant iv).
    let mut new_u_knots = Vec::new();
    let mut u_trimmed_cols: Vec<Vec<[f64; 4]>> = Vec::with_capacity(nv);
    for iv in 0..nv {
        let col: Vec<[f64; 4]> = pw_grid.iter().map(|row| row[iv]).collect();
        let (uk, sub_col) = extract_subcurve_4d(patch.u_degree, &patch.u_knots, &col, u0, u1);
        if iv == 0 {
            new_u_knots = uk;
        }
        u_trimmed_cols.push(sub_col);
    }
    let sub_nu = u_trimmed_cols[0].len();

    // Step 2: Extract [v0, v1] along each resulting U-row (constant iu).
    let mut new_v_knots = Vec::new();
    let mut sub_pw_grid: Vec<Vec<[f64; 4]>> = Vec::with_capacity(sub_nu);
    for iu in 0..sub_nu {
        let row: Vec<[f64; 4]> = u_trimmed_cols.iter().map(|col| col[iu]).collect();
        let (vk, sub_row) = extract_subcurve_4d(patch.v_degree, &patch.v_knots, &row, v0, v1);
        if iu == 0 {
            new_v_knots = vk;
        }
        sub_pw_grid.push(sub_row);
    }
    let sub_nv = sub_pw_grid[0].len();

    // Project homogeneous 4D points back to 3D poles + optional weights.
    let mut cv_grid = Vec::with_capacity(sub_nu);
    let mut weights = if is_rational {
        Some(Vec::with_capacity(sub_nu))
    } else {
        None
    };
    for row in &sub_pw_grid {
        let mut cv_row = Vec::with_capacity(sub_nv);
        let mut w_row = Vec::with_capacity(sub_nv);
        for &pw in row {
            let w = pw[3];
            if w.abs() < crate::tolerances::ULTRA_FINE_TOL {
                return Err(TrimExtendError::GeometryError(
                    "zero homogeneous weight during trim convert".into(),
                ));
            }
            cv_row.push([pw[0] / w, pw[1] / w, pw[2] / w]);
            w_row.push(w);
        }
        cv_grid.push(cv_row);
        if let Some(ref mut wg) = weights {
            wg.push(w_row);
        }
    }

    let norm_u = normalize_knots_unit(&new_u_knots);
    let norm_v = normalize_knots_unit(&new_v_knots);
    Ok(NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        norm_u,
        norm_v,
        cv_grid,
        weights,
    )?)
}

/// Extract the exact sub-curve on `[t_start, t_end]` from a clamped 4D homogeneous B-spline curve
/// by inserting `t_start` and `t_end` up to multiplicity `degree` and slicing knots & poles.
fn extract_subcurve_4d(
    degree: usize,
    knots: &[f64],
    pw: &[[f64; 4]],
    t_start: f64,
    t_end: f64,
) -> (Vec<f64>, Vec<[f64; 4]>) {
    let mut cur_knots = knots.to_vec();
    let mut cur_pw = pw.to_vec();

    // Clamp left end at t_start if strictly inside domain.
    let dom_start = cur_knots[degree];
    if t_start > dom_start + KNOT_TOL {
        let mult = count_knot_multiplicity(&cur_knots, t_start);
        for _ in mult..degree {
            let (nk, np) = insert_knot_4d(degree, &cur_knots, &cur_pw, t_start);
            cur_knots = nk;
            cur_pw = np;
        }
        let last_idx = cur_knots
            .iter()
            .rposition(|&k| (k - t_start).abs() <= KNOT_TOL)
            .expect("t_start inserted");
        let pole_start = last_idx - degree;
        cur_pw = cur_pw[pole_start..].to_vec();
        let mut sliced_knots = Vec::with_capacity(cur_knots.len() - pole_start);
        sliced_knots.push(t_start);
        sliced_knots.extend_from_slice(&cur_knots[last_idx + 1 - degree..]);
        cur_knots = sliced_knots;
    }

    // Clamp right end at t_end if strictly inside domain.
    let dom_end = cur_knots[cur_pw.len()];
    if t_end < dom_end - KNOT_TOL {
        let mult = count_knot_multiplicity(&cur_knots, t_end);
        for _ in mult..degree {
            let (nk, np) = insert_knot_4d(degree, &cur_knots, &cur_pw, t_end);
            cur_knots = nk;
            cur_pw = np;
        }
        let first_idx = cur_knots
            .iter()
            .position(|&k| (k - t_end).abs() <= KNOT_TOL)
            .expect("t_end inserted");
        cur_pw = cur_pw[..first_idx].to_vec();
        let mut sliced_knots = Vec::with_capacity(first_idx + degree + 1);
        sliced_knots.extend_from_slice(&cur_knots[..first_idx + degree]);
        sliced_knots.push(t_end);
        cur_knots = sliced_knots;
    }

    (cur_knots, cur_pw)
}

fn count_knot_multiplicity(knots: &[f64], t: f64) -> usize {
    knots.iter().filter(|&&k| (k - t).abs() <= KNOT_TOL).count()
}

fn normalize_knots_unit(knots: &[f64]) -> Vec<f64> {
    let t0 = *knots.first().unwrap_or(&0.0);
    let t1 = *knots.last().unwrap_or(&1.0);
    let span = (t1 - t0).max(crate::tolerances::MACHINE_GUARD_TOL);
    knots
        .iter()
        .map(|&k| ((k - t0) / span).clamp(0.0, 1.0))
        .collect()
}
