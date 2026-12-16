// SPDX-License-Identifier: GPL-2.0-only
//! Class-A NURBS surface edge extension (`Linear`, `Extrapolate`, `Merge`) along any natural
//! boundary (`UMin`, `UMax`, `VMin`, `VMax`) preserving position, tangent/curvature continuity,
//! and valid clamped knot vectors (Milestone M49 P2, #4253).

use super::{
    TrimExtendError,
    extend_helpers::{
        extend_u_max_along_edge, extend_u_max_circular, reverse_u_preserving_domain,
        transpose_patch,
    },
    solve_dense_system,
};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch,
    basis::{basis_functions, find_span, greville_abscissae},
};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::vec3;
use serde::{Deserialize, Serialize};

const MIN_EXTEND_DIST: f64 = 1e-9;
const MAX_EXTEND_DIST: f64 = 10_000.0;
const TANGENT_EPS: f64 = 1e-12;

/// Strategy for extending a NURBS surface patch beyond a natural boundary edge.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum ExtendMode {
    /// Append a ruled G1-continuous linear span of length `distance` along the boundary tangent.
    Linear,
    /// Append a curvature-preserving (G2/C2) polynomial span of length `distance`.
    Extrapolate,
    /// Extend the existing patch smoothly without adding an interior knot seam (same pole count).
    Merge,
    /// Extend along the interpolated direction of the two lateral boundary edges (S21).
    AlongEdge,
    /// Append a curved circular-arc span continuing tangent/curvature from the boundary (5o).
    Circular,
}

/// Extend a NURBS surface patch along `edge_side` (`UMin`, `UMax`, `VMin`, `VMax`) by `distance`
/// (database units `cm`) using `mode`, preserving boundary position, tangent continuity, and
/// valid clamped knot vectors.
///
/// Example:
/// ```ignore
/// let extended = extend_surface_edge(&patch, SurfaceBoundaryEdge::UMax, 3.0, ExtendMode::Linear)?;
/// ```ignore
pub fn extend_surface_edge(
    patch: &NurbsSurfacePatch,
    edge_side: SurfaceBoundaryEdge,
    distance: f64,
    mode: ExtendMode,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    if !distance.is_finite() || distance <= MIN_EXTEND_DIST || distance > MAX_EXTEND_DIST {
        return Err(TrimExtendError::InvalidInput(format!(
            "extend distance {distance} must be finite, > {MIN_EXTEND_DIST:.1e}, and <= {MAX_EXTEND_DIST}"
        )));
    }
    match edge_side {
        SurfaceBoundaryEdge::UMax => extend_u_max(patch, distance, mode),
        SurfaceBoundaryEdge::UMin => {
            let (u0, u1) = patch.u_domain();
            let rev = reverse_u_preserving_domain(patch, u0 + u1)?;
            let ext = extend_u_max(&rev, distance, mode)?;
            reverse_u_preserving_domain(&ext, u0 + u1)
        }
        SurfaceBoundaryEdge::VMax => {
            let tr = transpose_patch(patch)?;
            let ext = extend_u_max(&tr, distance, mode)?;
            transpose_patch(&ext)
        }
        SurfaceBoundaryEdge::VMin => {
            let tr = transpose_patch(patch)?;
            let (v0, v1) = tr.u_domain();
            let rev = reverse_u_preserving_domain(&tr, v0 + v1)?;
            let ext = extend_u_max(&rev, distance, mode)?;
            let unrev = reverse_u_preserving_domain(&ext, v0 + v1)?;
            transpose_patch(&unrev)
        }
    }
}

fn extend_u_max(
    patch: &NurbsSurfacePatch,
    distance: f64,
    mode: ExtendMode,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    match mode {
        ExtendMode::Linear => extend_u_max_linear(patch, distance),
        ExtendMode::Extrapolate => extend_u_max_extrapolate(patch, distance),
        ExtendMode::Merge => extend_u_max_merge(patch, distance),
        ExtendMode::AlongEdge => {
            let nv = patch.poles_v();
            let (d0, _) = column_end_derivatives(patch, 0);
            let (d1, _) = column_end_derivatives(patch, nv - 1);
            extend_u_max_along_edge(
                patch,
                distance,
                (d0, vec3::norm(d0)),
                (d1, vec3::norm(d1)),
                append_boundary_weights,
                append_clamped_span,
            )
        }
        ExtendMode::Circular => {
            let derivs: Vec<([f64; 3], [f64; 3])> = (0..patch.poles_v())
                .map(|iv| column_end_derivatives(patch, iv))
                .collect();
            extend_u_max_circular(
                patch,
                distance,
                &derivs,
                append_boundary_weights,
                append_clamped_span,
            )
        }
    }
}

fn column_end_derivatives(patch: &NurbsSurfacePatch, iv: usize) -> ([f64; 3], [f64; 3]) {
    let nu = patch.poles_u();
    let p = patch.u_degree;
    let u = &patch.u_knots;
    let du1 = (u[nu] - u[nu - 1]).max(TANGENT_EPS);
    let p_last = patch.cv_grid[nu - 1][iv];
    let p_prev = patch.cv_grid[nu - 2][iv];
    let w_ratio = match &patch.weights {
        Some(w) => w[nu - 2][iv] / w[nu - 1][iv].max(TANGENT_EPS),
        None => 1.0,
    };
    let mut d1 = vec3::scale(vec3::sub(p_last, p_prev), (p as f64 / du1) * w_ratio);
    if vec3::norm(d1) < TANGENT_EPS {
        let chord = vec3::sub(p_last, patch.cv_grid[0][iv]);
        if vec3::norm(chord) >= TANGENT_EPS {
            d1 = vec3::scale(chord, 1.0 / (u[nu] - u[p]).max(TANGENT_EPS));
        }
    }
    let d2 = if p >= 2 && nu >= 3 {
        let du2 = (u[nu] - u[nu - 2]).max(TANGENT_EPS);
        let p_prev2 = patch.cv_grid[nu - 3][iv];
        let term1 = vec3::scale(vec3::sub(p_last, p_prev), 1.0 / du1);
        let term2 = vec3::scale(vec3::sub(p_prev, p_prev2), 1.0 / du2);
        vec3::scale(vec3::sub(term1, term2), (p * (p - 1)) as f64 / du1)
    } else {
        [0.0; 3]
    };
    (d1, d2)
}

fn extend_u_max_linear(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let p = patch.u_degree;
    let mut dirs = Vec::with_capacity(nv);
    let mut speed_sum = 0.0;
    for iv in 0..nv {
        let (d1, _) = column_end_derivatives(patch, iv);
        let sp = vec3::norm(d1);
        let dir = vec3::normalize(d1, TANGENT_EPS).ok_or_else(|| {
            TrimExtendError::GeometryError(format!(
                "degenerate boundary tangent at column {iv} during linear extend"
            ))
        })?;
        dirs.push(dir);
        speed_sum += sp;
    }
    let avg_speed = (speed_sum / nv as f64).max(TANGENT_EPS);
    let du_ext = distance / avg_speed;

    let mut cv_grid = patch.cv_grid.clone();
    for k in 1..=p {
        let frac = (k as f64) / (p as f64);
        let mut row = Vec::with_capacity(nv);
        for (iv, &dir) in dirs.iter().enumerate() {
            let base = patch.cv_grid[nu - 1][iv];
            row.push(vec3::add(base, vec3::scale(dir, distance * frac)));
        }
        cv_grid.push(row);
    }

    let weights = append_boundary_weights(patch.weights.as_ref(), nu - 1, p);
    let u_knots = append_clamped_span(&patch.u_knots, p, du_ext);
    Ok(NurbsSurfacePatch::new(
        p,
        patch.v_degree,
        u_knots,
        patch.v_knots.clone(),
        cv_grid,
        weights,
    )?)
}

fn extend_u_max_extrapolate(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let p = patch.u_degree;
    let derivs: Vec<([f64; 3], [f64; 3])> = (0..nv)
        .map(|iv| column_end_derivatives(patch, iv))
        .collect();
    let avg_speed =
        (derivs.iter().map(|(d1, _)| vec3::norm(*d1)).sum::<f64>() / nv as f64).max(TANGENT_EPS);

    let mean_disp = |h: f64| -> f64 {
        let total: f64 = derivs
            .iter()
            .map(|&(d1, d2)| {
                let delta = vec3::add(vec3::scale(d1, h), vec3::scale(d2, 0.5 * h * h));
                vec3::norm(delta)
            })
            .sum();
        total / nv as f64
    };
    let h = solve_positive_step(distance / avg_speed, distance, mean_disp);

    let mut cv_grid = patch.cv_grid.clone();
    let mut extra_rows = vec![vec![[0.0; 3]; nv]; p];
    for (iv, &(d1, d2)) in derivs.iter().enumerate() {
        let q0 = patch.cv_grid[nu - 1][iv];
        let q1 = vec3::add(q0, vec3::scale(d1, h / p as f64));
        extra_rows[0][iv] = q1;
        if p >= 2 {
            let accel = vec3::scale(d2, (h * h) / (p * (p - 1)) as f64);
            let mut prev2 = q0;
            let mut prev1 = q1;
            for row in extra_rows.iter_mut().skip(1) {
                let next = vec3::add(vec3::sub(vec3::scale(prev1, 2.0), prev2), accel);
                row[iv] = next;
                prev2 = prev1;
                prev1 = next;
            }
        }
    }
    cv_grid.extend(extra_rows);

    let weights = append_boundary_weights(patch.weights.as_ref(), nu - 1, p);
    let u_knots = append_clamped_span(&patch.u_knots, p, h);
    Ok(NurbsSurfacePatch::new(
        p,
        patch.v_degree,
        u_knots,
        patch.v_knots.clone(),
        cv_grid,
        weights,
    )?)
}

fn extend_u_max_merge(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let nu = patch.poles_u();
    let p = patch.u_degree;
    if nu == p + 1 {
        return extend_u_max_merge_bezier(patch, distance);
    }
    extend_u_max_merge_multispan(patch, distance)
}

fn extend_u_max_merge_bezier(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let p = patch.u_degree;
    let (u0, u1) = patch.u_domain();
    let span = (u1 - u0).max(TANGENT_EPS);

    let mean_disp = |extra_t: f64| -> f64 {
        let s = 1.0 + extra_t;
        let mut sum = 0.0;
        for iv in 0..nv {
            let col = bezier_blossom_column(patch, iv, s);
            let end_w = col[p][3].max(TANGENT_EPS);
            let end_pt = [col[p][0] / end_w, col[p][1] / end_w, col[p][2] / end_w];
            sum += vec3::norm(vec3::sub(end_pt, patch.cv_grid[nu - 1][iv]));
        }
        sum / nv as f64
    };
    let avg_speed = (0..nv)
        .map(|iv| vec3::norm(column_end_derivatives(patch, iv).0))
        .sum::<f64>()
        / nv as f64;
    let guess = distance / (avg_speed * span).max(TANGENT_EPS);
    let extra_t = solve_positive_step(guess, distance, mean_disp);
    let s = 1.0 + extra_t;

    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
    let mut new_weights = patch.weights.as_ref().map(|_| vec![vec![1.0; nv]; nu]);
    for iv in 0..nv {
        let col = bezier_blossom_column(patch, iv, s);
        for iu in 0..nu {
            let w = col[iu][3];
            if w <= crate::tolerances::DIRECTION_TOL {
                return extend_u_max_extrapolate(patch, distance);
            }
            cv_grid[iu][iv] = [col[iu][0] / w, col[iu][1] / w, col[iu][2] / w];
            if let Some(ref mut ws) = new_weights {
                ws[iu][iv] = w;
            }
        }
    }
    let u_new = u0 + s * span;
    let mut u_knots = patch.u_knots.clone();
    for k in u_knots.iter_mut().skip(nu) {
        *k = u_new;
    }
    Ok(NurbsSurfacePatch::new(
        p,
        patch.v_degree,
        u_knots,
        patch.v_knots.clone(),
        cv_grid,
        new_weights,
    )?)
}

fn extend_u_max_merge_multispan(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let nu = patch.poles_u();
    let nv = patch.poles_v();
    let p = patch.u_degree;
    let (_, u1) = patch.u_domain();
    let derivs: Vec<([f64; 3], [f64; 3])> = (0..nv)
        .map(|iv| column_end_derivatives(patch, iv))
        .collect();
    let avg_speed =
        (derivs.iter().map(|(d1, _)| vec3::norm(*d1)).sum::<f64>() / nv as f64).max(TANGENT_EPS);
    let h = solve_positive_step(distance / avg_speed, distance, |step| {
        let total: f64 = derivs
            .iter()
            .map(|&(d1, d2)| {
                vec3::norm(vec3::add(
                    vec3::scale(d1, step),
                    vec3::scale(d2, 0.5 * step * step),
                ))
            })
            .sum();
        total / nv as f64
    });

    let mut u_knots = patch.u_knots.clone();
    for k in u_knots.iter_mut().skip(nu) {
        *k = u1 + h;
    }
    let xi = greville_abscissae(nu, p, &u_knots);
    let mut mat = vec![vec![0.0; nu]; nu];
    for (row, &u_val) in xi.iter().enumerate() {
        let span = find_span(nu, p, u_val, &u_knots);
        let basis = basis_functions(span, u_val, p, &u_knots);
        for (j, &b) in basis.iter().enumerate() {
            mat[row][span - p + j] = b;
        }
    }

    let mut rhs = vec![vec![0.0; 3 * nv]; nu];
    for (row, &u_val) in xi.iter().enumerate() {
        for (iv, &(d1, d2)) in derivs.iter().enumerate() {
            let pt = if u_val <= u1 {
                eval_u_column(patch, iv, u_val)
            } else {
                let dt = u_val - u1;
                vec3::add(
                    patch.cv_grid[nu - 1][iv],
                    vec3::add(vec3::scale(d1, dt), vec3::scale(d2, 0.5 * dt * dt)),
                )
            };
            rhs[row][3 * iv] = pt[0];
            rhs[row][3 * iv + 1] = pt[1];
            rhs[row][3 * iv + 2] = pt[2];
        }
    }
    let sol = solve_dense_system(mat, rhs)?;
    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
    for iu in 0..nu {
        for iv in 0..nv {
            cv_grid[iu][iv] = [sol[iu][3 * iv], sol[iu][3 * iv + 1], sol[iu][3 * iv + 2]];
        }
    }
    Ok(NurbsSurfacePatch::new(
        p,
        patch.v_degree,
        u_knots,
        patch.v_knots.clone(),
        cv_grid,
        patch.weights.clone(),
    )?)
}

fn bezier_blossom_column(patch: &NurbsSurfacePatch, iv: usize, s: f64) -> Vec<[f64; 4]> {
    let p = patch.u_degree;
    let mut layer: Vec<[f64; 4]> = (0..=p)
        .map(|iu| {
            let w = patch.weights.as_ref().map_or(1.0, |ws| ws[iu][iv]);
            let pt = patch.cv_grid[iu][iv];
            [pt[0] * w, pt[1] * w, pt[2] * w, w]
        })
        .collect();
    let mut out = Vec::with_capacity(p + 1);
    out.push(layer[0]);
    for r in 1..=p {
        let mut next = Vec::with_capacity(p + 1 - r);
        for i in 0..=(p - r) {
            let mut q = [0.0; 4];
            for c in 0..4 {
                q[c] = (1.0 - s) * layer[i][c] + s * layer[i + 1][c];
            }
            next.push(q);
        }
        out.push(next[0]);
        layer = next;
    }
    out
}

fn eval_u_column(patch: &NurbsSurfacePatch, iv: usize, u_val: f64) -> [f64; 3] {
    let nu = patch.poles_u();
    let p = patch.u_degree;
    let span = find_span(nu, p, u_val, &patch.u_knots);
    let basis = basis_functions(span, u_val, p, &patch.u_knots);
    let mut num = [0.0; 3];
    let mut den = 0.0;
    for (j, &b) in basis.iter().enumerate() {
        let iu = span - p + j;
        let w = patch.weights.as_ref().map_or(1.0, |ws| ws[iu][iv]);
        let c = b * w;
        let pt = patch.cv_grid[iu][iv];
        num[0] += c * pt[0];
        num[1] += c * pt[1];
        num[2] += c * pt[2];
        den += c;
    }
    if den.abs() > crate::tolerances::MACHINE_GUARD_TOL {
        [num[0] / den, num[1] / den, num[2] / den]
    } else {
        num
    }
}

fn append_boundary_weights(
    weights: Option<&Vec<Vec<f64>>>,
    last_row_idx: usize,
    count: usize,
) -> Option<Vec<Vec<f64>>> {
    weights.map(|w| {
        let mut nw = w.clone();
        nw.extend(std::iter::repeat_n(w[last_row_idx].clone(), count));
        nw
    })
}

fn append_clamped_span(knots: &[f64], degree: usize, du_ext: f64) -> Vec<f64> {
    let u_max = knots[knots.len() - 1];
    let mut out = knots[..knots.len() - 1].to_vec();
    out.extend(std::iter::repeat_n(u_max + du_ext, degree + 1));
    out
}

fn solve_positive_step<F: Fn(f64) -> f64>(guess: f64, target: f64, f: F) -> f64 {
    let mut lo = 0.0;
    let mut hi = guess.max(crate::tolerances::GEOMETRIC_COINCIDENCE_TOL);
    for _ in 0..24 {
        if f(hi) >= target {
            break;
        }
        hi *= 2.0;
    }
    for _ in 0..40 {
        let mid = 0.5 * (lo + hi);
        if f(mid) < target {
            lo = mid;
        } else {
            hi = mid;
        }
        if (hi - lo) <= crate::tolerances::SINGULARITY_TOL * hi.max(1.0) {
            break;
        }
    }
    0.5 * (lo + hi)
}
