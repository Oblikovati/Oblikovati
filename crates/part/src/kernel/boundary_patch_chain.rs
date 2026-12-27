// SPDX-License-Identifier: GPL-2.0-only
//! Sketch loop chaining and interior-diagonal detection for Surface Boundary Patch (#3918).
use crate::sketch::{Sketch2D, SketchEntityId};
use std::collections::{BTreeMap, BTreeSet};

const POINT_TOL: f64 = 1e-5;

#[derive(Clone, Copy)]
struct SketchSegment2D {
    id: SketchEntityId,
    start: [f64; 2],
    end: [f64; 2],
}

/// Detect whether `candidate` is an interior diagonal/chord strictly crossing inside
/// a closed boundary loop formed by other non-construction curves in `geometry`.
/// Example: `is_interior_diagonal_curve(sketch.geometry(), line_id)`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn is_interior_diagonal_curve(geometry: &Sketch2D, candidate: SketchEntityId) -> bool {
    let Some(mid) = non_construction_line_midpoint(geometry, candidate) else {
        return false;
    };
    let others: Vec<_> = non_construction_segments(geometry)
        .into_iter()
        .filter(|seg| seg.id != candidate)
        .collect();
    others.len() >= 3
        && collect_closed_loops(&others)
            .iter()
            .any(|poly| point_strictly_inside_polygon(mid, poly))
}

fn non_construction_line_midpoint(geometry: &Sketch2D, id: SketchEntityId) -> Option<[f64; 2]> {
    let line = geometry.lines().iter().find(|l| l.id == id)?;
    if matches!(geometry.is_construction(id), Ok(true)) {
        return None;
    }
    let (p0, p1) = (
        geometry.point(line.endpoints[0]).ok()?,
        geometry.point(line.endpoints[1]).ok()?,
    );
    Some([
        0.5 * (p0.position[0] + p1.position[0]),
        0.5 * (p0.position[1] + p1.position[1]),
    ])
}

/// Walk connected non-construction boundary curves starting at `seed` when
/// Automatic Edge Chain is enabled, skipping interior diagonal chords.
/// Example: `chain_sketch_boundary_loop(sketch.geometry(), clicked_curve)`.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub fn chain_sketch_boundary_loop(
    geometry: &Sketch2D,
    seed: SketchEntityId,
) -> Vec<SketchEntityId> {
    if matches!(geometry.is_construction(seed), Ok(true))
        || is_interior_diagonal_curve(geometry, seed)
    {
        return Vec::new();
    }
    if is_closed_conic(geometry, seed) {
        return vec![seed];
    }
    let segments: Vec<_> = non_construction_segments(geometry)
        .into_iter()
        .filter(|seg| !is_interior_diagonal_curve(geometry, seg.id))
        .collect();
    let Some(idx) = segments.iter().position(|seg| seg.id == seed) else {
        return Vec::new();
    };
    find_closed_loop_from(&segments, idx).unwrap_or_else(|| collect_open_chain(&segments, idx))
}

fn is_closed_conic(geometry: &Sketch2D, id: SketchEntityId) -> bool {
    geometry.circles().iter().any(|c| c.id == id)
        || geometry.ellipses().iter().any(|e| e.id() == id)
}

fn non_construction_segments(geometry: &Sketch2D) -> Vec<SketchSegment2D> {
    let mut segments = Vec::new();
    for line in geometry.lines() {
        push_if_regular(
            geometry,
            line.id,
            line.endpoints[0],
            line.endpoints[1],
            &mut segments,
        );
    }
    for arc in geometry.arcs() {
        push_if_regular(geometry, arc.id, arc.start, arc.end, &mut segments);
    }
    segments
}

fn push_if_regular(
    geometry: &Sketch2D,
    id: SketchEntityId,
    start_id: SketchEntityId,
    end_id: SketchEntityId,
    out: &mut Vec<SketchSegment2D>,
) {
    if matches!(geometry.is_construction(id), Ok(true)) {
        return;
    }
    if let (Ok(p0), Ok(p1)) = (geometry.point(start_id), geometry.point(end_id)) {
        out.push(SketchSegment2D {
            id,
            start: p0.position,
            end: p1.position,
        });
    }
}

fn find_closed_loop_from(
    segments: &[SketchSegment2D],
    seed_idx: usize,
) -> Option<Vec<SketchEntityId>> {
    let seed = segments[seed_idx];
    let mut visited = vec![false; segments.len()];
    visited[seed_idx] = true;
    let mut path = vec![seed.id];
    dfs_loop(segments, seed.start, seed.end, &mut visited, &mut path).then_some(path)
}

fn dfs_loop(
    segments: &[SketchSegment2D],
    target: [f64; 2],
    current: [f64; 2],
    visited: &mut [bool],
    path: &mut Vec<SketchEntityId>,
) -> bool {
    if path.len() >= 3 && dist2(current, target) <= POINT_TOL {
        return true;
    }
    for (idx, seg) in segments.iter().enumerate() {
        if visited[idx] {
            continue;
        }
        let next = if dist2(current, seg.start) <= POINT_TOL {
            seg.end
        } else if dist2(current, seg.end) <= POINT_TOL {
            seg.start
        } else {
            continue;
        };
        visited[idx] = true;
        path.push(seg.id);
        if dfs_loop(segments, target, next, visited, path) {
            return true;
        }
        path.pop();
        visited[idx] = false;
    }
    false
}

fn collect_open_chain(segments: &[SketchSegment2D], seed_idx: usize) -> Vec<SketchEntityId> {
    let mut used = BTreeSet::from([seed_idx]);
    let mut chain = vec![segments[seed_idx]];
    while extend_open_chain_once(segments, &mut used, &mut chain) {}
    chain.into_iter().map(|s| s.id).collect()
}

fn extend_open_chain_once(
    segments: &[SketchSegment2D],
    used: &mut BTreeSet<usize>,
    chain: &mut Vec<SketchSegment2D>,
) -> bool {
    let (head, tail) = (chain[0].start, chain[chain.len() - 1].end);
    for (idx, &seg) in segments.iter().enumerate() {
        if used.contains(&idx) {
            continue;
        }
        if attach_segment(chain, head, tail, seg) {
            used.insert(idx);
            return true;
        }
    }
    false
}

fn attach_segment(
    chain: &mut Vec<SketchSegment2D>,
    head: [f64; 2],
    tail: [f64; 2],
    seg: SketchSegment2D,
) -> bool {
    let rev = SketchSegment2D {
        id: seg.id,
        start: seg.end,
        end: seg.start,
    };
    if dist2(tail, seg.start) <= POINT_TOL {
        chain.push(seg);
    } else if dist2(tail, seg.end) <= POINT_TOL {
        chain.push(rev);
    } else if dist2(head, seg.end) <= POINT_TOL {
        chain.insert(0, seg);
    } else if dist2(head, seg.start) <= POINT_TOL {
        chain.insert(0, rev);
    } else {
        return false;
    }
    true
}

fn collect_closed_loops(segments: &[SketchSegment2D]) -> Vec<Vec<[f64; 2]>> {
    let mut loops = Vec::new();
    let mut seen_sets: BTreeSet<Vec<u64>> = BTreeSet::new();
    for start_idx in 0..segments.len() {
        for (key, poly) in loops_starting_at(segments, start_idx) {
            if seen_sets.insert(key) {
                loops.push(poly);
            }
        }
    }
    loops
}

fn loops_starting_at(
    segments: &[SketchSegment2D],
    start_idx: usize,
) -> BTreeMap<Vec<u64>, Vec<[f64; 2]>> {
    let seed = segments[start_idx];
    let mut visited = vec![false; segments.len()];
    visited[start_idx] = true;
    let mut pts = vec![seed.start, seed.end];
    let mut ids = vec![seed.id.0];
    let mut found = BTreeMap::new();
    dfs_all_loops(
        segments,
        seed.start,
        seed.end,
        &mut visited,
        &mut pts,
        &mut ids,
        &mut found,
    );
    found
}

fn dfs_all_loops(
    segments: &[SketchSegment2D],
    target: [f64; 2],
    current: [f64; 2],
    visited: &mut [bool],
    pts: &mut Vec<[f64; 2]>,
    ids: &mut Vec<u64>,
    out: &mut BTreeMap<Vec<u64>, Vec<[f64; 2]>>,
) {
    if ids.len() >= 3 && dist2(current, target) <= POINT_TOL {
        let mut key = ids.clone();
        key.sort_unstable();
        out.entry(key)
            .or_insert_with(|| pts[..pts.len() - 1].to_vec());
        return;
    }
    if ids.len() >= 16 {
        return;
    }
    for (idx, seg) in segments.iter().enumerate() {
        if let Some(next) = (!visited[idx])
            .then(|| next_endpoint(current, *seg))
            .flatten()
        {
            visited[idx] = true;
            pts.push(next);
            ids.push(seg.id.0);
            dfs_all_loops(segments, target, next, visited, pts, ids, out);
            ids.pop();
            pts.pop();
            visited[idx] = false;
        }
    }
}

fn next_endpoint(current: [f64; 2], seg: SketchSegment2D) -> Option<[f64; 2]> {
    if dist2(current, seg.start) <= POINT_TOL {
        Some(seg.end)
    } else if dist2(current, seg.end) <= POINT_TOL {
        Some(seg.start)
    } else {
        None
    }
}

fn point_strictly_inside_polygon(pt: [f64; 2], poly: &[[f64; 2]]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let mut inside = false;
    for i in 0..poly.len() {
        let a = poly[i];
        let b = poly[(i + 1) % poly.len()];
        if point_to_segment_dist2(pt, a, b) <= POINT_TOL {
            return false;
        }
        let crosses = (a[1] > pt[1]) != (b[1] > pt[1]);
        if crosses {
            let x_int = a[0] + (pt[1] - a[1]) * (b[0] - a[0]) / (b[1] - a[1]);
            if pt[0] < x_int {
                inside = !inside;
            }
        }
    }
    inside
}

fn point_to_segment_dist2(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len_sq = dx * dx + dy * dy;
    if len_sq <= crate::tolerances::SQUARED_LENGTH_TOL {
        return dist2(p, a);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len_sq).clamp(0.0, 1.0);
    dist2(p, [a[0] + t * dx, a[1] + t * dy])
}

fn dist2(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}
