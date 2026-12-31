// SPDX-License-Identifier: GPL-2.0-only
//! Rolling-ball Newton solver and directional normal curvature helpers for `surface_fillet`.

use super::super::primary_surfaces::NurbsSurfacePatch;
use super::fillet_solver::{FilletStation, eval_offset_point, eval_signed_normal};
use crate::vec3;

pub(super) struct BallProblem<'a> {
    pub sa: &'a NurbsSurfacePatch,
    pub sb: &'a NurbsSurfacePatch,
    pub sign_a: f64,
    pub sign_b: f64,
    pub drive: BallDrive,
}

/// What is given of a ball that touches two surfaces.
#[derive(Clone, Copy)]
pub(super) enum BallDrive {
    /// The radius, and one parameter of the first surface. The first unknown is its other one.
    Sweep {
        sweep_u_a: bool,
        t: f64,
        radius: f64,
    },
    /// The contact on the first surface. The first unknown is the radius as a part of `reach`.
    Contact { uv: (f64, f64), reach: f64 },
}

impl BallProblem<'_> {
    fn uv_a(&self, x0: f64) -> (f64, f64) {
        match self.drive {
            BallDrive::Sweep {
                sweep_u_a: true, t, ..
            } => (t, x0),
            BallDrive::Sweep { t, .. } => (x0, t),
            BallDrive::Contact { uv, .. } => uv,
        }
    }

    fn radius(&self, x0: f64) -> f64 {
        match self.drive {
            BallDrive::Sweep { radius, .. } => radius,
            BallDrive::Contact { reach, .. } => x0 * reach,
        }
    }

    /// A surface of a fillet with a radius has the domain 0 to 1.
    fn bounds(&self, col: usize) -> (f64, f64) {
        match (self.drive, col) {
            (BallDrive::Contact { .. }, 1) => self.sb.u_domain(),
            (BallDrive::Contact { .. }, 2) => self.sb.v_domain(),
            _ => (0.0, 1.0),
        }
    }

    fn eval_oa(&self, x0: f64) -> Option<[f64; 3]> {
        let (ua, va) = self.uv_a(x0);
        eval_offset_point(self.sa, ua, va, self.sign_a, self.radius(x0))
    }

    fn eval_ob(&self, x0: f64, ub: f64, vb: f64) -> Option<[f64; 3]> {
        eval_offset_point(self.sb, ub, vb, self.sign_b, self.radius(x0))
    }

    fn eval_f(&self, x: [f64; 3]) -> Option<[f64; 3]> {
        Some(vec3::sub(
            self.eval_oa(x[0])?,
            self.eval_ob(x[0], x[1], x[2])?,
        ))
    }

    /// The gap changes with the first unknown at both surfaces only when that is the radius.
    fn first_pair(&self, x: [f64; 3], (lo, hi): (f64, f64)) -> Option<([f64; 3], [f64; 3])> {
        match self.drive {
            BallDrive::Sweep { .. } => Some((self.eval_oa(hi)?, self.eval_oa(lo)?)),
            BallDrive::Contact { .. } => {
                let at = |x0| self.eval_f([x0, x[1], x[2]]);
                Some((at(hi)?, at(lo)?))
            }
        }
    }
}

pub(super) fn solve_ball_station(
    prob: &BallProblem<'_>,
    mut x: [f64; 3],
) -> Result<([f64; 3], FilletStation), String> {
    for _ in 0..24 {
        let Some(next) = ball_newton_step(prob, x)? else {
            break;
        };
        x = next;
    }
    build_ball_station(prob, x)
}

fn ball_newton_step(prob: &BallProblem<'_>, x: [f64; 3]) -> Result<Option<[f64; 3]>, String> {
    let f0 = prob
        .eval_f(x)
        .ok_or("degenerate surface normal in fillet solver")?;
    let norm0 = vec3::norm(f0);
    if norm0 < crate::tolerances::SOLVER_RELATIVE_TOL {
        return Ok(None);
    }
    let dx = solve_3x3(ball_jacobian(prob, x)?, [-f0[0], -f0[1], -f0[2]])
        .ok_or("singular rolling-ball Jacobian (surfaces may be parallel)")?;
    Ok(ball_line_search(prob, x, dx, norm0))
}

fn ball_jacobian(prob: &BallProblem<'_>, x: [f64; 3]) -> Result<[[f64; 3]; 3], String> {
    let mut jac = [[0.0; 3]; 3];
    for col in 0..3 {
        let deriv = ball_jacobian_col(prob, x, col)?;
        for (row, jac_row) in jac.iter_mut().enumerate() {
            jac_row[col] = deriv[row];
        }
    }
    Ok(jac)
}

fn ball_jacobian_col(prob: &BallProblem<'_>, x: [f64; 3], col: usize) -> Result<[f64; 3], String> {
    let h = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    let (low, high) = prob.bounds(col);
    let (hi, lo) = ((x[col] + h).clamp(low, high), (x[col] - h).clamp(low, high));
    let step = hi - lo;
    if step.abs() < crate::tolerances::SINGULARITY_TOL {
        return Err("fillet contact hit parameter boundary".into());
    }
    let (a, b) = ball_col_pair(prob, x, col, (lo, hi)).ok_or("degenerate normal in Jacobian")?;
    Ok(vec3::scale(vec3::sub(a, b), 1.0 / step))
}

fn ball_col_pair(
    prob: &BallProblem<'_>,
    x: [f64; 3],
    col: usize,
    (lo, hi): (f64, f64),
) -> Option<([f64; 3], [f64; 3])> {
    match col {
        0 => prob.first_pair(x, (lo, hi)),
        1 => Some((prob.eval_ob(x[0], lo, x[2])?, prob.eval_ob(x[0], hi, x[2])?)),
        _ => Some((prob.eval_ob(x[0], x[1], lo)?, prob.eval_ob(x[0], x[1], hi)?)),
    }
}

fn ball_line_search(
    prob: &BallProblem<'_>,
    x: [f64; 3],
    dx: [f64; 3],
    norm0: f64,
) -> Option<[f64; 3]> {
    let mut alpha = 1.0;
    for _ in 0..8 {
        let cand = [0, 1, 2].map(|i| {
            let (low, high) = prob.bounds(i);
            (x[i] + alpha * dx[i]).clamp(low, high)
        });
        if prob.eval_f(cand).is_some_and(|fc| vec3::norm(fc) < norm0) {
            return Some(cand);
        }
        alpha *= 0.5;
    }
    None
}

fn build_ball_station(
    prob: &BallProblem<'_>,
    x: [f64; 3],
) -> Result<([f64; 3], FilletStation), String> {
    check_ball_residual(prob, x)?;
    let uv_a = prob.uv_a(x[0]);
    let uv_b = (x[1], x[2]);
    let radius = prob.radius(x[0]);
    let ra = prob.sign_a * radius;
    let rb = prob.sign_b * radius;
    let (pa, oa) = ball_contact_offset(prob.sa, uv_a, ra, "degenerate normal_a")?;
    let (pb, ob) = ball_contact_offset(prob.sb, uv_b, rb, "degenerate normal_b")?;
    let c = vec3::lerp(oa, ob, 0.5);
    Ok((x, FilletStation::new(uv_a, uv_b, radius, c, (pa, pb))))
}

fn ball_contact_offset(
    surf: &NurbsSurfacePatch,
    (u, v): (f64, f64),
    signed_r: f64,
    err: &str,
) -> Result<([f64; 3], [f64; 3]), String> {
    let (p, n) = surf.eval_point_and_normal(u, v).ok_or(err)?;
    Ok((p, vec3::add(p, vec3::scale(n, signed_r))))
}

fn check_ball_residual(prob: &BallProblem<'_>, x: [f64; 3]) -> Result<(), String> {
    let f = prob
        .eval_f(x)
        .ok_or("degenerate normal at fillet contact")?;
    let res = vec3::norm(f);
    if res > crate::tolerances::COARSE_SOLVER_TOL {
        return Err(no_contact_text(prob, x[0]));
    }
    Ok(())
}

/// The place and the radius are what the user can change. The parameter of the solver and its
/// residual follow from them, and tell the user nothing (#4405).
fn no_contact_text(prob: &BallProblem<'_>, across: f64) -> String {
    const MM_PER_CM: f64 = 10.0;
    // A contact line has its own text, which does not tell to change a radius.
    let BallDrive::Sweep { t, radius, .. } = prob.drive else {
        return "no ball at the contact line touches the second surface".into();
    };
    let (u, v) = prob.uv_a(across);
    let [x, y, z] = prob.sa.eval(u, v).map(|at| at * MM_PER_CM);
    format!(
        "No fillet at {:.0} % of the edge, near ({x:.1}, {y:.1}, {z:.1}) mm: a ball of radius \
         {:.3} mm does not touch the two surfaces there. Decrease the radius, or extend the \
         surfaces.",
        t * 100.0,
        radius * MM_PER_CM
    )
}

pub(crate) fn surface_normal_curvature(
    surf: &NurbsSurfacePatch,
    u: f64,
    v: f64,
    unit_tan: [f64; 3],
    sign: f64,
) -> [f64; 3] {
    let Some(rates) = tangent_param_rates(surf, u, v, unit_tan) else {
        return [0.0; 3];
    };
    let (hi, lo) = clamped_uv_step(surf, (u, v), rates);
    let ds = vec3::dist(surf.eval(hi.0, hi.1), surf.eval(lo.0, lo.1));
    if ds < crate::tolerances::SINGULARITY_TOL {
        return [0.0; 3];
    }
    eval_normal_curvature_diff(surf, (u, v), (hi, lo), (unit_tan, sign, ds)).unwrap_or([0.0; 3])
}

fn eval_normal_curvature_diff(
    surf: &NurbsSurfacePatch,
    (u, v): (f64, f64),
    (hi, lo): ((f64, f64), (f64, f64)),
    (unit_tan, sign, ds): ([f64; 3], f64, f64),
) -> Option<[f64; 3]> {
    let n0 = eval_signed_normal(surf, u, v, sign)?;
    let np = eval_signed_normal(surf, hi.0, hi.1, sign)?;
    let nm = eval_signed_normal(surf, lo.0, lo.1, sign)?;
    Some(vec3::scale(
        n0,
        -vec3::dot(unit_tan, vec3::scale(vec3::sub(np, nm), 1.0 / ds)),
    ))
}

fn clamped_uv_step(
    surf: &NurbsSurfacePatch,
    (u, v): (f64, f64),
    (du, dv): (f64, f64),
) -> ((f64, f64), (f64, f64)) {
    let h = crate::tolerances::COARSE_SOLVER_TOL;
    let ((u0, u1), (v0, v1)) = (surf.u_domain(), surf.v_domain());
    (
        ((u + h * du).clamp(u0, u1), (v + h * dv).clamp(v0, v1)),
        ((u - h * du).clamp(u0, u1), (v - h * dv).clamp(v0, v1)),
    )
}

fn tangent_param_rates(
    surf: &NurbsSurfacePatch,
    u: f64,
    v: f64,
    unit_tan: [f64; 3],
) -> Option<(f64, f64)> {
    let (su, sv) = (surf.du(u, v), surf.dv(u, v));
    let (g11, g12, g22) = (vec3::dot(su, su), vec3::dot(su, sv), vec3::dot(sv, sv));
    let det = g11 * g22 - g12 * g12;
    if det.abs() < crate::tolerances::ULTRA_FINE_TOL {
        return None;
    }
    let (r1, r2) = (vec3::dot(unit_tan, su), vec3::dot(unit_tan, sv));
    Some(((g22 * r1 - g12 * r2) / det, (g11 * r2 - g12 * r1) / det))
}

fn det3(a: [f64; 3], b: [f64; 3], c: [f64; 3]) -> f64 {
    a[0] * (b[1] * c[2] - b[2] * c[1]) - a[1] * (b[0] * c[2] - b[2] * c[0])
        + a[2] * (b[0] * c[1] - b[1] * c[0])
}

fn solve_3x3(m: [[f64; 3]; 3], b: [f64; 3]) -> Option<[f64; 3]> {
    let det = det3(m[0], m[1], m[2]);
    if det.abs() < crate::tolerances::ULTRA_FINE_TOL {
        return None;
    }
    let inv = 1.0 / det;
    let c = |j: usize| [m[0][j], m[1][j], m[2][j]];
    Some([
        det3(b, c(1), c(2)) * inv,
        det3(c(0), b, c(2)) * inv,
        det3(c(0), c(1), b) * inv,
    ])
}
