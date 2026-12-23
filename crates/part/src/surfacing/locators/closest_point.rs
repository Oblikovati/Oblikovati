// SPDX-License-Identifier: GPL-2.0-only
//! Newton-Raphson closest-point projection onto 3D NURBS curves and tensor-product NURBS
//! surface patches (Milestone M49 P3, #4256).

use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;
use crate::vec3;

const NEWTON_TOL: f64 = 1e-12;
const MAX_NEWTON_ITERS: usize = 40;
const SURFACE_COARSE_GRID: usize = 24;

/// Find the closest point on `curve` to `query` via coarse sampling plus Newton-Raphson refinement.
///
/// Returns `(parameter, closest_point, distance)`.
///
/// Example:
/// ```ignore
/// let (t, pt, dist) = closest_point_on_curve(&curve, [1.0, 2.0, 0.0], None);
/// ```ignore
pub fn closest_point_on_curve(
    curve: &NurbsCurve3D,
    query: [f64; 3],
    seed: Option<f64>,
) -> (f64, [f64; 3], f64) {
    let table = build_curve_seed_table(curve);
    closest_point_on_curve_with_table(curve, query, seed, &table)
}

/// Find the closest point on `patch` to `query` via coarse grid seeding plus Newton-Raphson
/// refinement with exact boundary fallback.
///
/// Returns `([u, v], closest_point, distance)`.
///
/// Example:
/// ```ignore
/// let ([u, v], pt, dist) = closest_point_on_surface(&patch, [0.5, 0.5, 1.0], None);
/// ```ignore
pub fn closest_point_on_surface(
    patch: &NurbsSurfacePatch,
    query: [f64; 3],
    seed: Option<[f64; 2]>,
) -> ([f64; 2], [f64; 3], f64) {
    let table = build_surface_seed_table(patch);
    closest_point_on_surface_with_table(patch, query, seed, &table)
}

pub(crate) fn build_curve_seed_table(curve: &NurbsCurve3D) -> Vec<(f64, [f64; 3])> {
    let (t0, t1) = curve.domain();
    let count = (curve.control_points.len() * 8).clamp(32, 128);
    (0..=count)
        .map(|i| {
            let t = t0 + (i as f64 / count as f64) * (t1 - t0);
            (t, curve.eval(t))
        })
        .collect()
}

pub(crate) fn closest_point_on_curve_with_table(
    curve: &NurbsCurve3D,
    query: [f64; 3],
    seed: Option<f64>,
    table: &[(f64, [f64; 3])],
) -> (f64, [f64; 3], f64) {
    let (t_min, t_max) = curve.domain();
    let mut t = table[0].0;
    let mut best_sq = vec3::norm_sq(vec3::sub(table[0].1, query));

    for &(ti, pi) in table.iter().skip(1) {
        let d2 = vec3::norm_sq(vec3::sub(pi, query));
        if d2 < best_sq {
            best_sq = d2;
            t = ti;
        }
    }
    if let Some(s) = seed {
        let sc = s.clamp(t_min, t_max);
        let d2 = vec3::norm_sq(vec3::sub(curve.eval(sc), query));
        if d2 < best_sq {
            best_sq = d2;
            t = sc;
        }
    }

    for _ in 0..MAX_NEWTON_ITERS {
        let ders = curve.derivatives(t, 2);
        let r = vec3::sub(ders[0], query);
        let c1 = ders[1];
        let c2 = ders[2];
        let g = vec3::dot(r, c1);
        let c1_sq = vec3::norm_sq(c1);
        let r_norm = vec3::norm(r);
        if g.abs() <= NEWTON_TOL * (c1_sq.sqrt() * r_norm + 1.0) {
            break;
        }
        let h_full = c1_sq + vec3::dot(r, c2);
        let denom = if h_full > crate::tolerances::ULTRA_FINE_TOL {
            h_full
        } else {
            c1_sq
        };
        if denom <= crate::tolerances::SUB_MACHINE_TOL {
            break;
        }
        let dt = -g / denom;
        let mut alpha = 1.0;
        let mut accepted = false;
        while alpha >= crate::tolerances::COARSE_SOLVER_TOL {
            let tn = (t + alpha * dt).clamp(t_min, t_max);
            let pn = curve.eval(tn);
            let d2 = vec3::norm_sq(vec3::sub(pn, query));
            if d2 <= best_sq + crate::tolerances::MACHINE_GUARD_TOL {
                let moved = (tn - t).abs();
                t = tn;
                best_sq = d2;
                accepted = true;
                if moved < NEWTON_TOL {
                    return (t, pn, d2.sqrt());
                }
                break;
            }
            alpha *= 0.5;
        }
        if !accepted {
            break;
        }
    }

    let pt = curve.eval(t);
    (t, pt, vec3::dist(pt, query))
}

pub(crate) fn build_surface_seed_table(patch: &NurbsSurfacePatch) -> Vec<([f64; 2], [f64; 3])> {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let g = SURFACE_COARSE_GRID;
    let mut table = Vec::with_capacity((g + 1) * (g + 1));
    for iu in 0..=g {
        let u = u0 + (iu as f64 / g as f64) * (u1 - u0);
        for iv in 0..=g {
            let v = v0 + (iv as f64 / g as f64) * (v1 - v0);
            table.push(([u, v], patch.eval(u, v)));
        }
    }
    table
}

pub(crate) fn closest_point_on_surface_with_table(
    patch: &NurbsSurfacePatch,
    query: [f64; 3],
    seed: Option<[f64; 2]>,
    table: &[([f64; 2], [f64; 3])],
) -> ([f64; 2], [f64; 3], f64) {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let mut uv = table[0].0;
    let mut best_sq = vec3::norm_sq(vec3::sub(table[0].1, query));

    for &(cand_uv, cand_p) in table.iter().skip(1) {
        let d2 = vec3::norm_sq(vec3::sub(cand_p, query));
        if d2 < best_sq {
            best_sq = d2;
            uv = cand_uv;
        }
    }
    if let Some([su, sv]) = seed {
        let cand = [su.clamp(u_min, u_max), sv.clamp(v_min, v_max)];
        let d2 = vec3::norm_sq(vec3::sub(patch.eval(cand[0], cand[1]), query));
        if d2 < best_sq {
            best_sq = d2;
            uv = cand;
        }
    }

    let eps_u = ((u_max - u_min) * crate::tolerances::GEOMETRIC_COINCIDENCE_TOL)
        .max(crate::tolerances::DIRECTION_TOL);
    let eps_v = ((v_max - v_min) * crate::tolerances::GEOMETRIC_COINCIDENCE_TOL)
        .max(crate::tolerances::DIRECTION_TOL);

    for _ in 0..MAX_NEWTON_ITERS {
        let p = patch.eval(uv[0], uv[1]);
        let r = vec3::sub(p, query);
        let su = patch.du(uv[0], uv[1]);
        let sv = patch.dv(uv[0], uv[1]);
        let gu = vec3::dot(r, su);
        let gv = vec3::dot(r, sv);

        let r_norm = vec3::norm(r);
        let scale_u = vec3::norm(su) * r_norm + 1.0;
        let scale_v = vec3::norm(sv) * r_norm + 1.0;
        let u_blocked = (uv[0] <= u_min + crate::tolerances::SUB_PARAMETRIC_TOL && gu >= 0.0)
            || (uv[0] >= u_max - crate::tolerances::SUB_PARAMETRIC_TOL && gu <= 0.0);
        let v_blocked = (uv[1] <= v_min + crate::tolerances::SUB_PARAMETRIC_TOL && gv >= 0.0)
            || (uv[1] >= v_max - crate::tolerances::SUB_PARAMETRIC_TOL && gv <= 0.0);
        if (u_blocked || gu.abs() <= NEWTON_TOL * scale_u)
            && (v_blocked || gv.abs() <= NEWTON_TOL * scale_v)
        {
            break;
        }

        let (du, dv) = surface_newton_step(
            patch, uv, r, su, sv, gu, gv, u_blocked, v_blocked, eps_u, eps_v,
        );
        if du.hypot(dv) < crate::tolerances::MACHINE_GUARD_TOL {
            break;
        }

        let mut alpha = 1.0;
        let mut accepted = false;
        while alpha >= crate::tolerances::COARSE_SOLVER_TOL {
            let nu = (uv[0] + alpha * du).clamp(u_min, u_max);
            let nv = (uv[1] + alpha * dv).clamp(v_min, v_max);
            let pn = patch.eval(nu, nv);
            let d2 = vec3::norm_sq(vec3::sub(pn, query));
            if d2 <= best_sq + crate::tolerances::MACHINE_GUARD_TOL {
                let moved = (nu - uv[0]).hypot(nv - uv[1]);
                uv = [nu, nv];
                best_sq = d2;
                accepted = true;
                if moved < NEWTON_TOL {
                    return (uv, pn, d2.sqrt());
                }
                break;
            }
            alpha *= 0.5;
        }
        if !accepted {
            break;
        }
    }

    let pt = patch.eval(uv[0], uv[1]);
    (uv, pt, vec3::dist(pt, query))
}

#[allow(clippy::too_many_arguments)]
fn surface_newton_step(
    patch: &NurbsSurfacePatch,
    uv: [f64; 2],
    r: [f64; 3],
    su: [f64; 3],
    sv: [f64; 3],
    gu: f64,
    gv: f64,
    u_blocked: bool,
    v_blocked: bool,
    eps_u: f64,
    eps_v: f64,
) -> (f64, f64) {
    let (u_min, u_max) = patch.u_domain();
    let (v_min, v_max) = patch.v_domain();
    let suu = finite_diff_du(patch, uv[0], uv[1], eps_u, u_min, u_max);
    let svv = finite_diff_dv(patch, uv[0], uv[1], eps_v, v_min, v_max);
    let suv = finite_diff_duv(patch, uv[0], uv[1], eps_v, v_min, v_max);

    let g_uu = vec3::dot(su, su);
    let g_uv = vec3::dot(su, sv);
    let g_vv = vec3::dot(sv, sv);

    let h_uu = g_uu + vec3::dot(r, suu);
    let h_uv = g_uv + vec3::dot(r, suv);
    let h_vv = g_vv + vec3::dot(r, svv);

    if u_blocked {
        let denom = if h_vv > crate::tolerances::ULTRA_FINE_TOL {
            h_vv
        } else {
            g_vv
        };
        return if denom > crate::tolerances::SUB_MACHINE_TOL {
            (0.0, -gv / denom)
        } else {
            (0.0, 0.0)
        };
    }
    if v_blocked {
        let denom = if h_uu > crate::tolerances::ULTRA_FINE_TOL {
            h_uu
        } else {
            g_uu
        };
        return if denom > crate::tolerances::SUB_MACHINE_TOL {
            (-gu / denom, 0.0)
        } else {
            (0.0, 0.0)
        };
    }

    let det_h = h_uu * h_vv - h_uv * h_uv;
    if h_uu > crate::tolerances::ULTRA_FINE_TOL && det_h > crate::tolerances::SQUARED_LENGTH_TOL {
        let du = (-gu * h_vv + gv * h_uv) / det_h;
        let dv = (-gv * h_uu + gu * h_uv) / det_h;
        if gu * du + gv * dv < 0.0 {
            return (du, dv);
        }
    }

    let det_g = g_uu * g_vv - g_uv * g_uv;
    if det_g > crate::tolerances::SQUARED_LENGTH_TOL {
        (
            (-gu * g_vv + gv * g_uv) / det_g,
            (-gv * g_uu + gu * g_uv) / det_g,
        )
    } else {
        let d = g_uu + g_vv + crate::tolerances::SINGULARITY_TOL;
        (-gu / d, -gv / d)
    }
}

fn finite_diff_du(
    patch: &NurbsSurfacePatch,
    u: f64,
    v: f64,
    eps: f64,
    u_min: f64,
    u_max: f64,
) -> [f64; 3] {
    let u_lo = (u - eps).max(u_min);
    let u_hi = (u + eps).min(u_max);
    let span = u_hi - u_lo;
    if span <= crate::tolerances::MACHINE_GUARD_TOL {
        return [0.0; 3];
    }
    vec3::scale(vec3::sub(patch.du(u_hi, v), patch.du(u_lo, v)), 1.0 / span)
}

fn finite_diff_dv(
    patch: &NurbsSurfacePatch,
    u: f64,
    v: f64,
    eps: f64,
    v_min: f64,
    v_max: f64,
) -> [f64; 3] {
    let v_lo = (v - eps).max(v_min);
    let v_hi = (v + eps).min(v_max);
    let span = v_hi - v_lo;
    if span <= crate::tolerances::MACHINE_GUARD_TOL {
        return [0.0; 3];
    }
    vec3::scale(vec3::sub(patch.dv(u, v_hi), patch.dv(u, v_lo)), 1.0 / span)
}

fn finite_diff_duv(
    patch: &NurbsSurfacePatch,
    u: f64,
    v: f64,
    eps: f64,
    v_min: f64,
    v_max: f64,
) -> [f64; 3] {
    let v_lo = (v - eps).max(v_min);
    let v_hi = (v + eps).min(v_max);
    let span = v_hi - v_lo;
    if span <= crate::tolerances::MACHINE_GUARD_TOL {
        return [0.0; 3];
    }
    vec3::scale(vec3::sub(patch.du(u, v_hi), patch.du(u, v_lo)), 1.0 / span)
}
