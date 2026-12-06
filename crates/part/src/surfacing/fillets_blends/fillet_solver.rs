// SPDX-License-Identifier: GPL-2.0-only
//! Internal rolling-ball contact solver, directional surface curvature, and closest-point
//! projection helpers for `surface_fillet` (Milestone M49 P1, #4252).

use super::super::primary_surfaces::NurbsSurfacePatch;
use super::surface_fillet::{SurfaceFilletMode, SurfaceFilletSpec};
use crate::vec3;

const GEOM_EPS: f64 = 1e-12;

#[derive(Clone, Copy)]
pub(crate) struct FilletStation {
    pub ua: f64,
    pub va: f64,
    pub ub: f64,
    pub vb: f64,
    pub radius: f64,
    pub center: [f64; 3],
    pub pa: [f64; 3],
    pub pb: [f64; 3],
}

pub(crate) fn eval_signed_normal(
    surf: &NurbsSurfacePatch,
    u: f64,
    v: f64,
    sign: f64,
) -> Option<[f64; 3]> {
    surf.normal(u, v).map(|n| vec3::scale(n, sign))
}

fn eval_offset_point(
    surf: &NurbsSurfacePatch,
    u: f64,
    v: f64,
    sign: f64,
    radius: f64,
) -> Option<[f64; 3]> {
    let (pt, n) = surf.eval_point_and_normal(u, v)?;
    Some(vec3::add(pt, vec3::scale(n, sign * radius)))
}

fn seed_ball_guess(
    sa: &NurbsSurfacePatch,
    sb: &NurbsSurfacePatch,
    sign_a: f64,
    sign_b: f64,
    radius: f64,
) -> (f64, f64, f64, f64) {
    let grid = 7usize;
    let mut b_samples = Vec::with_capacity(grid * grid);
    for ib in 0..grid {
        let ub = (ib as f64 + 0.5) / (grid as f64);
        for jb in 0..grid {
            let vb = (jb as f64 + 0.5) / (grid as f64);
            if let Some(ob) = eval_offset_point(sb, ub, vb, sign_b, radius) {
                b_samples.push((ub, vb, ob));
            }
        }
    }
    let mut best = (0.5, 0.5, 0.5, 0.5);
    let mut best_d2 = f64::INFINITY;
    for ia in 0..grid {
        let ua = (ia as f64 + 0.5) / (grid as f64);
        for ja in 0..grid {
            let va = (ja as f64 + 0.5) / (grid as f64);
            let Some(oa) = eval_offset_point(sa, ua, va, sign_a, radius) else {
                continue;
            };
            for &(ub, vb, ob) in &b_samples {
                let d2 = vec3::norm_sq(vec3::sub(oa, ob));
                if d2 < best_d2 {
                    best_d2 = d2;
                    best = (ua, va, ub, vb);
                }
            }
        }
    }
    best
}

pub(crate) fn select_spine_direction(
    sa: &NurbsSurfacePatch,
    sb: &NurbsSurfacePatch,
    sign_a: f64,
    sign_b: f64,
    radius: f64,
) -> Result<(bool, [f64; 3]), String> {
    let (ua0, va0, ub0, vb0) = seed_ball_guess(sa, sb, sign_a, sign_b, radius);

    let mut best_dir: Option<(bool, [f64; 3], f64)> = None;
    for sweep_u_a in [true, false] {
        let x0 = if sweep_u_a {
            [va0, ub0, vb0]
        } else {
            [ua0, ub0, vb0]
        };
        let s_lo = solve_ball_station(sa, sb, sign_a, sign_b, sweep_u_a, 0.25, radius, x0);
        let s_mid = solve_ball_station(sa, sb, sign_a, sign_b, sweep_u_a, 0.5, radius, x0);
        let s_hi = solve_ball_station(sa, sb, sign_a, sign_b, sweep_u_a, 0.75, radius, x0);
        if let (Ok((_, st_lo)), Ok((x_mid, _)), Ok((_, st_hi))) = (s_lo, s_mid, s_hi) {
            let span = vec3::dist(st_lo.center, st_hi.center);
            if span > 1e-4 && best_dir.is_none_or(|(_, _, prev)| span > prev) {
                best_dir = Some((sweep_u_a, x_mid, span));
            }
        }
    }

    best_dir.map(|(dir, x, _)| (dir, x)).ok_or_else(|| {
        "No fillet: sets do not meet within radius (try flipping surface normals)".into()
    })
}

/// Trace rolling-ball stations along `surface_a`, falling back to tracing along `surface_b`
/// when `surface_b` spans a shorter extent along the intersection, and returning stations
/// in `(surface_a, surface_b)` order.
pub(crate) fn trace_fillet_stations_symmetric(
    spec: &SurfaceFilletSpec,
    sign_a: f64,
    sign_b: f64,
    initial_r: f64,
    n_stations: usize,
) -> Result<Vec<FilletStation>, String> {
    let first = select_spine_direction(&spec.surface_a, &spec.surface_b, sign_a, sign_b, initial_r)
        .and_then(|(sweep_u_a, seed_x)| {
            trace_fillet_stations(
                spec, sweep_u_a, seed_x, sign_a, sign_b, initial_r, n_stations,
            )
        });
    let first_err = match first {
        Ok(st) => return Ok(st),
        Err(e) => e,
    };
    let mut swapped = spec.clone();
    std::mem::swap(&mut swapped.surface_a, &mut swapped.surface_b);
    std::mem::swap(&mut swapped.flip_normal_a, &mut swapped.flip_normal_b);
    let (sweep_u_b, seed_b) = select_spine_direction(
        &swapped.surface_a,
        &swapped.surface_b,
        sign_b,
        sign_a,
        initial_r,
    )
    .map_err(|_| first_err.clone())?;
    let stations = trace_fillet_stations(
        &swapped, sweep_u_b, seed_b, sign_b, sign_a, initial_r, n_stations,
    )
    .map_err(|_| first_err)?;
    Ok(stations
        .into_iter()
        .map(|st| FilletStation {
            ua: st.ub,
            va: st.vb,
            ub: st.ua,
            vb: st.va,
            radius: st.radius,
            center: st.center,
            pa: st.pb,
            pb: st.pa,
        })
        .collect())
}

pub(crate) fn trace_fillet_stations(
    spec: &SurfaceFilletSpec,
    sweep_u_a: bool,
    seed_mid: [f64; 3],
    sign_a: f64,
    sign_b: f64,
    initial_r: f64,
    n_stations: usize,
) -> Result<Vec<FilletStation>, String> {
    let ts: Vec<f64> = (0..n_stations)
        .map(|i| (i as f64) / ((n_stations - 1) as f64))
        .collect();
    let mid_idx = n_stations / 2;
    let mut out: Vec<Option<FilletStation>> = vec![None; n_stations];

    let (mid_x, mid_st) = solve_station_for_mode(
        spec,
        sweep_u_a,
        ts[mid_idx],
        sign_a,
        sign_b,
        initial_r,
        seed_mid,
    )?;
    out[mid_idx] = Some(mid_st);

    let mut prev_x = mid_x;
    let mut prev_r = mid_st.radius;
    for idx in (mid_idx + 1)..n_stations {
        let (x, st) =
            solve_station_for_mode(spec, sweep_u_a, ts[idx], sign_a, sign_b, prev_r, prev_x)?;
        prev_x = x;
        prev_r = st.radius;
        out[idx] = Some(st);
    }

    let mut prev_x = mid_x;
    let mut prev_r = mid_st.radius;
    for idx in (0..mid_idx).rev() {
        let (x, st) =
            solve_station_for_mode(spec, sweep_u_a, ts[idx], sign_a, sign_b, prev_r, prev_x)?;
        prev_x = x;
        prev_r = st.radius;
        out[idx] = Some(st);
    }

    Ok(out
        .into_iter()
        .map(|s| s.expect("station filled"))
        .collect())
}

fn solve_station_for_mode(
    spec: &SurfaceFilletSpec,
    sweep_u_a: bool,
    t: f64,
    sign_a: f64,
    sign_b: f64,
    r_guess: f64,
    x_guess: [f64; 3],
) -> Result<([f64; 3], FilletStation), String> {
    let target = spec.effective_radius_at(t);
    if spec.mode != SurfaceFilletMode::Chordal {
        return solve_ball_station(
            &spec.surface_a,
            &spec.surface_b,
            sign_a,
            sign_b,
            sweep_u_a,
            t,
            target,
            x_guess,
        );
    }
    let mut r = r_guess;
    let mut x = x_guess;
    for _ in 0..6 {
        let (nx, st) = solve_ball_station(
            &spec.surface_a,
            &spec.surface_b,
            sign_a,
            sign_b,
            sweep_u_a,
            t,
            r,
            x,
        )?;
        x = nx;
        let chord = vec3::dist(st.pa, st.pb);
        if (chord - target).abs() < crate::tolerances::FINE_NUMERIC_TOL {
            return Ok((x, st));
        }
        if chord > GEOM_EPS {
            r *= target / chord;
        }
    }
    solve_ball_station(
        &spec.surface_a,
        &spec.surface_b,
        sign_a,
        sign_b,
        sweep_u_a,
        t,
        r,
        x,
    )
}

#[allow(clippy::too_many_arguments)]
fn solve_ball_station(
    sa: &NurbsSurfacePatch,
    sb: &NurbsSurfacePatch,
    sign_a: f64,
    sign_b: f64,
    sweep_u_a: bool,
    t: f64,
    radius: f64,
    mut x: [f64; 3],
) -> Result<([f64; 3], FilletStation), String> {
    let eval_oa = |x0: f64| -> Option<[f64; 3]> {
        let (ua, va) = if sweep_u_a { (t, x0) } else { (x0, t) };
        eval_offset_point(sa, ua, va, sign_a, radius)
    };
    let eval_ob = |ub: f64, vb: f64| -> Option<[f64; 3]> {
        eval_offset_point(sb, ub, vb, sign_b, radius)
    };
    let eval_f = |v: [f64; 3]| -> Option<[f64; 3]> {
        Some(vec3::sub(eval_oa(v[0])?, eval_ob(v[1], v[2])?))
    };

    let h = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    for _ in 0..24 {
        let oa0 = eval_oa(x[0])
            .ok_or_else(|| "degenerate surface normal in fillet solver".to_string())?;
        let ob0 = eval_ob(x[1], x[2])
            .ok_or_else(|| "degenerate surface normal in fillet solver".to_string())?;
        let f0 = vec3::sub(oa0, ob0);
        let norm0 = vec3::norm(f0);
        if norm0 < crate::tolerances::SOLVER_RELATIVE_TOL {
            break;
        }
        let mut jac = [[0.0; 3]; 3];
        for col in 0..3 {
            let p_hi = (x[col] + h).clamp(0.0, 1.0);
            let p_lo = (x[col] - h).clamp(0.0, 1.0);
            let step = p_hi - p_lo;
            if step.abs() < crate::tolerances::SINGULARITY_TOL {
                return Err("fillet contact hit parameter boundary".into());
            }
            let diff = match col {
                0 => vec3::sub(
                    eval_oa(p_hi).ok_or("degenerate normal in Jacobian")?,
                    eval_oa(p_lo).ok_or("degenerate normal in Jacobian")?,
                ),
                1 => vec3::sub(
                    eval_ob(p_lo, x[2]).ok_or("degenerate normal in Jacobian")?,
                    eval_ob(p_hi, x[2]).ok_or("degenerate normal in Jacobian")?,
                ),
                _ => vec3::sub(
                    eval_ob(x[1], p_lo).ok_or("degenerate normal in Jacobian")?,
                    eval_ob(x[1], p_hi).ok_or("degenerate normal in Jacobian")?,
                ),
            };
            for row in 0..3 {
                jac[row][col] = diff[row] / step;
            }
        }
        let dx = solve_3x3(jac, [-f0[0], -f0[1], -f0[2]]).ok_or_else(|| {
            "singular rolling-ball Jacobian (surfaces may be parallel)".to_string()
        })?;

        let mut alpha = 1.0;
        let mut accepted = false;
        for _ in 0..8 {
            let cand = [
                (x[0] + alpha * dx[0]).clamp(0.0, 1.0),
                (x[1] + alpha * dx[1]).clamp(0.0, 1.0),
                (x[2] + alpha * dx[2]).clamp(0.0, 1.0),
            ];
            if let Some(fc) = eval_f(cand)
                && vec3::norm(fc) < norm0
            {
                x = cand;
                accepted = true;
                break;
            }
            alpha *= 0.5;
        }
        if !accepted {
            break;
        }
    }

    let f_final = eval_f(x).ok_or_else(|| "degenerate normal at fillet contact".to_string())?;
    if vec3::norm(f_final) > crate::tolerances::COARSE_SOLVER_TOL {
        return Err(format!(
            "rolling-ball fillet did not converge at t={t:.3} (residual {:.3e})",
            vec3::norm(f_final)
        ));
    }

    let (ua, va) = if sweep_u_a { (t, x[0]) } else { (x[0], t) };
    let (ub, vb) = (x[1], x[2]);
    let (pa, raw_na) = sa.eval_point_and_normal(ua, va).ok_or("degenerate normal_a")?;
    let (pb, raw_nb) = sb.eval_point_and_normal(ub, vb).ok_or("degenerate normal_b")?;
    let na = vec3::scale(raw_na, sign_a);
    let nb = vec3::scale(raw_nb, sign_b);
    let center = vec3::scale(
        vec3::add(
            vec3::add(pa, vec3::scale(na, radius)),
            vec3::add(pb, vec3::scale(nb, radius)),
        ),
        0.5,
    );
    Ok((
        x,
        FilletStation {
            ua,
            va,
            ub,
            vb,
            radius,
            center,
            pa,
            pb,
        },
    ))
}

pub(crate) fn surface_normal_curvature(
    surf: &NurbsSurfacePatch,
    u: f64,
    v: f64,
    unit_tan: [f64; 3],
    sign: f64,
) -> [f64; 3] {
    let su = surf.du(u, v);
    let sv = surf.dv(u, v);
    let g11 = vec3::dot(su, su);
    let g12 = vec3::dot(su, sv);
    let g22 = vec3::dot(sv, sv);
    let det = g11 * g22 - g12 * g12;
    if det.abs() < crate::tolerances::ULTRA_FINE_TOL {
        return [0.0; 3];
    }
    let rhs1 = vec3::dot(unit_tan, su);
    let rhs2 = vec3::dot(unit_tan, sv);
    let du_ds = (g22 * rhs1 - g12 * rhs2) / det;
    let dv_ds = (g11 * rhs2 - g12 * rhs1) / det;

    let h = crate::tolerances::COARSE_SOLVER_TOL;
    let (u_min, u_max) = surf.u_domain();
    let (v_min, v_max) = surf.v_domain();
    let u_p = (u + h * du_ds).clamp(u_min, u_max);
    let v_p = (v + h * dv_ds).clamp(v_min, v_max);
    let u_m = (u - h * du_ds).clamp(u_min, u_max);
    let v_m = (v - h * dv_ds).clamp(v_min, v_max);
    let ds = vec3::dist(surf.eval(u_p, v_p), surf.eval(u_m, v_m));
    if ds < crate::tolerances::SINGULARITY_TOL {
        return [0.0; 3];
    }
    let (Some(n0), Some(np), Some(nm)) = (
        eval_signed_normal(surf, u, v, sign),
        eval_signed_normal(surf, u_p, v_p, sign),
        eval_signed_normal(surf, u_m, v_m, sign),
    ) else {
        return [0.0; 3];
    };
    let dn_ds = vec3::scale(vec3::sub(np, nm), 1.0 / ds);
    vec3::scale(n0, -vec3::dot(unit_tan, dn_ds))
}

pub(crate) fn closest_surface_uv(surf: &NurbsSurfacePatch, target: [f64; 3]) -> (f64, f64) {
    let (u0, u1) = surf.u_domain();
    let (v0, v1) = surf.v_domain();
    let mut best = (0.5 * (u0 + u1), 0.5 * (v0 + v1));
    let mut best_d2 = f64::INFINITY;
    let grid = 9usize;
    for i in 0..=grid {
        let u = u0 + (u1 - u0) * (i as f64) / (grid as f64);
        for j in 0..=grid {
            let v = v0 + (v1 - v0) * (j as f64) / (grid as f64);
            let d2 = vec3::norm_sq(vec3::sub(surf.eval(u, v), target));
            if d2 < best_d2 {
                best_d2 = d2;
                best = (u, v);
            }
        }
    }
    let (mut u, mut v) = best;
    for _ in 0..15 {
        let diff = vec3::sub(surf.eval(u, v), target);
        let su = surf.du(u, v);
        let sv = surf.dv(u, v);
        let g11 = vec3::dot(su, su);
        let g12 = vec3::dot(su, sv);
        let g22 = vec3::dot(sv, sv);
        let det = g11 * g22 - g12 * g12;
        if det.abs() < crate::tolerances::ULTRA_FINE_TOL {
            break;
        }
        let r1 = -vec3::dot(diff, su);
        let r2 = -vec3::dot(diff, sv);
        let du = (g22 * r1 - g12 * r2) / det;
        let dv = (g11 * r2 - g12 * r1) / det;
        u = (u + du).clamp(u0, u1);
        v = (v + dv).clamp(v0, v1);
        if du * du + dv * dv < crate::tolerances::SQUARED_STRICT_TOL {
            break;
        }
    }
    (u, v)
}

fn solve_3x3(m: [[f64; 3]; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let det = m[0][0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]);
    if det.abs() < crate::tolerances::ULTRA_FINE_TOL {
        return None;
    }
    let inv = 1.0 / det;
    let x0 = (b[0] * (m[1][1] * m[2][2] - m[1][2] * m[2][1])
        - m[0][1] * (b[1] * m[2][2] - m[1][2] * b[2])
        + m[0][2] * (b[1] * m[2][1] - m[1][1] * b[2]))
        * inv;
    let x1 = (m[0][0] * (b[1] * m[2][2] - m[1][2] * b[2])
        - b[0] * (m[1][0] * m[2][2] - m[1][2] * m[2][0])
        + m[0][2] * (m[1][0] * b[2] - b[1] * m[2][0]))
        * inv;
    let x2 = (m[0][0] * (m[1][1] * b[2] - b[1] * m[2][1])
        - m[0][1] * (m[1][0] * b[2] - b[1] * m[2][0])
        + b[0] * (m[1][0] * m[2][1] - m[1][1] * m[2][0]))
        * inv;
    Some([x0, x1, x2])
}
