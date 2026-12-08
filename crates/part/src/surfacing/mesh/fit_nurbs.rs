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
    validate_fit_inputs(points, u_deg, v_deg, u_ctrl, v_ctrl)?;
    let uv = pca_uv_parameterization(points)?;
    let u_knots = uniform_clamped_knots(u_ctrl, u_deg);
    let v_knots = uniform_clamped_knots(v_ctrl, v_deg);

    let (ata, atp) = assemble_normal_equations(
        points, &uv, u_deg, v_deg, u_ctrl, v_ctrl, &u_knots, &v_knots,
    );
    let solved = solve_normal_equations(&ata, &atp, u_ctrl, v_ctrl)?;

    let mut cv_grid = vec![vec![[0.0; 3]; v_ctrl]; u_ctrl];
    for iu in 0..u_ctrl {
        for iv in 0..v_ctrl {
            cv_grid[iu][iv] = solved[iu * v_ctrl + iv];
        }
    }
    let patch = NurbsSurfacePatch::new(u_deg, v_deg, u_knots, v_knots, cv_grid, None)?;
    let (max_deviation, rms_deviation) = measure_point_to_surface_deviation(&patch, points, &uv);
    Ok(MeshFitReport {
        patch,
        max_deviation,
        rms_deviation,
    })
}

fn validate_fit_inputs(
    points: &[[f64; 3]],
    u_deg: usize,
    v_deg: usize,
    u_ctrl: usize,
    v_ctrl: usize,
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
    let required = u_ctrl * v_ctrl;
    if points.len() < required {
        return Err(MeshError::InvalidParameter(format!(
            "need at least {required} sample points for {u_ctrl}x{v_ctrl} control grid, got {}",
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
    let inv_n = 1.0 / (points.len() as f64);
    let mut centroid = [0.0; 3];
    for p in points {
        for k in 0..3 {
            centroid[k] += p[k];
        }
    }
    centroid = vec_scale(centroid, inv_n);

    let mut cov = [[0.0; 3]; 3];
    for &p in points {
        let d = vec_sub(p, centroid);
        for r in 0..3 {
            for c in 0..3 {
                cov[r][c] += d[r] * d[c];
            }
        }
    }
    let (u_axis, v_axis) = principal_plane_axes(cov);

    let mut s_min = f64::INFINITY;
    let mut s_max = f64::NEG_INFINITY;
    let mut t_min = f64::INFINITY;
    let mut t_max = f64::NEG_INFINITY;
    let mut raw_uv = Vec::with_capacity(points.len());
    for &p in points {
        let d = vec_sub(p, centroid);
        let s = vec_dot(d, u_axis);
        let t = vec_dot(d, v_axis);
        s_min = s_min.min(s);
        s_max = s_max.max(s);
        t_min = t_min.min(t);
        t_max = t_max.max(t);
        raw_uv.push([s, t]);
    }
    let s_span = s_max - s_min;
    let t_span = t_max - t_min;
    if s_span <= crate::tolerances::SINGULARITY_TOL || t_span <= crate::tolerances::SINGULARITY_TOL
    {
        return Err(MeshError::SingularFit(format!(
            "degenerate point cloud UV span ({s_span:.3e}, {t_span:.3e})"
        )));
    }
    Ok(raw_uv
        .into_iter()
        .map(|[s, t]| {
            [
                ((s - s_min) / s_span).clamp(0.0, 1.0),
                ((t - t_min) / t_span).clamp(0.0, 1.0),
            ]
        })
        .collect())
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
        let tau = (a[q][q] - a[p][p]) / (2.0 * a[p][q]);
        let t = if tau >= 0.0 {
            1.0 / (tau + (1.0 + tau * tau).sqrt())
        } else {
            -1.0 / (-tau + (1.0 + tau * tau).sqrt())
        };
        let c = 1.0 / (1.0 + t * t).sqrt();
        let s = t * c;
        let app = a[p][p];
        let aqq = a[q][q];
        let apq = a[p][q];
        a[p][p] = app - t * apq;
        a[q][q] = aqq + t * apq;
        a[p][q] = 0.0;
        a[q][p] = 0.0;
        for r in 0..3 {
            if r != p && r != q {
                let arp = a[r][p];
                let arq = a[r][q];
                a[r][p] = c * arp - s * arq;
                a[p][r] = a[r][p];
                a[r][q] = s * arp + c * arq;
                a[q][r] = a[r][q];
            }
            let vrp = v[r][p];
            let vrq = v[r][q];
            v[r][p] = c * vrp - s * vrq;
            v[r][q] = s * vrp + c * vrq;
        }
    }
    let mut order = [0usize, 1, 2];
    order.sort_by(|&i, &j| a[j][j].total_cmp(&a[i][i]));
    let col = |idx: usize| [v[0][idx], v[1][idx], v[2][idx]];
    (col(order[0]), col(order[1]))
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

#[allow(clippy::too_many_arguments)]
fn assemble_normal_equations(
    points: &[[f64; 3]],
    uv: &[[f64; 2]],
    u_deg: usize,
    v_deg: usize,
    u_ctrl: usize,
    v_ctrl: usize,
    u_knots: &[f64],
    v_knots: &[f64],
) -> (Vec<Vec<f64>>, Vec<[f64; 3]>) {
    let m = u_ctrl * v_ctrl;
    let mut ata = vec![vec![0.0; m]; m];
    let mut atp = vec![[0.0; 3]; m];
    let mut active = Vec::with_capacity((u_deg + 1) * (v_deg + 1));

    for (p, &[u, v]) in points.iter().zip(uv) {
        let uspan = find_span(u_ctrl, u_deg, u, u_knots);
        let vspan = find_span(v_ctrl, v_deg, v, v_knots);
        let bu = basis_functions(uspan, u, u_deg, u_knots);
        let bv = basis_functions(vspan, v, v_deg, v_knots);
        active.clear();
        for (a, &na) in bu.iter().enumerate() {
            let iu = uspan - u_deg + a;
            for (b, &mb) in bv.iter().enumerate() {
                let iv = vspan - v_deg + b;
                let w = na * mb;
                if w.abs() > crate::tolerances::SUB_MACHINE_TOL {
                    active.push((iu * v_ctrl + iv, w));
                }
            }
        }
        for &(r, wr) in &active {
            for d in 0..3 {
                atp[r][d] += wr * p[d];
            }
            for &(c, wc) in &active {
                ata[r][c] += wr * wc;
            }
        }
    }
    (ata, atp)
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
                let j = (iu + 1) * v_ctrl + iv;
                ata[i][i] += weight;
                ata[j][j] += weight;
                ata[i][j] -= weight;
                ata[j][i] -= weight;
            }
            if iv + 1 < v_ctrl {
                let j = iu * v_ctrl + (iv + 1);
                ata[i][i] += weight;
                ata[j][j] += weight;
                ata[i][j] -= weight;
                ata[j][i] -= weight;
            }
        }
    }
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
    let mut u = u0.clamp(0.0, 1.0);
    let mut v = v0.clamp(0.0, 1.0);
    let mut best_dist = vec_dist(patch.eval(u, v), target);
    for _ in 0..8 {
        let s = patch.eval(u, v);
        let r = vec_sub(s, target);
        let du = patch.du(u, v);
        let dv = patch.dv(u, v);
        let j11 = vec_dot(du, du) + crate::tolerances::SINGULARITY_TOL;
        let j12 = vec_dot(du, dv);
        let j22 = vec_dot(dv, dv) + crate::tolerances::SINGULARITY_TOL;
        let det = j11 * j22 - j12 * j12;
        if det.abs() <= crate::tolerances::SQUARED_LENGTH_TOL {
            break;
        }
        let g1 = vec_dot(du, r);
        let g2 = vec_dot(dv, r);
        let step_u = -(j22 * g1 - j12 * g2) / det;
        let step_v = -(-j12 * g1 + j11 * g2) / det;
        let nu = (u + step_u).clamp(0.0, 1.0);
        let nv = (v + step_v).clamp(0.0, 1.0);
        let nd = vec_dist(patch.eval(nu, nv), target);
        if nd + crate::tolerances::ULTRA_FINE_TOL < best_dist {
            u = nu;
            v = nv;
            best_dist = nd;
        } else {
            break;
        }
        if step_u.abs() < crate::tolerances::DIRECTION_TOL
            && step_v.abs() < crate::tolerances::DIRECTION_TOL
        {
            break;
        }
    }
    best_dist
}
