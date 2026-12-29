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
    !(0..inner.len()).any(|i| {
        let (a0, a1) = (inner[i], inner[(i + 1) % inner.len()]);
        (0..outer.len()).any(|j| {
            segment_intersection_params(a0, a1, outer[j], outer[(j + 1) % outer.len()]).is_some()
        })
    })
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
    let mut edges = collect_outer_non_notch_edges(&outer_split, notch_ccw);
    append_reversed_interior_notch_edges(&notch_split, outer_ccw, &mut edges);
    trace_ccw_loops(&edges)
}

fn collect_outer_non_notch_edges(
    outer_split: &[[f64; 2]],
    notch_ccw: &[[f64; 2]],
) -> Vec<([f64; 2], [f64; 2])> {
    let mut edges = Vec::new();
    for i in 0..outer_split.len() {
        let (a, b) = (outer_split[i], outer_split[(i + 1) % outer_split.len()]);
        if hypot2(a, b) <= SNAP_TOL {
            continue;
        }
        let mid = [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])];
        let keep = boundary_edge_same_direction(mid, [b[0] - a[0], b[1] - a[1]], notch_ccw)
            .map_or_else(|| !point_in_polygon(mid, notch_ccw), |same| !same);
        if keep {
            edges.push((a, b));
        }
    }
    edges
}

fn append_reversed_interior_notch_edges(
    notch_split: &[[f64; 2]],
    outer_ccw: &[[f64; 2]],
    edges: &mut Vec<([f64; 2], [f64; 2])>,
) {
    for i in 0..notch_split.len() {
        let (c, d) = (notch_split[i], notch_split[(i + 1) % notch_split.len()]);
        if hypot2(c, d) <= SNAP_TOL {
            continue;
        }
        let mid = [0.5 * (c[0] + d[0]), 0.5 * (c[1] + d[1])];
        if !point_on_polygon_boundary(mid, outer_ccw) && point_in_polygon(mid, outer_ccw) {
            edges.push((d, c));
        }
    }
}

fn split_polygon_against(subject: &[[f64; 2]], other: &[[f64; 2]]) -> Vec<[f64; 2]> {
    let mut out = Vec::with_capacity(subject.len() + other.len());
    for i in 0..subject.len() {
        let (a0, a1) = (subject[i], subject[(i + 1) % subject.len()]);
        for t in edge_split_params(a0, a1, other) {
            push_dedup(
                &mut out,
                [a0[0] + t * (a1[0] - a0[0]), a0[1] + t * (a1[1] - a0[1])],
            );
        }
    }
    if out.len() >= 2 && hypot2(out[0], *out.last().expect("non-empty")) <= DEDUP_TOL {
        out.pop();
    }
    out
}

pub(super) fn edge_split_params(a0: [f64; 2], a1: [f64; 2], other: &[[f64; 2]]) -> Vec<f64> {
    let tol = crate::tolerances::DIRECTION_TOL;
    let inside = |t: &f64| *t > tol && *t < 1.0 - tol;
    let mut ts = vec![0.0_f64];
    ts.extend(
        other
            .iter()
            .filter_map(|&v| point_on_segment_param(v, a0, a1))
            .filter(inside),
    );
    let seg_t = |j| {
        segment_intersection_params(a0, a1, other[j], other[(j + 1) % other.len()]).map(|(t, _)| t)
    };
    ts.extend((0..other.len()).filter_map(seg_t).filter(inside));
    ts.sort_by(f64::total_cmp);
    ts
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
    let r = -crate::tolerances::CONFUSION_TOL..=1.0 + crate::tolerances::CONFUSION_TOL;
    (r.contains(&t) && r.contains(&u)).then_some((t.clamp(0.0, 1.0), u.clamp(0.0, 1.0)))
}

fn trace_ccw_loops(edges: &[([f64; 2], [f64; 2])]) -> Vec<Vec<[f64; 2]>> {
    if edges.is_empty() {
        return Vec::new();
    }
    let (verts, dir_edges, adj) = build_directed_edge_graph(edges);
    let mut used = vec![false; dir_edges.len()];
    let mut loops = Vec::new();
    for start_e in 0..dir_edges.len() {
        if !used[start_e]
            && let Some(poly) = trace_single_ccw_loop(start_e, &verts, &dir_edges, &adj, &mut used)
        {
            loops.push(poly);
        }
    }
    loops
}

type DirectedEdgeGraph = (Vec<[f64; 2]>, Vec<(usize, usize)>, Vec<Vec<usize>>);

fn build_directed_edge_graph(edges: &[([f64; 2], [f64; 2])]) -> DirectedEdgeGraph {
    let mut verts: Vec<[f64; 2]> = Vec::new();
    let mut dir_edges = Vec::with_capacity(edges.len());
    for &(a, b) in edges {
        let u = intern_vertex(&mut verts, a);
        let v = intern_vertex(&mut verts, b);
        if u != v {
            dir_edges.push((u, v));
        }
    }
    let mut adj = vec![Vec::new(); verts.len()];
    for (e_idx, &(u, _)) in dir_edges.iter().enumerate() {
        adj[u].push(e_idx);
    }
    (verts, dir_edges, adj)
}

fn intern_vertex(verts: &mut Vec<[f64; 2]>, pt: [f64; 2]) -> usize {
    if let Some(idx) = verts.iter().position(|&v| hypot2(v, pt) <= SNAP_TOL) {
        return idx;
    }
    verts.push(pt);
    verts.len() - 1
}

fn trace_single_ccw_loop(
    start_e: usize,
    verts: &[[f64; 2]],
    dir_edges: &[(usize, usize)],
    adj: &[Vec<usize>],
    used: &mut [bool],
) -> Option<Vec<[f64; 2]>> {
    let (mut curr_e, mut poly) = (start_e, Vec::new());
    for _ in 0..=dir_edges.len() {
        used[curr_e] = true;
        let (u, v) = dir_edges[curr_e];
        push_dedup(&mut poly, verts[u]);
        let Some(ne) = pick_next_ccw_edge(verts, dir_edges, adj, used, (u, v)) else {
            break;
        };
        curr_e = ne;
    }
    trim_closing_vertex(&mut poly);
    (poly.len() >= 3 && signed_area_2d(&poly) > AREA_TOL).then_some(poly)
}

fn trim_closing_vertex(poly: &mut Vec<[f64; 2]>) {
    if poly.len() >= 2 && hypot2(poly[0], *poly.last().expect("non-empty")) <= DEDUP_TOL {
        poly.pop();
    }
}

fn pick_next_ccw_edge(
    verts: &[[f64; 2]],
    dir_edges: &[(usize, usize)],
    adj: &[Vec<usize>],
    used: &[bool],
    (u, v): (usize, usize),
) -> Option<usize> {
    let in_dir = [verts[v][0] - verts[u][0], verts[v][1] - verts[u][1]];
    adj[v]
        .iter()
        .copied()
        .filter(|&e| !used[e])
        .max_by(|&e1, &e2| {
            turn_angle_ccw(in_dir, verts[v], verts[dir_edges[e1].1]).total_cmp(&turn_angle_ccw(
                in_dir,
                verts[v],
                verts[dir_edges[e2].1],
            ))
        })
}

fn turn_angle_ccw(in_dir: [f64; 2], v: [f64; 2], next_pt: [f64; 2]) -> f64 {
    let out_dir = [next_pt[0] - v[0], next_pt[1] - v[1]];
    let cross = in_dir[0] * out_dir[1] - in_dir[1] * out_dir[0];
    let dot = in_dir[0] * out_dir[0] + in_dir[1] * out_dir[1];
    cross.atan2(dot)
}
