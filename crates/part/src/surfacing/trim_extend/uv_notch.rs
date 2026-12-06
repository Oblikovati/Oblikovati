// SPDX-License-Identifier: GPL-2.0-only
//! 2D UV polygon notch subtraction for boundary-touching `keepOutside` trims (Gap 15, #4253).

use super::cos::hypot2;
use super::trim::signed_area_2d;
use super::uv_poly::{DEDUP_TOL, point_in_polygon, push_dedup};

const ON_SEG_TOL: f64 = 1e-7;
const SNAP_TOL: f64 = 1e-6;
const AREA_TOL: f64 = 1e-10;

/// Return `true` when `inner` lies strictly inside `outer` without touching or crossing `outer`.
pub(super) fn is_polygon_strictly_inside(inner: &[[f64; 2]], outer: &[[f64; 2]]) -> bool {
    if inner.len() < 3 || outer.len() < 3 {
        return false;
    }
    if !inner
        .iter()
        .all(|&p| !point_on_polygon_boundary(p, outer) && point_in_polygon(p, outer))
    {
        return false;
    }
    let ni = inner.len();
    let no = outer.len();
    for i in 0..ni {
        let a0 = inner[i];
        let a1 = inner[(i + 1) % ni];
        for j in 0..no {
            let b0 = outer[j];
            let b1 = outer[(j + 1) % no];
            if segment_intersection_params(a0, a1, b0, b1).is_some() {
                return false;
            }
        }
    }
    true
}

/// Subtract a CCW `notch_ccw` polygon from a CCW `outer_ccw` polygon (e.g. a boundary-touching
/// wheel-arch cutout), returning zero, one, or more resulting CCW outer boundary polygons.
pub(super) fn subtract_notch_from_outer(
    outer_ccw: &[[f64; 2]],
    notch_ccw: &[[f64; 2]],
) -> Vec<Vec<[f64; 2]>> {
    if outer_ccw.len() < 3 || notch_ccw.len() < 3 {
        return Vec::new();
    }
    let outer_split = split_polygon_against(outer_ccw, notch_ccw);
    let notch_split = split_polygon_against(notch_ccw, outer_ccw);

    let mut edges: Vec<([f64; 2], [f64; 2])> = Vec::new();

    // 1. Keep edges of `outer_split` not covered by `notch_ccw`.
    let no = outer_split.len();
    for i in 0..no {
        let a = outer_split[i];
        let b = outer_split[(i + 1) % no];
        if hypot2(a, b) <= SNAP_TOL {
            continue;
        }
        let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
        if let Some(same_dir) =
            boundary_edge_same_direction(mid, [b[0] - a[0], b[1] - a[1]], notch_ccw)
        {
            if !same_dir {
                edges.push((a, b));
            }
        } else if !point_in_polygon(mid, notch_ccw) {
            edges.push((a, b));
        }
    }

    // 2. Keep interior edges of `notch_split` in reversed direction (detour around the notch).
    let nn = notch_split.len();
    for i in 0..nn {
        let c = notch_split[i];
        let d = notch_split[(i + 1) % nn];
        if hypot2(c, d) <= SNAP_TOL {
            continue;
        }
        let mid = [0.5 * (c[0] + d[0]), 0.5 * (c[1] + d[1])];
        if !point_on_polygon_boundary(mid, outer_ccw) && point_in_polygon(mid, outer_ccw) {
            edges.push((d, c));
        }
    }

    trace_ccw_loops(&edges)
}

fn split_polygon_against(subject: &[[f64; 2]], other: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let ns = subject.len();
    let no = other.len();
    let mut out = Vec::with_capacity(ns + no);
    for i in 0..ns {
        let a0 = subject[i];
        let a1 = subject[(i + 1) % ns];
        let mut ts = vec![0.0_f64];
        for &v in other {
            if let Some(t) = point_on_segment_param(v, a0, a1)
                && t > crate::tolerances::DIRECTION_TOL
                && t < 1.0 - crate::tolerances::DIRECTION_TOL
            {
                ts.push(t);
            }
        }
        for j in 0..no {
            let b0 = other[j];
            let b1 = other[(j + 1) % no];
            if let Some((t, _u)) = segment_intersection_params(a0, a1, b0, b1)
                && t > crate::tolerances::DIRECTION_TOL
                && t < 1.0 - crate::tolerances::DIRECTION_TOL
            {
                ts.push(t);
            }
        }
        ts.sort_by(f64::total_cmp);
        for t in ts {
            let pt = [a0[0] + t * (a1[0] - a0[0]), a0[1] + t * (a1[1] - a0[1])];
            push_dedup(&mut out, pt);
        }
    }
    if out.len() >= 2 && hypot2(out[0], *out.last().expect("non-empty")) <= DEDUP_TOL {
        out.pop();
    }
    out
}

fn point_on_segment_param(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> Option<f64> {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len2 = dx * dx + dy * dy;
    if len2 < crate::tolerances::SQUARED_LENGTH_TOL {
        return None;
    }
    let t = ((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len2;
    if !(-crate::tolerances::CONFUSION_TOL..=1.0 + crate::tolerances::CONFUSION_TOL).contains(&t) {
        return None;
    }
    let proj = [a[0] + t * dx, a[1] + t * dy];
    if hypot2(p, proj) <= ON_SEG_TOL {
        Some(t.clamp(0.0, 1.0))
    } else {
        None
    }
}

pub(super) fn point_on_polygon_boundary(p: [f64; 2], poly: &[[f64; 2]]) -> bool {
    let n = poly.len();
    for i in 0..n {
        if point_on_segment_param(p, poly[i], poly[(i + 1) % n]).is_some() {
            return true;
        }
    }
    false
}

fn boundary_edge_same_direction(mid: [f64; 2], dir: [f64; 2], poly: &[[f64; 2]]) -> Option<bool> {
    let n = poly.len();
    for i in 0..n {
        let c = poly[i];
        let d = poly[(i + 1) % n];
        if point_on_segment_param(mid, c, d).is_some() {
            let dot = dir[0] * (d[0] - c[0]) + dir[1] * (d[1] - c[1]);
            return Some(dot > 0.0);
        }
    }
    None
}

fn segment_intersection_params(
    a0: [f64; 2],
    a1: [f64; 2],
    b0: [f64; 2],
    b1: [f64; 2],
) -> Option<(f64, f64)> {
    let da = [a1[0] - a0[0], a1[1] - a0[1]];
    let db = [b1[0] - b0[0], b1[1] - b0[1]];
    let denom = da[0] * db[1] - da[1] * db[0];
    if denom.abs() < crate::tolerances::ULTRA_FINE_TOL {
        return None;
    }
    let diff = [b0[0] - a0[0], b0[1] - a0[1]];
    let t = (diff[0] * db[1] - diff[1] * db[0]) / denom;
    let u = (diff[0] * da[1] - diff[1] * da[0]) / denom;
    if (-crate::tolerances::CONFUSION_TOL..=1.0 + crate::tolerances::CONFUSION_TOL).contains(&t)
        && (-crate::tolerances::CONFUSION_TOL..=1.0 + crate::tolerances::CONFUSION_TOL).contains(&u)
    {
        Some((t.clamp(0.0, 1.0), u.clamp(0.0, 1.0)))
    } else {
        None
    }
}

fn trace_ccw_loops(edges: &[([f64; 2], [f64; 2])]) -> Vec<Vec<[f64; 2]>> {
    if edges.is_empty() {
        return Vec::new();
    }
    let mut verts: Vec<[f64; 2]> = Vec::new();
    let mut intern = |pt: [f64; 2]| -> usize {
        if let Some(idx) = verts.iter().position(|&v| hypot2(v, pt) <= SNAP_TOL) {
            idx
        } else {
            let idx = verts.len();
            verts.push(pt);
            idx
        }
    };

    let mut dir_edges: Vec<(usize, usize)> = Vec::with_capacity(edges.len());
    for &(a, b) in edges {
        let u = intern(a);
        let v = intern(b);
        if u != v {
            dir_edges.push((u, v));
        }
    }

    let mut adj: Vec<Vec<usize>> = vec![Vec::new(); verts.len()];
    for (e_idx, &(u, _)) in dir_edges.iter().enumerate() {
        adj[u].push(e_idx);
    }

    let mut used = vec![false; dir_edges.len()];
    let mut loops = Vec::new();
    let max_steps = dir_edges.len() + 1;

    for start_e in 0..dir_edges.len() {
        if used[start_e] {
            continue;
        }
        let start_v = dir_edges[start_e].0;
        let mut curr_e = start_e;
        let mut poly: Vec<[f64; 2]> = Vec::new();

        for _ in 0..max_steps {
            used[curr_e] = true;
            let (u, v) = dir_edges[curr_e];
            push_dedup(&mut poly, verts[u]);
            let in_dir = [verts[v][0] - verts[u][0], verts[v][1] - verts[u][1]];

            let next = adj[v]
                .iter()
                .copied()
                .filter(|&e| !used[e])
                .max_by(|&e1, &e2| {
                    let a1 = turn_angle_ccw(in_dir, verts[v], verts[dir_edges[e1].1]);
                    let a2 = turn_angle_ccw(in_dir, verts[v], verts[dir_edges[e2].1]);
                    a1.total_cmp(&a2)
                });

            if v == start_v && next.is_none() {
                break;
            }
            if let Some(ne) = next {
                // At a pinch vertex where we returned to start_v, continue into the detour if available.
                curr_e = ne;
            } else {
                break;
            }
        }

        if poly.len() >= 2 && hypot2(poly[0], *poly.last().expect("non-empty")) <= DEDUP_TOL {
            poly.pop();
        }
        if poly.len() >= 3 && signed_area_2d(&poly) > AREA_TOL {
            loops.push(poly);
        }
    }

    loops
}

fn turn_angle_ccw(in_dir: [f64; 2], v: [f64; 2], next_pt: [f64; 2]) -> f64 {
    let out_dir = [next_pt[0] - v[0], next_pt[1] - v[1]];
    let cross = in_dir[0] * out_dir[1] - in_dir[1] * out_dir[0];
    let dot = in_dir[0] * out_dir[0] + in_dir[1] * out_dir[1];
    cross.atan2(dot)
}
