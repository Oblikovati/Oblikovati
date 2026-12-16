// SPDX-License-Identifier: GPL-2.0-only
//! Oriented 2D closed-loop graph extraction and Green's theorem polygon integration (#4306).

use super::frame_region::RegionIntegral;
use crate::sketch::{Sketch2D, SketchArc2D, SketchEntityId};
use std::collections::{BTreeMap, BTreeSet};

// tol:geometric — 2D loop vertex coincidence quantum (cm) for oriented closed loop extraction.
const LOOP_WELD_CM: f64 = 1.0e-5;
// tol:geometric — minimum positive enclosed area (cm^2) for a non-degenerate profile loop.
const MIN_LOOP_AREA_CM2: f64 = 1.0e-10;

pub(super) fn extract_oriented_loop_regions(
    geom: &Sketch2D,
    allowed: &BTreeSet<SketchEntityId>,
) -> Vec<RegionIntegral> {
    let raw_edges = collect_non_construction_edges(geom, allowed);
    if raw_edges.len() < 3 {
        return Vec::new();
    }
    let (verts, mut edges) = weld_loop_graph(&raw_edges);
    prune_open_branches(&mut edges);
    trace_closed_cycles(&verts, &edges)
        .into_iter()
        .filter_map(|cycle| integrate_polygon_edges(&cycle))
        .collect()
}

fn collect_non_construction_edges(
    geom: &Sketch2D,
    allowed: &BTreeSet<SketchEntityId>,
) -> Vec<([f64; 2], [f64; 2])> {
    let mut edges = Vec::new();
    for line in geom.lines().iter().filter(|l| allowed.contains(&l.id)) {
        if let (Ok(a), Ok(b)) = (geom.point(line.endpoints[0]), geom.point(line.endpoints[1])) {
            edges.push((a.position, b.position));
        }
    }
    for arc in geom.arcs().iter().filter(|a| allowed.contains(&a.id)) {
        append_arc_chords(geom, *arc, &mut edges);
    }
    edges
}

fn append_arc_chords(geom: &Sketch2D, arc: SketchArc2D, out: &mut Vec<([f64; 2], [f64; 2])>) {
    let (Ok(c), Ok(s), Ok(e)) = (
        geom.point(arc.center),
        geom.point(arc.start),
        geom.point(arc.end),
    ) else {
        return;
    };
    let pts = sample_arc_pts(
        c.position,
        s.position,
        e.position,
        arc.counter_clockwise,
        24,
    );
    for pair in pts.windows(2) {
        out.push((pair[0], pair[1]));
    }
}

fn sample_arc_pts(c: [f64; 2], s: [f64; 2], e: [f64; 2], ccw: bool, steps: usize) -> Vec<[f64; 2]> {
    let r = (s[0] - c[0]).hypot(s[1] - c[1]);
    let a0 = (s[1] - c[1]).atan2(s[0] - c[0]);
    let a1 = (e[1] - c[1]).atan2(e[0] - c[0]);
    let tau = std::f64::consts::TAU;
    let sweep = if ccw {
        (a1 - a0).rem_euclid(tau)
    } else {
        -(a0 - a1).rem_euclid(tau)
    };
    (0..=steps)
        .map(|i| {
            let ang = a0 + sweep * (i as f64 / steps as f64);
            [c[0] + r * ang.cos(), c[1] + r * ang.sin()]
        })
        .collect()
}

fn weld_loop_graph(raw_edges: &[([f64; 2], [f64; 2])]) -> (Vec<[f64; 2]>, Vec<(usize, usize)>) {
    let mut map: BTreeMap<[i64; 2], usize> = BTreeMap::new();
    let mut verts = Vec::new();
    let mut edges = Vec::new();
    for &(a, b) in raw_edges {
        let u = intern_vertex(&mut map, &mut verts, a);
        let v = intern_vertex(&mut map, &mut verts, b);
        if u != v {
            edges.push((u, v));
        }
    }
    (verts, edges)
}

fn intern_vertex(
    map: &mut BTreeMap<[i64; 2], usize>,
    verts: &mut Vec<[f64; 2]>,
    p: [f64; 2],
) -> usize {
    let key = [
        (p[0] / LOOP_WELD_CM).round() as i64,
        (p[1] / LOOP_WELD_CM).round() as i64,
    ];
    *map.entry(key).or_insert_with(|| {
        verts.push(p);
        verts.len() - 1
    })
}

fn prune_open_branches(edges: &mut Vec<(usize, usize)>) {
    loop {
        let deg = vertex_degrees(edges);
        let before = edges.len();
        edges.retain(|&(u, v)| {
            deg.get(&u).copied().unwrap_or(0) >= 2 && deg.get(&v).copied().unwrap_or(0) >= 2
        });
        if edges.len() == before {
            break;
        }
    }
}

fn vertex_degrees(edges: &[(usize, usize)]) -> BTreeMap<usize, usize> {
    let mut deg = BTreeMap::new();
    for &(u, v) in edges {
        *deg.entry(u).or_insert(0) += 1;
        *deg.entry(v).or_insert(0) += 1;
    }
    deg
}

fn trace_closed_cycles(
    verts: &[[f64; 2]],
    edges: &[(usize, usize)],
) -> Vec<Vec<([f64; 2], [f64; 2])>> {
    let mut used = vec![false; edges.len()];
    let mut loops = Vec::new();
    for start_idx in 0..edges.len() {
        if !used[start_idx]
            && let Some(cycle) = walk_single_cycle(verts, edges, &mut used, start_idx)
        {
            loops.push(cycle);
        }
    }
    loops
}

fn walk_single_cycle(
    verts: &[[f64; 2]],
    edges: &[(usize, usize)],
    used: &mut [bool],
    start_idx: usize,
) -> Option<Vec<([f64; 2], [f64; 2])>> {
    used[start_idx] = true;
    let (origin, mut curr) = edges[start_idx];
    let mut chain = vec![(verts[origin], verts[curr])];
    while curr != origin {
        let (ei, next) = next_unused_neighbor(edges, used, curr)?;
        used[ei] = true;
        chain.push((verts[curr], verts[next]));
        curr = next;
    }
    (chain.len() >= 3).then_some(chain)
}

fn next_unused_neighbor(
    edges: &[(usize, usize)],
    used: &[bool],
    curr: usize,
) -> Option<(usize, usize)> {
    for (idx, &(u, v)) in edges.iter().enumerate() {
        if !used[idx] && (u == curr || v == curr) {
            return Some((idx, if u == curr { v } else { u }));
        }
    }
    None
}

fn integrate_polygon_edges(edges: &[([f64; 2], [f64; 2])]) -> Option<RegionIntegral> {
    let (signed_area, centroid, perimeter) = accumulate_first_moments(edges)?;
    let (ixx, iyy, ixy) = polygon_centroidal_moments(edges, centroid, signed_area.signum());
    Some(RegionIntegral {
        area: signed_area.abs(),
        perimeter,
        centroid,
        ixx,
        iyy,
        ixy,
    })
}

fn accumulate_first_moments(edges: &[([f64; 2], [f64; 2])]) -> Option<(f64, [f64; 2], f64)> {
    let (mut area2, mut cx6, mut cy6, mut perimeter) = (0.0, 0.0, 0.0, 0.0);
    for &(a, b) in edges {
        let cross = a[0] * b[1] - b[0] * a[1];
        area2 += cross;
        cx6 += (a[0] + b[0]) * cross;
        cy6 += (a[1] + b[1]) * cross;
        perimeter += (b[0] - a[0]).hypot(b[1] - a[1]);
    }
    let signed_area = 0.5 * area2;
    (signed_area.abs() > MIN_LOOP_AREA_CM2).then(|| {
        let c = [cx6 / (6.0 * signed_area), cy6 / (6.0 * signed_area)];
        (signed_area, c, perimeter)
    })
}

fn polygon_centroidal_moments(
    edges: &[([f64; 2], [f64; 2])],
    c: [f64; 2],
    sign: f64,
) -> (f64, f64, f64) {
    let (mut ixx, mut iyy, mut ixy) = (0.0, 0.0, 0.0);
    for &(a, b) in edges {
        let (x0, y0) = (a[0] - c[0], a[1] - c[1]);
        let (x1, y1) = (b[0] - c[0], b[1] - c[1]);
        let cross = x0 * y1 - x1 * y0;
        ixx += (y0 * y0 + y0 * y1 + y1 * y1) * cross;
        iyy += (x0 * x0 + x0 * x1 + x1 * x1) * cross;
        ixy += (x0 * y1 + 2.0 * x0 * y0 + 2.0 * x1 * y1 + x1 * y0) * cross;
    }
    (sign * ixx / 12.0, sign * iyy / 12.0, sign * ixy / 24.0)
}
