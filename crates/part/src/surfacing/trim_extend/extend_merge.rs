// SPDX-License-Identifier: GPL-2.0-only
//! Merge-mode NURBS surface extension (single-span Bezier blossom & multi-span Greville refit).

use super::{
    TrimExtendError,
    extend::{
        TANGENT_EPS, column_end_derivatives, extend_u_max_extrapolate, mean_taylor_disp,
        solve_positive_step,
    },
    solve_dense_system,
};
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch,
    basis::{basis_functions, find_span, greville_abscissae},
};
use crate::vec3;

pub(super) fn extend_u_max_merge(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    if patch.poles_u() == patch.u_degree + 1 {
        extend_u_max_merge_bezier(patch, distance)
    } else {
        extend_u_max_merge_multispan(patch, distance)
    }
}

fn extend_u_max_merge_bezier(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let nv = patch.poles_v();
    let (u0, u1) = patch.u_domain();
    let span = (u1 - u0).max(TANGENT_EPS);
    let avg = (0..nv)
        .map(|iv| vec3::norm(column_end_derivatives(patch, iv).0))
        .sum::<f64>()
        / nv as f64;
    let guess = distance / (avg * span).max(TANGENT_EPS);
    let s = 1.0 + solve_positive_step(guess, distance, |dt| bezier_mean_disp(patch, 1.0 + dt));
    let Some((cv_grid, new_weights)) = build_blossom_grid(patch, s) else {
        return extend_u_max_extrapolate(patch, distance);
    };
    finish_merge_patch(patch, u0 + s * span, cv_grid, new_weights)
}

fn finish_merge_patch(
    patch: &NurbsSurfacePatch,
    new_u_max: f64,
    cv_grid: Vec<Vec<[f64; 3]>>,
    weights: Option<Vec<Vec<f64>>>,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let mut u_knots = patch.u_knots.clone();
    u_knots[patch.poles_u()..].fill(new_u_max);
    Ok(NurbsSurfacePatch::new(
        patch.u_degree,
        patch.v_degree,
        u_knots,
        patch.v_knots.clone(),
        cv_grid,
        weights,
    )?)
}

fn bezier_mean_disp(patch: &NurbsSurfacePatch, s: f64) -> f64 {
    let (nu, nv, p) = (patch.poles_u(), patch.poles_v(), patch.u_degree);
    let sum: f64 = (0..nv)
        .map(|iv| {
            let col = bezier_blossom_column(patch, iv, s);
            let w = col[p][3].max(TANGENT_EPS);
            let end_pt = [col[p][0] / w, col[p][1] / w, col[p][2] / w];
            vec3::norm(vec3::sub(end_pt, patch.cv_grid[nu - 1][iv]))
        })
        .sum();
    sum / nv as f64
}

type BlossomGrid = (Vec<Vec<[f64; 3]>>, Option<Vec<Vec<f64>>>);

fn build_blossom_grid(patch: &NurbsSurfacePatch, s: f64) -> Option<BlossomGrid> {
    let (nu, nv) = (patch.poles_u(), patch.poles_v());
    let mut cv_grid = vec![vec![[0.0; 3]; nv]; nu];
    let mut new_weights = patch.weights.as_ref().map(|_| vec![vec![1.0; nv]; nu]);
    for iv in 0..nv {
        let col = bezier_blossom_column(patch, iv, s);
        for (iu, &h) in col.iter().enumerate() {
            if h[3] <= crate::tolerances::DIRECTION_TOL {
                return None;
            }
            cv_grid[iu][iv] = [h[0] / h[3], h[1] / h[3], h[2] / h[3]];
            if let Some(ref mut ws) = new_weights {
                ws[iu][iv] = h[3];
            }
        }
    }
    Some((cv_grid, new_weights))
}

fn extend_u_max_merge_multispan(
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsSurfacePatch, TrimExtendError> {
    let (nu, nv, p) = (patch.poles_u(), patch.poles_v(), patch.u_degree);
    let (_, u1) = patch.u_domain();
    let derivs: Vec<_> = (0..nv)
        .map(|iv| column_end_derivatives(patch, iv))
        .collect();
    let h = multispan_merge_step(&derivs, distance);
    let mut uk = patch.u_knots.clone();
    uk[nu..].fill(u1 + h);
    let xi = greville_abscissae(nu, p, &uk);
    let (mat, rhs) = (
        greville_matrix(&xi, p, &uk),
        merge_rhs(patch, &xi, u1, &derivs),
    );
    let cv = unpack_cv_grid(&solve_dense_system(mat, rhs)?, nu, nv);
    finish_merge_patch(patch, u1 + h, cv, patch.weights.clone())
}

fn multispan_merge_step(derivs: &[([f64; 3], [f64; 3])], distance: f64) -> f64 {
    let avg = (derivs.iter().map(|(d1, _)| vec3::norm(*d1)).sum::<f64>() / derivs.len() as f64)
        .max(TANGENT_EPS);
    solve_positive_step(distance / avg, distance, |st| mean_taylor_disp(derivs, st))
}

fn greville_matrix(xi: &[f64], p: usize, knots: &[f64]) -> Vec<Vec<f64>> {
    let nu = xi.len();
    let mut mat = vec![vec![0.0; nu]; nu];
    for (row, &u_val) in xi.iter().enumerate() {
        let span = find_span(nu, p, u_val, knots);
        for (j, &b) in basis_functions(span, u_val, p, knots).iter().enumerate() {
            mat[row][span - p + j] = b;
        }
    }
    mat
}

fn merge_rhs(
    patch: &NurbsSurfacePatch,
    xi: &[f64],
    u1: f64,
    derivs: &[([f64; 3], [f64; 3])],
) -> Vec<Vec<f64>> {
    let (nu, nv) = (patch.poles_u(), patch.poles_v());
    let mut rhs = vec![vec![0.0; 3 * nv]; nu];
    for (row, &u_val) in xi.iter().enumerate() {
        for (iv, &(d1, d2)) in derivs.iter().enumerate() {
            let pt = eval_or_taylor(patch, iv, u_val, u1, (d1, d2));
            rhs[row][3 * iv..3 * iv + 3].copy_from_slice(&pt);
        }
    }
    rhs
}

fn eval_or_taylor(
    patch: &NurbsSurfacePatch,
    iv: usize,
    u_val: f64,
    u1: f64,
    (d1, d2): ([f64; 3], [f64; 3]),
) -> [f64; 3] {
    if u_val <= u1 {
        return eval_u_column(patch, iv, u_val);
    }
    let dt = u_val - u1;
    let step = vec3::add(vec3::scale(d1, dt), vec3::scale(d2, 0.5 * dt * dt));
    vec3::add(patch.cv_grid[patch.poles_u() - 1][iv], step)
}

fn unpack_cv_grid(sol: &[Vec<f64>], nu: usize, nv: usize) -> Vec<Vec<[f64; 3]>> {
    (0..nu)
        .map(|iu| {
            (0..nv)
                .map(|iv| [sol[iu][3 * iv], sol[iu][3 * iv + 1], sol[iu][3 * iv + 2]])
                .collect()
        })
        .collect()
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
    for _ in 1..=p {
        layer = layer
            .windows(2)
            .map(|w| [0, 1, 2, 3].map(|c| (1.0 - s) * w[0][c] + s * w[1][c]))
            .collect();
        out.push(layer[0]);
    }
    out
}

fn eval_u_column(patch: &NurbsSurfacePatch, iv: usize, u_val: f64) -> [f64; 3] {
    let (nu, p) = (patch.poles_u(), patch.u_degree);
    let span = find_span(nu, p, u_val, &patch.u_knots);
    let basis = basis_functions(span, u_val, p, &patch.u_knots);
    let (mut num, mut den) = ([0.0; 3], 0.0);
    for (j, &b) in basis.iter().enumerate() {
        let iu = span - p + j;
        let c = b * patch.weights.as_ref().map_or(1.0, |ws| ws[iu][iv]);
        let pt = patch.cv_grid[iu][iv];
        num = [num[0] + c * pt[0], num[1] + c * pt[1], num[2] + c * pt[2]];
        den += c;
    }
    if den.abs() > crate::tolerances::MACHINE_GUARD_TOL {
        [num[0] / den, num[1] / den, num[2] / den]
    } else {
        num
    }
}
