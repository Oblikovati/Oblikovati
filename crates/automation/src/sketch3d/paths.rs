// SPDX-License-Identifier: GPL-2.0-only
//! Path (`sketch3d.paths`) and planar profile (`sketch3d.profiles`) queries for 3D sketches.

use super::*;
use oblikovati_model::{sketch::SketchEntityId, spatial_sketch::SpatialSketch};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn paths<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = active_spatial_sketch(files, request.sketch_index)?;
    let chains = extract_chains(sketch);
    let out = chains
        .iter()
        .enumerate()
        .map(|(i, (closed, pts))| {
            Ok(Path3DInfo {
                index: wire_count(i)?,
                closed: *closed,
                points: wire_count(*pts)?,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    encode(&ListPaths3DResult { paths: Some(out) })
}

pub(super) fn profiles<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = active_spatial_sketch(files, request.sketch_index)?;
    let loops = extract_planar_loops(sketch);
    let out = loops
        .into_iter()
        .enumerate()
        .map(|(i, (area, normal, verts))| {
            Ok(Profile3DInfo {
                index: wire_count(i)?,
                area,
                normal: Some(normal.to_vec()),
                vertices: wire_count(verts)?,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    encode(&ListProfiles3DResult {
        profiles: Some(out),
    })
}

fn build_line_adjacency(sketch: &SpatialSketch) -> BTreeMap<SketchEntityId, Vec<SketchEntityId>> {
    let mut adj: BTreeMap<SketchEntityId, Vec<SketchEntityId>> = BTreeMap::new();
    for line in sketch.lines() {
        if !line.construction {
            adj.entry(line.endpoints[0])
                .or_default()
                .push(line.endpoints[1]);
            adj.entry(line.endpoints[1])
                .or_default()
                .push(line.endpoints[0]);
        }
    }
    adj
}

fn extract_chains(sketch: &SpatialSketch) -> Vec<(bool, usize)> {
    let adj = build_chain_adjacency(sketch);
    let mut visited = BTreeSet::new();
    let mut chains = Vec::new();
    for &node in adj.keys() {
        if visited.contains(&node) {
            continue;
        }
        let component = walk_component(node, &adj, &mut visited);
        let closed = component.len() >= 3
            && component
                .iter()
                .all(|n| adj.get(n).is_some_and(|nbrs| nbrs.len() == 2));
        chains.push((closed, component.len()));
    }
    chains
}

fn build_chain_adjacency(sketch: &SpatialSketch) -> BTreeMap<SketchEntityId, Vec<SketchEntityId>> {
    let mut adj = build_line_adjacency(sketch);
    for arc in sketch.arcs() {
        if !arc.construction {
            adj.entry(arc.start).or_default().push(arc.end);
            adj.entry(arc.end).or_default().push(arc.start);
        }
    }
    adj
}

fn walk_component(
    start: SketchEntityId,
    adj: &BTreeMap<SketchEntityId, Vec<SketchEntityId>>,
    visited: &mut BTreeSet<SketchEntityId>,
) -> Vec<SketchEntityId> {
    let mut stack = vec![start];
    let mut component = Vec::new();
    while let Some(curr) = stack.pop() {
        if !visited.insert(curr) {
            continue;
        }
        component.push(curr);
        if let Some(neighbors) = adj.get(&curr) {
            stack.extend(neighbors.iter().copied());
        }
    }
    component
}

fn extract_planar_loops(sketch: &SpatialSketch) -> Vec<(f64, [f64; 3], usize)> {
    let adj = build_line_adjacency(sketch);
    let mut visited = BTreeSet::new();
    let mut loops = Vec::new();
    for &start in adj.keys() {
        if visited.contains(&start) {
            continue;
        }
        let Some(order) = trace_closed_loop(start, &adj, &mut visited) else {
            continue;
        };
        if let Some(info) = loop_area_and_normal(sketch, &order) {
            loops.push(info);
        }
    }
    loops
}

fn trace_closed_loop(
    start: SketchEntityId,
    adj: &BTreeMap<SketchEntityId, Vec<SketchEntityId>>,
    visited: &mut BTreeSet<SketchEntityId>,
) -> Option<Vec<SketchEntityId>> {
    let mut order = Vec::new();
    let mut curr = start;
    let mut prev = None;
    while visited.insert(curr) {
        order.push(curr);
        let nbrs = adj.get(&curr).filter(|n| n.len() == 2)?;
        let next = if Some(nbrs[0]) == prev {
            nbrs[1]
        } else {
            nbrs[0]
        };
        prev = Some(curr);
        curr = next;
        if curr == start {
            return (order.len() >= 3).then_some(order);
        }
    }
    None
}

fn loop_area_and_normal(
    sketch: &SpatialSketch,
    order: &[SketchEntityId],
) -> Option<(f64, [f64; 3], usize)> {
    let pts: Vec<[f64; 3]> = order
        .iter()
        .filter_map(|id| sketch.point(*id).map(|p| p.position))
        .collect();
    if pts.len() != order.len() {
        return None;
    }
    let area_vec = polygon_double_area_vec(&pts);
    let mag = (area_vec[0].powi(2) + area_vec[1].powi(2) + area_vec[2].powi(2)).sqrt();
    const MIN_LOOP_AREA_MAG: f64 = 1e-9; // tol:geom non-degenerate 3D loop area magnitude
    (mag > MIN_LOOP_AREA_MAG).then(|| {
        let normal = [area_vec[0] / mag, area_vec[1] / mag, area_vec[2] / mag];
        (mag * 0.5, normal, pts.len())
    })
}

fn polygon_double_area_vec(pts: &[[f64; 3]]) -> [f64; 3] {
    let p0 = pts[0];
    let mut area_vec = [0.0; 3];
    for i in 1..pts.len() - 1 {
        let a = [pts[i][0] - p0[0], pts[i][1] - p0[1], pts[i][2] - p0[2]];
        let b = [
            pts[i + 1][0] - p0[0],
            pts[i + 1][1] - p0[1],
            pts[i + 1][2] - p0[2],
        ];
        area_vec[0] += a[1] * b[2] - a[2] * b[1];
        area_vec[1] += a[2] * b[0] - a[0] * b[2];
        area_vec[2] += a[0] * b[1] - a[1] * b[0];
    }
    area_vec
}
