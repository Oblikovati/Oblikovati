// SPDX-License-Identifier: GPL-2.0-only
//! 2D UV polygon clipping and COS-bridge helpers for chained surface trimming (CAR-02, #4253).

use super::cos::{CurveOnSurface2D, hypot2};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;

pub(super) const DEDUP_TOL: f64 = 1e-7;

pub(super) fn subdivide_polygon(poly: &[[f64; 2]], patch: &NurbsSurfacePatch) -> Vec<[f64; 2]> {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let max_step = 0.05 * (u1 - u0).hypot(v1 - v0).max(crate::tolerances::DIRECTION_TOL);
    let mut out = Vec::with_capacity(poly.len() * 2);
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        let steps = ((hypot2(a, b) / max_step).ceil() as usize).clamp(1, 16);
        for s in 0..steps {
            let t = (s as f64) / (steps as f64);
            out.push([a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]);
        }
    }
    out
}

pub(super) fn bisect_crossing<F: Fn([f64; 2]) -> f64>(
    a: [f64; 2],
    b: [f64; 2],
    sa: f64,
    eval_s: &F,
) -> [f64; 2] {
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..24 {
        let mid = 0.5 * (lo + hi);
        let p = [a[0] + mid * (b[0] - a[0]), a[1] + mid * (b[1] - a[1])];
        if (eval_s(p) >= 0.0) == (sa >= 0.0) {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let t = 0.5 * (lo + hi);
    [a[0] + t * (b[0] - a[0]), a[1] + t * (b[1] - a[1])]
}

pub(super) fn insert_cos_bridge(
    out: &mut Vec<[f64; 2]>,
    exit_pt: [f64; 2],
    entry_pt: [f64; 2],
    outer: &[[f64; 2]],
    cos_pts: &[[f64; 2]],
) {
    if cos_pts.len() < 2 {
        return;
    }
    let i_exit = nearest_idx(cos_pts, exit_pt);
    let i_entry = nearest_idx(cos_pts, entry_pt);
    if i_exit == i_entry {
        return;
    }
    let range: Vec<usize> = if i_exit < i_entry {
        ((i_exit + 1)..i_entry).collect()
    } else {
        ((i_entry + 1)..i_exit).rev().collect()
    };
    for idx in range {
        let pt = cos_pts[idx];
        if point_in_polygon(pt, outer) {
            push_dedup(out, pt);
        }
    }
}

/// Clip a 2D UV polygon against `[u_min, u_max] x [v_min, v_max]` using Sutherland-Hodgman
/// clipping, clamping output coordinates to the domain and deduplicating consecutive vertices.
pub(crate) fn clip_uv_polygon_to_domain(
    subject: &[[f64; 2]],
    u_min: f64,
    u_max: f64,
    v_min: f64,
    v_max: f64,
) -> Vec<[f64; 2]> {
    let domain_ccw = [
        [u_min, v_min],
        [u_max, v_min],
        [u_max, v_max],
        [u_min, v_max],
    ];
    let raw = clip_polygon_convex_or_bbox(subject, &domain_ccw);
    let mut out = Vec::with_capacity(raw.len());
    for pt in raw {
        let clamped = [pt[0].clamp(u_min, u_max), pt[1].clamp(v_min, v_max)];
        push_dedup(&mut out, clamped);
    }
    if out.len() >= 2 && hypot2(out[0], *out.last().expect("non-empty")) <= DEDUP_TOL {
        out.pop();
    }
    out
}

/// Clip a 2D UV polygon against the unit square `[0, 1] x [0, 1]` using Sutherland-Hodgman.
pub fn clip_uv_polygon_to_unit_square(subject: &[[f64; 2]]) -> Vec<[f64; 2]> {
    clip_uv_polygon_to_domain(subject, 0.0, 1.0, 0.0, 1.0)
}

/// Return `true` when `poly` (assumed CCW) is convex.
pub(super) fn is_convex_ccw(poly: &[[f64; 2]]) -> bool {
    let n = poly.len();
    if n < 3 {
        return false;
    }
    for i in 0..n {
        let a = poly[i];
        let b = poly[(i + 1) % n];
        let c = poly[(i + 2) % n];
        if cross_2d(a, b, c) < -crate::tolerances::STRICT_GEOMETRIC_TOL {
            return false;
        }
    }
    true
}

/// Sutherland-Hodgman polygon clipping of `subject` against a CCW `clip` polygon.
pub(super) fn clip_polygon_convex_or_bbox(
    subject: &[[f64; 2]],
    clip: &[[f64; 2]],
) -> Vec<[f64; 2]> {
    let mut output = subject.to_vec();
    let m = clip.len();
    for i in 0..m {
        if output.is_empty() {
            break;
        }
        let c1 = clip[i];
        let c2 = clip[(i + 1) % m];
        let input = std::mem::take(&mut output);
        let k = input.len();
        for j in 0..k {
            let s = input[j];
            let e = input[(j + 1) % k];
            let s_in = cross_2d(c1, c2, s) >= -crate::tolerances::STRICT_GEOMETRIC_TOL;
            let e_in = cross_2d(c1, c2, e) >= -crate::tolerances::STRICT_GEOMETRIC_TOL;
            if e_in {
                if !s_in
                    && let Some(pt) = intersect_line_seg(s, e, c1, c2)
                {
                    push_dedup(&mut output, pt);
                }
                push_dedup(&mut output, e);
            } else if s_in
                && let Some(pt) = intersect_line_seg(s, e, c1, c2)
            {
                push_dedup(&mut output, pt);
            }
        }
    }
    if output.len() >= 2 && hypot2(output[0], *output.last().expect("non-empty")) <= DEDUP_TOL {
        output.pop();
    }
    output
}

fn cross_2d(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn intersect_line_seg(
    s: [f64; 2],
    e: [f64; 2],
    c1: [f64; 2],
    c2: [f64; 2],
) -> Option<[f64; 2]> {
    let ds = [e[0] - s[0], e[1] - s[1]];
    let dc = [c2[0] - c1[0], c2[1] - c1[1]];
    let denom = ds[0] * dc[1] - ds[1] * dc[0];
    if denom.abs() < crate::tolerances::ULTRA_FINE_TOL {
        return None;
    }
    let t = ((c1[0] - s[0]) * dc[1] - (c1[1] - s[1]) * dc[0]) / denom;
    Some([s[0] + t * ds[0], s[1] + t * ds[1]])
}

pub(super) fn filter_holes_inside(
    holes: &[Vec<[f64; 2]>],
    outer: &[[f64; 2]],
) -> Vec<Vec<[f64; 2]>> {
    holes
        .iter()
        .filter(|h| !h.is_empty() && h.iter().all(|&p| point_in_polygon(p, outer)))
        .cloned()
        .collect()
}

pub(super) fn point_in_polygon(pt: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let mut inside = false;
    let n = poly.len();
    let mut j = n.saturating_sub(1);
    for i in 0..n {
        let (xi, yi) = (poly[i][0], poly[i][1]);
        let (xj, yj) = (poly[j][0], poly[j][1]);
        let intersects = ((yi > pt[1]) != (yj > pt[1]))
            && (pt[0] < (xj - xi) * (pt[1] - yi) / (yj - yi) + xi);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

pub(super) fn sample_cos_uv(
    cos: &CurveOnSurface2D,
    patch: &NurbsSurfacePatch,
    count: usize,
) -> Vec<[f64; 2]> {
    let (t0, t1) = cos.domain();
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let mut pts = Vec::with_capacity(count);
    for i in 0..count {
        let a = (i as f64) / ((count - 1) as f64);
        let uv = cos.eval(t0 + a * (t1 - t0));
        push_dedup(&mut pts, [uv[0].clamp(u0, u1), uv[1].clamp(v0, v1)]);
    }
    pts
}

pub(super) fn is_closed_uv_curve(pts: &[[f64; 2]], patch: &NurbsSurfacePatch) -> bool {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let diag = (u1 - u0).hypot(v1 - v0).max(crate::tolerances::DIRECTION_TOL);
    let tol = (1e-3 * diag).max(1e-4);
    pts.len() >= 4 && hypot2(pts[0], *pts.last().expect("non-empty")) <= tol
}

fn nearest_idx(pts: &[[f64; 2]], target: [f64; 2]) -> usize {
    pts.iter()
        .enumerate()
        .min_by(|(_, a), (_, b)| hypot2(**a, target).total_cmp(&hypot2(**b, target)))
        .map(|(i, _)| i)
        .unwrap_or(0)
}

pub(super) fn push_dedup(out: &mut Vec<[f64; 2]>, pt: [f64; 2]) {
    if out.last().is_none_or(|prev| hypot2(pt, *prev) > DEDUP_TOL) {
        out.push(pt);
    }
}
