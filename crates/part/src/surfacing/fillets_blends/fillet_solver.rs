// SPDX-License-Identifier: GPL-2.0-only
//! Internal rolling-ball contact solver, directional surface curvature, and closest-point
//! projection helpers for `surface_fillet` (Milestone M49 P1, #4252).

use super::super::primary_surfaces::NurbsSurfacePatch;
pub(crate) use super::fillet_ball::surface_normal_curvature;
use super::fillet_ball::{BallProblem, solve_ball_station};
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

fn make_ball_problem<'a>(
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
        sweep_u_a,
        t,
        radius,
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
        .and_then(|(sw, seed)| {
            trace_fillet_stations(spec, sw, seed, (sign_a, sign_b), initial_r, n_stations)
        });
    let first_err = match first {
        Ok(st) => return Ok(st),
        Err(e) => e,
    };
    trace_swapped_stations(spec, (sign_a, sign_b), initial_r, n_stations).map_err(|_| first_err)
}

fn trace_swapped_stations(
    spec: &SurfaceFilletSpec,
    (sa, sb): (f64, f64),
    initial_r: f64,
    n_stations: usize,
) -> Result<Vec<FilletStation>, String> {
    let mut sw = spec.clone();
    std::mem::swap(&mut sw.surface_a, &mut sw.surface_b);
    std::mem::swap(&mut sw.flip_normal_a, &mut sw.flip_normal_b);
    let (dir, seed) = select_spine_direction(&sw.surface_a, &sw.surface_b, sb, sa, initial_r)?;
    let st = trace_fillet_stations(&sw, dir, seed, (sb, sa), initial_r, n_stations)?;
    Ok(st.into_iter().map(swap_station).collect())
}

fn swap_station(st: FilletStation) -> FilletStation {
    FilletStation {
        ua: st.ub,
        va: st.vb,
        ub: st.ua,
        vb: st.va,
        radius: st.radius,
        center: st.center,
        pa: st.pb,
        pb: st.pa,
    }
}

pub(crate) fn trace_fillet_stations(
    spec: &SurfaceFilletSpec,
    sweep_u_a: bool,
    seed_mid: [f64; 3],
    signs: (f64, f64),
    initial_r: f64,
    n: usize,
) -> Result<Vec<FilletStation>, String> {
    let ts: Vec<f64> = (0..n).map(|i| i as f64 / (n - 1) as f64).collect();
    let (mid, mut out) = (n / 2, vec![None; n]);
    let (mx, ms) = solve_station_for_mode(spec, sweep_u_a, ts[mid], signs, initial_r, seed_mid)?;
    out[mid] = Some(ms);
    let seed = (mx, ms.radius);
    trace_station_sweep(spec, sweep_u_a, &ts, signs, seed, (mid + 1)..n, &mut out)?;
    trace_station_sweep(spec, sweep_u_a, &ts, signs, seed, (0..mid).rev(), &mut out)?;
    Ok(out
        .into_iter()
        .map(|s| s.expect("station filled"))
        .collect())
}

fn trace_station_sweep(
    spec: &SurfaceFilletSpec,
    sweep_u_a: bool,
    ts: &[f64],
    signs: (f64, f64),
    (mut prev_x, mut prev_r): ([f64; 3], f64),
    indices: impl Iterator<Item = usize>,
    out: &mut [Option<FilletStation>],
) -> Result<(), String> {
    for idx in indices {
        let (x, st) = solve_station_for_mode(spec, sweep_u_a, ts[idx], signs, prev_r, prev_x)?;
        (prev_x, prev_r, out[idx]) = (x, st.radius, Some(st));
    }
    Ok(())
}

fn solve_station_for_mode(
    spec: &SurfaceFilletSpec,
    sweep_u_a: bool,
    t: f64,
    signs: (f64, f64),
    r: f64,
    x: [f64; 3],
) -> Result<([f64; 3], FilletStation), String> {
    let target = spec.effective_radius_at(t);
    let surfs = (&spec.surface_a, &spec.surface_b);
    let make = |radius| make_ball_problem(surfs, signs, sweep_u_a, t, radius);
    if spec.mode == SurfaceFilletMode::Chordal {
        solve_chordal_station(make, target, r, x)
    } else {
        solve_ball_station(&make(target), x)
    }
}

fn solve_chordal_station<'a>(
    make: impl Fn(f64) -> BallProblem<'a>,
    target: f64,
    mut r: f64,
    mut x: [f64; 3],
) -> Result<([f64; 3], FilletStation), String> {
    for _ in 0..6 {
        let (nx, st) = solve_ball_station(&make(r), x)?;
        x = nx;
        let chord = vec3::dist(st.pa, st.pb);
        if (chord - target).abs() < crate::tolerances::FINE_NUMERIC_TOL {
            return Ok((x, st));
        }
        if chord > GEOM_EPS {
            r *= target / chord;
        }
    }
    solve_ball_station(&make(r), x)
}
