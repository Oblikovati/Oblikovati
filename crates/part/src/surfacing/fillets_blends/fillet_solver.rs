// SPDX-License-Identifier: GPL-2.0-only
//! Internal rolling-ball contact solver, directional surface curvature, and closest-point
//! projection helpers for `surface_fillet` (Milestone M49 P1, #4252).

use super::super::primary_surfaces::NurbsSurfacePatch;
pub(crate) use super::fillet_ball::surface_normal_curvature;
use super::fillet_ball::{BallDrive, BallProblem, solve_ball_station};
use crate::vec3;

#[derive(Clone, Copy, Debug)]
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

impl FilletStation {
    pub(super) fn new(
        (ua, va): (f64, f64),
        (ub, vb): (f64, f64),
        radius: f64,
        center: [f64; 3],
        (pa, pb): ([f64; 3], [f64; 3]),
    ) -> Self {
        Self {
            ua,
            va,
            ub,
            vb,
            radius,
            center,
            pa,
            pb,
        }
    }

    /// The place where the two tangents of the section meet: the edge without the fillet.
    pub(super) fn apex(&self) -> [f64; 3] {
        section_apex(self.center, self.pa, self.pb)
    }
}

/// The place where the tangents at the two ends of a circular arc meet.
pub(super) fn section_apex(center: [f64; 3], start: [f64; 3], end: [f64; 3]) -> [f64; 3] {
    let (a, b) = (vec3::sub(start, center), vec3::sub(end, center));
    let square = vec3::norm_sq(a);
    let factor = square / (square + vec3::dot(a, b));
    vec3::add(center, vec3::scale(vec3::add(a, b), factor))
}

pub(crate) fn eval_signed_normal(
    surf: &NurbsSurfacePatch,
    u: f64,
    v: f64,
    sign: f64,
) -> Option<[f64; 3]> {
    surf.normal(u, v).map(|n| vec3::scale(n, sign))
}

pub(super) fn eval_offset_point(
    surf: &NurbsSurfacePatch,
    u: f64,
    v: f64,
    sign: f64,
    radius: f64,
) -> Option<[f64; 3]> {
    let (pt, n) = surf.eval_point_and_normal(u, v)?;
    Some(vec3::add(pt, vec3::scale(n, sign * radius)))
}

fn sample_offset_grid(
    surf: &NurbsSurfacePatch,
    sign: f64,
    radius: f64,
    grid: usize,
) -> Vec<(f64, f64, [f64; 3])> {
    let mut out = Vec::with_capacity(grid * grid);
    for i in 0..grid {
        let u = (i as f64 + 0.5) / grid as f64;
        for j in 0..grid {
            let v = (j as f64 + 0.5) / grid as f64;
            if let Some(o) = eval_offset_point(surf, u, v, sign, radius) {
                out.push((u, v, o));
            }
        }
    }
    out
}

fn seed_ball_guess(
    sa: &NurbsSurfacePatch,
    sb: &NurbsSurfacePatch,
    (sign_a, sign_b): (f64, f64),
    radius: f64,
) -> (f64, f64, f64, f64) {
    let a_samples = sample_offset_grid(sa, sign_a, radius, 7);
    let b_samples = sample_offset_grid(sb, sign_b, radius, 7);
    let (mut best, mut best_d2) = ((0.5, 0.5, 0.5, 0.5), f64::INFINITY);
    for &(ua, va, oa) in &a_samples {
        for &(ub, vb, ob) in &b_samples {
            let d2 = vec3::norm_sq(vec3::sub(oa, ob));
            if d2 < best_d2 {
                (best_d2, best) = (d2, (ua, va, ub, vb));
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
    let s = seed_ball_guess(sa, sb, (sign_a, sign_b), radius);
    [true, false]
        .into_iter()
        .filter_map(|sw| probe_direction((sa, sb), (sign_a, sign_b), radius, s, sw))
        .max_by(|a, b| a.2.total_cmp(&b.2))
        .map(|(d, x, _)| (d, x))
        .ok_or_else(|| {
            "No fillet: sets do not meet within radius (try flipping surface normals)".into()
        })
}

fn probe_direction(
    surfs: (&NurbsSurfacePatch, &NurbsSurfacePatch),
    signs: (f64, f64),
    radius: f64,
    s: (f64, f64, f64, f64),
    sw: bool,
) -> Option<(bool, [f64; 3], f64)> {
    let x0 = [if sw { s.1 } else { s.0 }, s.2, s.3];
    probe_spine_span(surfs, signs, (sw, radius), x0)
        .filter(|(_, span)| *span > 1e-4)
        .map(|(xm, span)| (sw, xm, span))
}

pub(super) fn make_ball_problem<'a>(
    (sa, sb): (&'a NurbsSurfacePatch, &'a NurbsSurfacePatch),
    (sign_a, sign_b): (f64, f64),
    sweep_u_a: bool,
    t: f64,
    radius: f64,
) -> BallProblem<'a> {
    BallProblem {
        sa,
        sb,
        sign_a,
        sign_b,
        drive: BallDrive::Sweep {
            sweep_u_a,
            t,
            radius,
        },
    }
}

fn probe_spine_span(
    surfs: (&NurbsSurfacePatch, &NurbsSurfacePatch),
    signs: (f64, f64),
    (sweep_u_a, radius): (bool, f64),
    x0: [f64; 3],
) -> Option<([f64; 3], f64)> {
    let run =
        |t| solve_ball_station(&make_ball_problem(surfs, signs, sweep_u_a, t, radius), x0).ok();
    let ((_, lo), (x_mid, _), (_, hi)) = (run(0.25)?, run(0.5)?, run(0.75)?);
    Some((x_mid, vec3::dist(lo.center, hi.center)))
}
