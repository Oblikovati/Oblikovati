// SPDX-License-Identifier: GPL-2.0-only
//! 2D UV polygon clipping and COS-bridge helpers for chained surface trimming (CAR-02, #4253).

use super::cos::{CurveOnSurface2D, hypot2};
use crate::surfacing::primary_surfaces::NurbsSurfacePatch;

pub(super) const DEDUP_TOL: f64 = 1e-7;

/// The natural boundary of a patch in UV, counter-clockwise.
pub(super) fn natural_uv_polygon(patch: &NurbsSurfacePatch) -> [[f64; 2]; 4] {
    let ((u0, u1), (v0, v1)) = (patch.u_domain(), patch.v_domain());
    [[u0, v0], [u1, v0], [u1, v1], [u0, v1]]
}

pub(super) fn subdivide_polygon(poly: &[[f64; 2]], patch: &NurbsSurfacePatch) -> Vec<[f64; 2]> {
    let (u0, u1) = patch.u_domain();
    let (v0, v1) = patch.v_domain();
    let max_step = 0.05
        * (u1 - u0)
            .hypot(v1 - v0)
            .max(crate::tolerances::DIRECTION_TOL);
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
    let (a, b) = (
        nearest_idx(cos_pts, exit_pt),
        nearest_idx(cos_pts, entry_pt),
    );
    for i in bridge_indices(a, b) {
        if point_in_polygon(cos_pts[i], outer) {
            push_dedup(out, cos_pts[i]);
        }
    }
}

fn bridge_indices(a: usize, b: usize) -> Vec<usize> {
    if a < b {
        ((a + 1)..b).collect()
    } else {
        ((b + 1)..a).rev().collect()
    }
}

/// Clip a 2D UV polygon against `[u_min, u_max] x [v_min, v_max]` using Sutherland-Hodgman
/// clipping, clamping output coordinates to the domain and deduplicating consecutive vertices.
pub(crate) fn clip_uv_polygon_to_domain(
    subject: &[[f64; 2]],
    u0: f64,
    u1: f64,
    v0: f64,
    v1: f64,
) -> Vec<[f64; 2]> {
    let domain = [[u0, v0], [u1, v0], [u1, v1], [u0, v1]];
    let mut out = Vec::new();
    for pt in clip_polygon_convex_or_bbox(subject, &domain) {
        push_dedup(&mut out, [pt[0].clamp(u0, u1), pt[1].clamp(v0, v1)]);
    }
    pop_closing_dup(&mut out);
    out
}

/// Remove the last vertex of a polygon when it repeats the first one.
pub(super) fn pop_closing_dup(out: &mut Vec<[f64; 2]>) {
    if let [first, .., last] = out.as_slice()
        && hypot2(*first, *last) <= DEDUP_TOL
    {
        out.pop();
    }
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
        output = clip_against_edge(&output, clip[i], clip[(i + 1) % m]);
    }
    pop_closing_dup(&mut output);
    output
}

fn clip_against_edge(input: &[[f64; 2]], c1: [f64; 2], c2: [f64; 2]) -> Vec<[f64; 2]> {
    let tol = -crate::tolerances::STRICT_GEOMETRIC_TOL;
    let mut out = Vec::with_capacity(input.len());
    for j in 0..input.len() {
        let (s, e) = (input[j], input[(j + 1) % input.len()]);
        let (s_in, e_in) = (cross_2d(c1, c2, s) >= tol, cross_2d(c1, c2, e) >= tol);
        if e_in {
            if !s_in && let Some(pt) = intersect_line_seg(s, e, c1, c2) {
                push_dedup(&mut out, pt);
            }
            push_dedup(&mut out, e);
        } else if s_in && let Some(pt) = intersect_line_seg(s, e, c1, c2) {
            push_dedup(&mut out, pt);
        }
    }
    out
}

fn cross_2d(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}

fn intersect_line_seg(s: [f64; 2], e: [f64; 2], c1: [f64; 2], c2: [f64; 2]) -> Option<[f64; 2]> {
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
        let intersects =
            ((yi > pt[1]) != (yj > pt[1])) && (pt[0] < (xj - xi) * (pt[1] - yi) / (yj - yi) + xi);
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
    let diag = (u1 - u0)
        .hypot(v1 - v0)
        .max(crate::tolerances::DIRECTION_TOL);
    let tol = (1e-3 * diag).max(1e-4);
    matches!(pts, [first, _, .., _, last] if hypot2(*first, *last) <= tol)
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
