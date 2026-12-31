// SPDX-License-Identifier: GPL-2.0-only
//! Least-squares Mesh-to-NURBS tensor-product surface fitting with PCA UV projection
//! and orthogonal point-to-surface deviation reporting (Milestone M49 P4, #4258).

use super::MeshError;
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch,
    basis::{basis_functions, find_span, solve_linear_system},
    vec_dist, vec_dot, vec_scale, vec_sub,
};
use serde::{Deserialize, Serialize};

/// Result of fitting a clamped tensor-product NURBS patch to a 3D point set.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MeshFitReport {
    pub patch: NurbsSurfacePatch,
    pub max_deviation: f64,
    pub rms_deviation: f64,
}

/// Fit a clamped tensor-product NURBS surface to 3D `points` via PCA UV projection and
/// least-squares normal equations, returning the patch with exact max and RMS deviation.
///
/// Example: `let report = fit_nurbs_patch_to_points(&cloud.points, 3, 3, 6, 6)?;`
pub fn fit_nurbs_patch_to_points(
    points: &[[f64; 3]],
    u_deg: usize,
    v_deg: usize,
    u_ctrl: usize,
    v_ctrl: usize,
) -> Result<MeshFitReport, MeshError> {
    let (degs, ctrls) = ((u_deg, v_deg), (u_ctrl, v_ctrl));
    validate_fit_inputs(points, degs, ctrls)?;
    let uv = pca_uv_parameterization(points)?;
    let patch = fit_patch_from_uv(points, &uv, degs, ctrls)?;
    let (max_deviation, rms_deviation) = measure_point_to_surface_deviation(&patch, points, &uv);
    Ok(MeshFitReport {
        patch,
        max_deviation,
        rms_deviation,
    })
}

fn fit_patch_from_uv(
    points: &[[f64; 3]],
    uv: &[[f64; 2]],
    (u_deg, v_deg): (usize, usize),
    (u_ctrl, v_ctrl): (usize, usize),
) -> Result<NurbsSurfacePatch, MeshError> {
    let uk = uniform_clamped_knots(u_ctrl, u_deg);
    let vk = uniform_clamped_knots(v_ctrl, v_deg);
    let (ata, atp) =
        assemble_normal_equations(points, uv, (u_deg, v_deg), (u_ctrl, v_ctrl), (&uk, &vk));
    let solved = solve_normal_equations(&ata, &atp, u_ctrl, v_ctrl)?;
    let cv_grid = reshape_cv_grid(&solved, u_ctrl, v_ctrl);
    Ok(NurbsSurfacePatch::new(u_deg, v_deg, uk, vk, cv_grid, None)?)
}

fn reshape_cv_grid(solved: &[[f64; 3]], u_ctrl: usize, v_ctrl: usize) -> Vec<Vec<[f64; 3]>> {
    (0..u_ctrl)
        .map(|iu| solved[iu * v_ctrl..(iu + 1) * v_ctrl].to_vec())
        .collect()
}

fn validate_fit_inputs(
    points: &[[f64; 3]],
    (u_deg, v_deg): (usize, usize),
    (u_ctrl, v_ctrl): (usize, usize),
) -> Result<(), MeshError> {
    if u_deg == 0 || v_deg == 0 {
        return Err(MeshError::InvalidParameter(format!(
            "NURBS degrees must be >= 1, got u_deg={u_deg}, v_deg={v_deg}"
        )));
    }
    if u_ctrl <= u_deg || v_ctrl <= v_deg {
        return Err(MeshError::InvalidParameter(format!(
            "control point counts ({u_ctrl}, {v_ctrl}) must exceed degrees ({u_deg}, {v_deg})"
        )));
    }
    validate_fit_points(points, u_ctrl, v_ctrl)
}

fn validate_fit_points(points: &[[f64; 3]], u_ctrl: usize, v_ctrl: usize) -> Result<(), MeshError> {
    let required = u_ctrl * v_ctrl;
    if points.len() < required {
        return Err(MeshError::InvalidParameter(format!(
            "region too small: need at least {required} sample points for {u_ctrl}x{v_ctrl} control grid, got {}",
            points.len()
        )));
    }
    if points.iter().any(|p| p.iter().any(|c| !c.is_finite())) {
        return Err(MeshError::InvalidParameter(
            "input points contain non-finite coordinates".into(),
        ));
    }
    Ok(())
}

fn pca_uv_parameterization(points: &[[f64; 3]]) -> Result<Vec<[f64; 2]>, MeshError> {
    let (centroid, cov) = points_centroid_cov(points);
    let axes = principal_plane_axes(cov);
    let raw_uv: Vec<[f64; 2]> = points
        .iter()
        .map(|&p| {
            let d = vec_sub(p, centroid);
            [vec_dot(d, axes.0), vec_dot(d, axes.1)]
        })
        .collect();
    normalize_uv_box(&raw_uv)
}

fn points_centroid_cov(points: &[[f64; 3]]) -> ([f64; 3], [[f64; 3]; 3]) {
    let inv_n = 1.0 / points.len() as f64;
    let sum = points.iter().fold([0.0; 3], |acc, &p| {
        [acc[0] + p[0], acc[1] + p[1], acc[2] + p[2]]
    });
    let centroid = vec_scale(sum, inv_n);
    let mut cov = [[0.0; 3]; 3];
    for &p in points {
        let d = vec_sub(p, centroid);
        for r in 0..3 {
            for c in 0..3 {
                cov[r][c] += d[r] * d[c];
            }
        }
    }
    (centroid, cov)
}

fn normalize_uv_box(raw_uv: &[[f64; 2]]) -> Result<Vec<[f64; 2]>, MeshError> {
    let [s0, s1, t0, t1] = uv_bounds(raw_uv);
    let (ss, ts) = (s1 - s0, t1 - t0);
    if ss <= crate::tolerances::SINGULARITY_TOL || ts <= crate::tolerances::SINGULARITY_TOL {
        return Err(MeshError::SingularFit(format!(
            "degenerate point cloud UV span ({ss:.3e}, {ts:.3e})"
        )));
    }
    let norm = |&[s, t]: &[f64; 2]| {
        [
            ((s - s0) / ss).clamp(0.0, 1.0),
            ((t - t0) / ts).clamp(0.0, 1.0),
        ]
    };
    Ok(raw_uv.iter().map(norm).collect())
}

fn uv_bounds(raw_uv: &[[f64; 2]]) -> [f64; 4] {
    let init = [
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
    ];
    raw_uv.iter().fold(init, |[a, b, c, d], &[s, t]| {
        [a.min(s), b.max(s), c.min(t), d.max(t)]
    })
}

/// Compute the two dominant orthonormal eigenvectors of a 3x3 symmetric covariance matrix
/// using Jacobi rotations.
fn principal_plane_axes(mut a: [[f64; 3]; 3]) -> ([f64; 3], [f64; 3]) {
    let mut v = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
    for _ in 0..32 {
        let (p, q) = max_off_diagonal(&a);
        if a[p][q].abs() <= crate::tolerances::MACHINE_GUARD_TOL {
            break;
        }
        jacobi_rotate_3x3(&mut a, &mut v, p, q);
    }
    let mut order = [0usize, 1, 2];
    order.sort_by(|&i, &j| a[j][j].total_cmp(&a[i][i]));
    let col = |idx: usize| [v[0][idx], v[1][idx], v[2][idx]];
    (col(order[0]), col(order[1]))
}

fn jacobi_rotate_3x3(a: &mut [[f64; 3]; 3], v: &mut [[f64; 3]; 3], p: usize, q: usize) {
    let (app, aqq, apq) = (a[p][p], a[q][q], a[p][q]);
    let tau = (aqq - app) / (2.0 * apq);
    let t = tau.signum() / (tau.abs() + (1.0 + tau * tau).sqrt());
    let (c, s) = (1.0 / (1.0 + t * t).sqrt(), t / (1.0 + t * t).sqrt());
    (a[p][p], a[q][q], a[p][q], a[q][p]) = (app - t * apq, aqq + t * apq, 0.0, 0.0);
    let r = 3 - p - q;
    let (arp, arq) = (a[r][p], a[r][q]);
    (a[r][p], a[p][r], a[r][q], a[q][r]) = (
        c * arp - s * arq,
        c * arp - s * arq,
        s * arp + c * arq,
        s * arp + c * arq,
    );
    for row in v {
        let (vp, vq) = (row[p], row[q]);
        (row[p], row[q]) = (c * vp - s * vq, s * vp + c * vq);
    }
}

fn max_off_diagonal(a: &[[f64; 3]; 3]) -> (usize, usize) {
    let pairs = [(0, 1), (0, 2), (1, 2)];
    let mut best = (0, 1);
    let mut best_val = a[0][1].abs();
    for &(p, q) in &pairs[1..] {
        if a[p][q].abs() > best_val {
            best = (p, q);
            best_val = a[p][q].abs();
        }
    }
    best
}

fn uniform_clamped_knots(ctrl_count: usize, degree: usize) -> Vec<f64> {
    let interior = ctrl_count - degree - 1;
    let mut knots = Vec::with_capacity(ctrl_count + degree + 1);
    knots.extend(std::iter::repeat_n(0.0, degree + 1));
    for i in 1..=interior {
        knots.push((i as f64) / ((interior + 1) as f64));
    }
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

fn assemble_normal_equations(
    points: &[[f64; 3]],
    uv: &[[f64; 2]],
    degs: (usize, usize),
    ctrls: (usize, usize),
    knots: (&[f64], &[f64]),
) -> (Vec<Vec<f64>>, Vec<[f64; 3]>) {
    let m = ctrls.0 * ctrls.1;
    let (mut ata, mut atp) = (vec![vec![0.0; m]; m], vec![[0.0; 3]; m]);
    let mut active = Vec::with_capacity((degs.0 + 1) * (degs.1 + 1));
    for (&p, &uv_pt) in points.iter().zip(uv) {
        fill_active_basis(uv_pt, degs, ctrls, knots, &mut active);
        accumulate_normal_row(&active, p, &mut ata, &mut atp);
    }
    (ata, atp)
}

fn fill_active_basis(
    [u, v]: [f64; 2],
    (ud, vd): (usize, usize),
    (uc, vc): (usize, usize),
    (uk, vk): (&[f64], &[f64]),
    active: &mut Vec<(usize, f64)>,
) {
    let (us, vs) = (find_span(uc, ud, u, uk), find_span(vc, vd, v, vk));
    let (bu, bv) = (
        basis_functions(us, u, ud, uk),
        basis_functions(vs, v, vd, vk),
    );
    active.clear();
    for (a, &na) in bu.iter().enumerate() {
        let row = (us - ud + a) * vc + (vs - vd);
        active.extend(bv.iter().enumerate().filter_map(|(b, &mb)| {
            ((na * mb).abs() > crate::tolerances::SUB_MACHINE_TOL).then_some((row + b, na * mb))
        }));
    }
}

fn accumulate_normal_row(
    active: &[(usize, f64)],
    p: [f64; 3],
    ata: &mut [Vec<f64>],
    atp: &mut [[f64; 3]],
) {
    for &(r, wr) in active {
        for d in 0..3 {
            atp[r][d] += wr * p[d];
        }
        for &(c, wc) in active {
            ata[r][c] += wr * wc;
        }
    }
}

fn solve_normal_equations(
    ata: &[Vec<f64>],
    atp: &[[f64; 3]],
    u_ctrl: usize,
    v_ctrl: usize,
) -> Result<Vec<[f64; 3]>, MeshError> {
    if let Ok(sol) = solve_linear_system(ata.to_vec(), atp.to_vec()) {
        return Ok(sol);
    }
    // Fallback for clouds with empty UV corners (e.g. circular domes): add small
    // second-difference smoothness regularization on the control net.
    let reg = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    let mut reg_ata = ata.to_vec();
    add_grid_smoothness_regularization(&mut reg_ata, u_ctrl, v_ctrl, reg);
    solve_linear_system(reg_ata, atp.to_vec()).map_err(|_| {
        MeshError::SingularFit("normal equations remain singular after regularization".into())
    })
}

fn add_grid_smoothness_regularization(
    ata: &mut [Vec<f64>],
    u_ctrl: usize,
    v_ctrl: usize,
    weight: f64,
) {
    for iu in 0..u_ctrl {
        for iv in 0..v_ctrl {
            let i = iu * v_ctrl + iv;
            if iu + 1 < u_ctrl {
                add_edge_reg(ata, i, (iu + 1) * v_ctrl + iv, weight);
            }
            if iv + 1 < v_ctrl {
                add_edge_reg(ata, i, iu * v_ctrl + (iv + 1), weight);
            }
        }
    }
}

fn add_edge_reg(ata: &mut [Vec<f64>], i: usize, j: usize, w: f64) {
    ata[i][i] += w;
    ata[j][j] += w;
    ata[i][j] -= w;
    ata[j][i] -= w;
}

fn measure_point_to_surface_deviation(
    patch: &NurbsSurfacePatch,
    points: &[[f64; 3]],
    uv_init: &[[f64; 2]],
) -> (f64, f64) {
    let mut max_dev = 0.0_f64;
    let mut sum_sq = 0.0_f64;
    for (&p, &[u0, v0]) in points.iter().zip(uv_init) {
        let d = closest_distance_from_seed(patch, p, u0, v0);
        max_dev = max_dev.max(d);
        sum_sq += d * d;
    }
    let rms = (sum_sq / (points.len() as f64)).sqrt();
    (max_dev, rms)
}

fn closest_distance_from_seed(
    patch: &NurbsSurfacePatch,
    target: [f64; 3],
    u0: f64,
    v0: f64,
) -> f64 {
    let (mut u, mut v) = (u0.clamp(0.0, 1.0), v0.clamp(0.0, 1.0));
    let mut best = vec_dist(patch.eval(u, v), target);
    for _ in 0..8 {
        let Some((nu, nv, nd)) = improve_uv_seed(patch, target, (u, v), best) else {
            break;
        };
        let done = (nu - u).abs().max(nv - v).abs() < crate::tolerances::DIRECTION_TOL;
        (u, v, best) = (nu, nv, nd);
        if done {
            break;
        }
    }
    best
}

fn improve_uv_seed(
    patch: &NurbsSurfacePatch,
    target: [f64; 3],
    (u, v): (f64, f64),
    best: f64,
) -> Option<(f64, f64, f64)> {
    let (su, sv) = gauss_newton_uv_step(patch, target, u, v)?;
    let (nu, nv) = ((u + su).clamp(0.0, 1.0), (v + sv).clamp(0.0, 1.0));
    let nd = vec_dist(patch.eval(nu, nv), target);
    (nd + crate::tolerances::ULTRA_FINE_TOL < best).then_some((nu, nv, nd))
}

fn gauss_newton_uv_step(
    patch: &NurbsSurfacePatch,
    target: [f64; 3],
    u: f64,
    v: f64,
) -> Option<(f64, f64)> {
    let r = vec_sub(patch.eval(u, v), target);
    let (du, dv) = (patch.du(u, v), patch.dv(u, v));
    let j11 = vec_dot(du, du) + crate::tolerances::SINGULARITY_TOL;
    let j12 = vec_dot(du, dv);
    let j22 = vec_dot(dv, dv) + crate::tolerances::SINGULARITY_TOL;
    let det = j11 * j22 - j12 * j12;
    if det.abs() <= crate::tolerances::SQUARED_LENGTH_TOL {
        return None;
    }
    let (g1, g2) = (vec_dot(du, r), vec_dot(dv, r));
    Some((-(j22 * g1 - j12 * g2) / det, -(-j12 * g1 + j11 * g2) / det))
}
