// SPDX-License-Identifier: GPL-2.0-only
//! Adaptive 2D B-spline offsetting via Martensite `Geom2dOffsetCurve` (#4361).
use super::thin_profile_geom::{Seg2D, TaggedSeg, ThinCurveRole};
use martensite_tkbo::profile_extrusion::{ProfileCurveId, Resolution};
use martensite_tkernel::{ncollection::Array1, standard::Handle};
use martensite_tkg2d::geom2d::{Geom2dBSplineCurve, Geom2dCurve, Geom2dOffsetCurve};
use martensite_tkmath::gp::Point2;

const AREA_SAMPLES_PER_SPAN: usize = 16;
const MAX_SUBDIV_DEPTH: u32 = 8;

/// Offset a 2D B-spline along its left normal by `signed_dist` using Martensite
/// `Geom2dOffsetCurve` and adaptive chordal subdivision within `resolution.display.chordal`.
pub(super) fn offset_spline_segments(
    (parent, role): (ProfileCurveId, ThinCurveRole),
    degree: u32,
    poles: &[[f64; 2]],
    weights: Option<&[f64]>,
    knots: &[f64],
    signed_dist: f64,
    resolution: Resolution,
) -> Result<Vec<TaggedSeg>, String> {
    let curve = offset_or_basis_curve(degree, poles, weights, knots, signed_dist, resolution)?;
    let spans = unique_knot_spans(knots);
    if spans.is_empty() {
        return Err("thin feature spline: expected at least one non-degenerate knot span".into());
    }
    let chord_tol = resolution.display.chordal.max(resolution.weld);
    let pts = sample_spans(&curve, &spans, chord_tol)?;
    Ok(points_to_tagged_lines(parent, role, &pts, resolution.weld))
}

pub(super) fn spline_signed_area(
    degree: u32,
    poles: &[[f64; 2]],
    weights: Option<&[f64]>,
    knots: &[f64],
) -> f64 {
    let Ok(curve) = build_geom2d_bspline(degree, poles, weights, knots) else {
        return 0.0;
    };
    let (Some(u0), Some(u1)) = (knots.first().copied(), knots.last().copied()) else {
        return 0.0;
    };
    let steps = unique_knot_spans(knots).len().max(1) * AREA_SAMPLES_PER_SPAN;
    integrate_curve_area(&curve, u0, u1, steps)
}

pub(super) fn reverse_spline(
    start: [f64; 2],
    end: [f64; 2],
    degree: u32,
    mut poles: Vec<[f64; 2]>,
    mut weights: Option<Vec<f64>>,
    knots: Vec<f64>,
) -> Seg2D {
    poles.reverse();
    weights.iter_mut().for_each(|ws| ws.reverse());
    Seg2D::Spline {
        start: end,
        end: start,
        degree,
        poles,
        weights,
        knots: reverse_flat_knots(&knots),
    }
}

fn offset_or_basis_curve(
    degree: u32,
    poles: &[[f64; 2]],
    weights: Option<&[f64]>,
    knots: &[f64],
    signed_dist: f64,
    resolution: Resolution,
) -> Result<Handle<dyn Geom2dCurve>, String> {
    let basis: Handle<dyn Geom2dCurve> =
        build_geom2d_bspline(degree, poles, weights, knots)?.cast();
    if signed_dist.abs() <= resolution.weld {
        return Ok(basis);
    }
    // Geom2dOffsetCurve offsets along the right normal (dy, -dx); negate for our left normal.
    let offset = Geom2dOffsetCurve::new(&basis, -signed_dist, false).map_err(err_str)?;
    Ok(Handle::new(offset).cast())
}

fn sample_spans(
    curve: &Handle<dyn Geom2dCurve>,
    spans: &[(f64, f64)],
    chord_tol: f64,
) -> Result<Vec<[f64; 2]>, String> {
    let mut pts = Vec::new();
    for &(u0, u1) in spans {
        let p0 = eval_point(curve, u0)?;
        let p1 = eval_point(curve, u1)?;
        if pts.is_empty() {
            pts.push(p0);
        }
        subdivide_span(curve, (u0, p0), (u1, p1), chord_tol, 0, &mut pts)?;
    }
    Ok(pts)
}

fn subdivide_span(
    curve: &Handle<dyn Geom2dCurve>,
    a: (f64, [f64; 2]),
    b: (f64, [f64; 2]),
    chord_tol: f64,
    depth: u32,
    out: &mut Vec<[f64; 2]>,
) -> Result<(), String> {
    let um = 0.5 * (a.0 + b.0);
    let pm = eval_point(curve, um)?;
    if depth >= MAX_SUBDIV_DEPTH || (depth >= 1 && point_to_chord_dist(pm, a.1, b.1) <= chord_tol) {
        out.push(b.1);
        return Ok(());
    }
    subdivide_span(curve, a, (um, pm), chord_tol, depth + 1, out)?;
    subdivide_span(curve, (um, pm), b, chord_tol, depth + 1, out)
}

fn points_to_tagged_lines(
    parent: ProfileCurveId,
    role: ThinCurveRole,
    pts: &[[f64; 2]],
    weld: f64,
) -> Vec<TaggedSeg> {
    pts.windows(2)
        .filter(|w| (w[1][0] - w[0][0]).hypot(w[1][1] - w[0][1]) > weld)
        .enumerate()
        .map(|(idx, w)| TaggedSeg {
            seg: Seg2D::Line {
                start: w[0],
                end: w[1],
            },
            parent,
            role,
            sub_index: idx as u32,
        })
        .collect()
}

fn eval_point(curve: &Handle<dyn Geom2dCurve>, u: f64) -> Result<[f64; 2], String> {
    let c = curve
        .get()
        .ok_or_else(|| "thin feature spline: null 2D curve".to_string())?;
    let p = c.value(u).map_err(err_str)?;
    Ok([p.x(), p.y()])
}

fn point_to_chord_dist(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if len == 0.0 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    ((p[0] - a[0]) * dy - (p[1] - a[1]) * dx).abs() / len
}

fn build_geom2d_bspline(
    degree: u32,
    poles: &[[f64; 2]],
    weights: Option<&[f64]>,
    knots: &[f64],
) -> Result<Handle<Geom2dBSplineCurve>, String> {
    let deg = i32::try_from(degree).map_err(|_| format!("spline degree {degree}: out of range"))?;
    let mut pts: Vec<Point2> = poles.iter().map(|p| Point2::new(p[0], p[1])).collect();
    let (mut uk, mut mults) = compress_knots(knots)?;
    let pa = Array1::from_slice(&mut pts);
    let ka = Array1::from_slice(&mut uk);
    let ma = Array1::from_slice(&mut mults);
    let curve = bspline_from_arrays(&pa, weights, &ka, &ma, deg)?;
    Ok(Handle::new(curve))
}

fn bspline_from_arrays(
    pa: &Array1<Point2>,
    weights: Option<&[f64]>,
    ka: &Array1<f64>,
    ma: &Array1<i32>,
    deg: i32,
) -> Result<Geom2dBSplineCurve, String> {
    match weights {
        Some(ws) => {
            let mut ws = ws.to_vec();
            Geom2dBSplineCurve::with_weights(pa, &Array1::from_slice(&mut ws), ka, ma, deg, false)
        }
        None => Geom2dBSplineCurve::new(pa, ka, ma, deg, false),
    }
    .map_err(err_str)
}

fn compress_knots(knots: &[f64]) -> Result<(Vec<f64>, Vec<i32>), String> {
    if knots.is_empty() {
        return Err("thin feature spline: expected non-empty knot vector".into());
    }
    let mut unique = Vec::new();
    let mut mults = Vec::new();
    for &k in knots {
        if unique.last().is_some_and(|&prev: &f64| prev == k) {
            if let Some(m) = mults.last_mut() {
                *m += 1;
            }
        } else {
            unique.push(k);
            mults.push(1);
        }
    }
    Ok((unique, mults))
}

fn unique_knot_spans(knots: &[f64]) -> Vec<(f64, f64)> {
    knots
        .windows(2)
        .filter(|w| w[1] > w[0])
        .map(|w| (w[0], w[1]))
        .collect()
}

fn integrate_curve_area(curve: &Handle<Geom2dBSplineCurve>, u0: f64, u1: f64, steps: usize) -> f64 {
    let Some(bs) = curve.get() else {
        return 0.0;
    };
    let Ok(mut prev) = bs.value(u0) else {
        return 0.0;
    };
    let mut area = 0.0;
    for i in 1..=steps {
        let u = u0 + (u1 - u0) * (i as f64) / (steps as f64);
        let Ok(next) = bs.value(u) else {
            return 0.0;
        };
        area += 0.5 * (prev.x() * next.y() - next.x() * prev.y());
        prev = next;
    }
    area
}

fn reverse_flat_knots(knots: &[f64]) -> Vec<f64> {
    let (Some(&u0), Some(&u1)) = (knots.first(), knots.last()) else {
        return Vec::new();
    };
    knots.iter().rev().map(|&k| u0 + u1 - k).collect()
}

fn err_str(cause: impl std::fmt::Display) -> String {
    cause.to_string()
}
