// SPDX-License-Identifier: GPL-2.0-only
//! Frame transport, parameter grid merging, and local profile blending for rail sweeps (#4251).

use super::{
    PrimarySurfaceError,
    basis::{
        averaged_clamped_knots, basis_functions, collocation_matrix, find_span, solve_linear_system,
    },
    orthogonal_unit, vec_add, vec_cross, vec_dot, vec_norm, vec_normalize, vec_scale, vec_sub,
};
use crate::surfacing::curves::NurbsCurve3D;

pub(super) type BirailFrame = ([f64; 3], [f64; 3], [f64; 3], [f64; 3], f64);
pub(super) type FrameStation = ([f64; 3], [f64; 3], [f64; 3], [f64; 3]);

pub(super) fn merge_param_grids(
    stations: &[f64],
    gen_v: &[f64],
) -> (Vec<f64>, Vec<usize>, Vec<usize>) {
    let tol = crate::tolerances::DIRECTION_TOL;
    let mut unique: Vec<f64> = stations.iter().chain(gen_v.iter()).copied().collect();
    unique.sort_by(f64::total_cmp);
    unique.dedup_by(|a, b| (*a - *b).abs() <= tol);
    let idx = |t: f64| {
        unique
            .iter()
            .position(|&x| (x - t).abs() <= tol)
            .unwrap_or(0)
    };
    let s_idx = stations.iter().map(|&v| idx(v)).collect();
    let g_idx = gen_v.iter().map(|&v| idx(v)).collect();
    (unique, s_idx, g_idx)
}

pub(super) fn blend_local_profiles(
    gen_locals: &[Vec<[f64; 3]>],
    gen_v: &[f64],
    eval_params: &[f64],
) -> Result<Vec<Vec<[f64; 3]>>, PrimarySurfaceError> {
    let m = gen_locals.len();
    if m == 1 {
        return Ok(vec![gen_locals[0].clone(); eval_params.len()]);
    }
    let degree = (m - 1).min(3);
    let knots = averaged_clamped_knots(gen_v, degree);
    let mat = collocation_matrix(gen_v, degree, &knots);
    let solved_per_u = solve_profile_cvs(gen_locals, &mat)?;
    Ok(eval_params
        .iter()
        .map(|&v| eval_blended_profile(&solved_per_u, m, degree, &knots, v.clamp(0.0, 1.0)))
        .collect())
}

fn solve_profile_cvs(
    gen_locals: &[Vec<[f64; 3]>],
    mat: &[Vec<f64>],
) -> Result<Vec<Vec<[f64; 3]>>, PrimarySurfaceError> {
    (0..gen_locals[0].len())
        .map(|iu| {
            let rhs: Vec<_> = gen_locals.iter().map(|g| g[iu]).collect();
            solve_linear_system(mat.to_vec(), rhs)
        })
        .collect()
}

fn eval_blended_profile(
    solved_per_u: &[Vec<[f64; 3]>],
    m: usize,
    degree: usize,
    knots: &[f64],
    vc: f64,
) -> Vec<[f64; 3]> {
    let span = find_span(m, degree, vc, knots);
    let basis = basis_functions(span, vc, degree, knots);
    solved_per_u
        .iter()
        .map(|cvs| {
            basis.iter().enumerate().fold([0.0; 3], |acc, (a, &na)| {
                let p = cvs[span - degree + a];
                [acc[0] + na * p[0], acc[1] + na * p[1], acc[2] + na * p[2]]
            })
        })
        .collect()
}

pub(super) fn birail_frames(
    rail1: &NurbsCurve3D,
    rail2: &NurbsCurve3D,
    params: &[f64],
) -> Result<Vec<BirailFrame>, PrimarySurfaceError> {
    let first = initial_birail_frame(rail1, rail2, params[0])?;
    let mut out = Vec::with_capacity(params.len());
    out.push(first);
    let mut prev_z = first.3;
    for &v in &params[1..] {
        let f = next_birail_frame(rail1, rail2, v, prev_z)?;
        prev_z = f.3;
        out.push(f);
    }
    Ok(out)
}

fn initial_birail_frame(
    rail1: &NurbsCurve3D,
    rail2: &NurbsCurve3D,
    v0: f64,
) -> Result<BirailFrame, PrimarySurfaceError> {
    let (p1, p2) = (rail1.eval(v0), rail2.eval(v0));
    let chord = vec_sub(p2, p1);
    let len = vec_norm(chord);
    if len < crate::tolerances::DIRECTION_TOL {
        return Err(PrimarySurfaceError::DegenerateGeometry(
            "birail start points on rail1 and rail2 coincide".into(),
        ));
    }
    let x0 = vec_scale(chord, 1.0 / len);
    let tang = vec_add(rail1.d1(v0), rail2.d1(v0));
    let z0 = vec_normalize(vec_cross(x0, tang)).unwrap_or_else(|| orthogonal_unit(x0));
    Ok((p1, x0, vec_cross(z0, x0), z0, len))
}

fn next_birail_frame(
    rail1: &NurbsCurve3D,
    rail2: &NurbsCurve3D,
    v: f64,
    prev_z: [f64; 3],
) -> Result<BirailFrame, PrimarySurfaceError> {
    let (p1, p2) = (rail1.eval(v), rail2.eval(v));
    let chord = vec_sub(p2, p1);
    let len = vec_norm(chord);
    if len < crate::tolerances::DIRECTION_TOL {
        return Err(PrimarySurfaceError::DegenerateGeometry(format!(
            "birail rails coincide at v={v:.4}"
        )));
    }
    let xk = vec_scale(chord, 1.0 / len);
    let proj = vec_sub(prev_z, vec_scale(xk, vec_dot(prev_z, xk)));
    let zk = vec_normalize(proj).unwrap_or_else(|| orthogonal_unit(xk));
    Ok((p1, xk, vec_cross(zk, xk), zk, len))
}

pub(super) fn parallel_transport_frames(
    rail: &NurbsCurve3D,
    params: &[f64],
    profile: &NurbsCurve3D,
) -> Result<Vec<FrameStation>, PrimarySurfaceError> {
    let first = initial_pt_frame(rail, params[0], profile)?;
    let mut frames = Vec::with_capacity(params.len());
    frames.push(first);
    let (mut t_prev, mut n_cur) = (first.1, first.2);
    for &v in &params[1..] {
        let f = next_pt_frame(rail, v, t_prev, n_cur);
        (t_prev, n_cur) = (f.1, f.2);
        frames.push(f);
    }
    Ok(frames)
}

fn initial_pt_frame(
    rail: &NurbsCurve3D,
    v0: f64,
    profile: &NurbsCurve3D,
) -> Result<FrameStation, PrimarySurfaceError> {
    let o0 = rail.eval(v0);
    let t0 = vec_normalize(rail.d1(v0)).ok_or_else(|| {
        PrimarySurfaceError::DegenerateGeometry("zero rail tangent at v=0".into())
    })?;
    let chord = vec_sub(profile.eval(1.0), profile.eval(0.0));
    let proj = vec_sub(chord, vec_scale(t0, vec_dot(chord, t0)));
    let n0 = vec_normalize(proj).unwrap_or_else(|| orthogonal_unit(t0));
    Ok((o0, t0, n0, vec_cross(t0, n0)))
}

fn next_pt_frame(
    rail: &NurbsCurve3D,
    v: f64,
    t_prev: [f64; 3],
    mut n_cur: [f64; 3],
) -> FrameStation {
    let ok = rail.eval(v);
    let tk = vec_normalize(rail.d1(v)).unwrap_or(t_prev);
    let rot_axis = vec_cross(t_prev, tk);
    let sin_a = vec_norm(rot_axis);
    if sin_a > crate::tolerances::SOLVER_RELATIVE_TOL {
        let axis = vec_scale(rot_axis, 1.0 / sin_a);
        let angle = sin_a.atan2(vec_dot(t_prev, tk).clamp(-1.0, 1.0));
        n_cur = rotate_about_axis(n_cur, axis, angle);
    }
    let n_orth = vec_sub(n_cur, vec_scale(tk, vec_dot(n_cur, tk)));
    let nk = vec_normalize(n_orth).unwrap_or_else(|| orthogonal_unit(tk));
    (ok, tk, nk, vec_cross(tk, nk))
}

fn rotate_about_axis(v: [f64; 3], axis: [f64; 3], angle: f64) -> [f64; 3] {
    let (s, c) = angle.sin_cos();
    let term1 = vec_scale(v, c);
    let term2 = vec_scale(vec_cross(axis, v), s);
    let term3 = vec_scale(axis, vec_dot(axis, v) * (1.0 - c));
    vec_add(term1, vec_add(term2, term3))
}
