// SPDX-License-Identifier: GPL-2.0-only
//! Path (`sketch3d.paths`), planar profile (`sketch3d.profiles`), and region-property
//! (`sketch3d.regionProperties`) queries for 3D sketches.

use super::*;
use crate::tolerances::{DIRECTION_TOL, SINGULARITY_TOL};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn paths(sketches: &DocumentSketches, request: Sketch3DArgs) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?;
    let chains = extract_chains(sketch);
    let out = chains
        .iter()
        .enumerate()
        .map(|(i, &(closed, pts))| {
            Ok(Path3DInfo {
                index: wire_count(i)?,
                closed,
                points: wire_count(pts)?,
            })
        })
        .collect::<Result<Vec<_>, Error>>()?;
    encode_reply(&ListPaths3DResult { paths: Some(out) })
}

pub(super) fn profiles(
    sketches: &DocumentSketches,
    request: Sketch3DArgs,
) -> Result<Vec<u8>, Error> {
    let sketch = spatial_at(sketches, request.sketch_index)?;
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
    encode_reply(&ListProfiles3DResult {
        profiles: Some(out),
    })
}

pub(super) fn region_properties(
    sketches: &DocumentSketches,
    request: RegionPropertiesArgs,
) -> Result<Vec<u8>, Error> {
    let accuracy = parse_accuracy(&request.accuracy)?;
    let sketch = spatial_at(sketches, request.sketch_index)?;
    let loops = extract_planar_2d_rings(sketch);
    let ring = usize::try_from(request.profile_index)
        .ok()
        .and_then(|i| loops.get(i))
        .ok_or_else(|| {
            Error(format!(
                "profile index {} out of range (3D sketch has {} profiles)",
                request.profile_index,
                loops.len()
            ))
        })?;
    encode_reply(&compute_polygon_region_properties(ring, accuracy)?)
}

fn parse_accuracy(raw: &str) -> Result<&'static str, Error> {
    match raw {
        "" | "high" => Ok("high"),
        "low" => Ok("low"),
        "medium" => Ok("medium"),
        "veryHigh" => Ok("veryHigh"),
        other => Err(Error(format!(
            "unknown accuracy {other:?} (want low|medium|high|veryHigh)"
        ))),
    }
}

fn line_adjacency(sketch: &SpatialSketch) -> BTreeMap<SketchEntityId, Vec<SketchEntityId>> {
    let mut adj: BTreeMap<SketchEntityId, Vec<SketchEntityId>> = BTreeMap::new();
    for line in sketch.lines().iter().filter(|l| !l.construction) {
        adj.entry(line.endpoints[0])
            .or_default()
            .push(line.endpoints[1]);
        adj.entry(line.endpoints[1])
            .or_default()
            .push(line.endpoints[0]);
    }
    adj
}

fn line_arc_adjacency(sketch: &SpatialSketch) -> BTreeMap<SketchEntityId, Vec<SketchEntityId>> {
    let mut adj = line_adjacency(sketch);
    for arc in sketch.arcs().iter().filter(|a| !a.construction) {
        adj.entry(arc.start).or_default().push(arc.end);
        adj.entry(arc.end).or_default().push(arc.start);
    }
    adj
}

fn extract_chains(sketch: &SpatialSketch) -> Vec<(bool, usize)> {
    let adj = line_arc_adjacency(sketch);
    let mut visited = BTreeSet::new();
    let mut chains = Vec::new();
    for &node in adj.keys() {
        if visited.contains(&node) {
            continue;
        }
        let comp = collect_component(node, &adj, &mut visited);
        let closed = comp.len() >= 3
            && comp
                .iter()
                .all(|n| adj.get(n).is_some_and(|nbrs| nbrs.len() == 2));
        chains.push((closed, comp.len()));
    }
    for circle in sketch.circles().iter().filter(|c| !c.construction) {
        let _ = circle.id;
        chains.push((true, 1));
    }
    chains
}

fn collect_component(
    start: SketchEntityId,
    adj: &BTreeMap<SketchEntityId, Vec<SketchEntityId>>,
    visited: &mut BTreeSet<SketchEntityId>,
) -> Vec<SketchEntityId> {
    let mut stack = vec![start];
    let mut comp = Vec::new();
    while let Some(curr) = stack.pop() {
        if !visited.insert(curr) {
            continue;
        }
        comp.push(curr);
        if let Some(nbrs) = adj.get(&curr) {
            stack.extend(nbrs.iter().copied());
        }
    }
    comp
}

fn extract_planar_loops(sketch: &SpatialSketch) -> Vec<(f64, [f64; 3], usize)> {
    let adj = line_adjacency(sketch);
    let mut visited = BTreeSet::new();
    let mut loops = Vec::new();
    for &start in adj.keys() {
        if visited.contains(&start) {
            continue;
        }
        if let Some(loop_info) = trace_planar_loop(sketch, start, &adj, &mut visited) {
            loops.push(loop_info);
        }
    }
    for circle in sketch.circles().iter().filter(|c| !c.construction) {
        let area = std::f64::consts::PI * circle.radius * circle.radius;
        loops.push((area, circle.normal, 1));
    }
    loops
}

fn trace_planar_loop(
    sketch: &SpatialSketch,
    start: SketchEntityId,
    adj: &BTreeMap<SketchEntityId, Vec<SketchEntityId>>,
    visited: &mut BTreeSet<SketchEntityId>,
) -> Option<(f64, [f64; 3], usize)> {
    let order = walk_closed_cycle(start, adj, visited)?;
    let pts: Vec<[f64; 3]> = order
        .iter()
        .filter_map(|id| sketch.point(*id).map(|p| p.position))
        .collect();
    if pts.len() != order.len() {
        return None;
    }
    let area_vec = polygon_area_vector(&pts);
    let mag = (area_vec[0].powi(2) + area_vec[1].powi(2) + area_vec[2].powi(2)).sqrt();
    if mag <= DIRECTION_TOL {
        return None;
    }
    Some((
        mag * 0.5,
        [area_vec[0] / mag, area_vec[1] / mag, area_vec[2] / mag],
        pts.len(),
    ))
}

fn walk_closed_cycle(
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

fn polygon_area_vector(pts: &[[f64; 3]]) -> [f64; 3] {
    let p0 = pts[0];
    let mut acc = [0.0; 3];
    for i in 1..pts.len().saturating_sub(1) {
        let a = [pts[i][0] - p0[0], pts[i][1] - p0[1], pts[i][2] - p0[2]];
        let b = [
            pts[i + 1][0] - p0[0],
            pts[i + 1][1] - p0[1],
            pts[i + 1][2] - p0[2],
        ];
        acc[0] += a[1] * b[2] - a[2] * b[1];
        acc[1] += a[2] * b[0] - a[0] * b[2];
        acc[2] += a[0] * b[1] - a[1] * b[0];
    }
    acc
}

fn extract_planar_2d_rings(sketch: &SpatialSketch) -> Vec<Vec<[f64; 2]>> {
    let adj = line_adjacency(sketch);
    let mut visited = BTreeSet::new();
    let mut rings = Vec::new();
    for &start in adj.keys() {
        if visited.contains(&start) {
            continue;
        }
        let Some(order) = walk_closed_cycle(start, &adj, &mut visited) else {
            continue;
        };
        let pts: Vec<[f64; 3]> = order
            .iter()
            .filter_map(|id| sketch.point(*id).map(|p| p.position))
            .collect();
        if let Some(ring2) = project_ring_to_2d(&pts) {
            rings.push(ring2);
        }
    }
    rings
}

fn ring_plane_basis(ring3: &[[f64; 3]]) -> Option<([f64; 3], [f64; 3], [f64; 3])> {
    if ring3.len() < 3 {
        return None;
    }
    let o = ring3[0];
    let e1 = [ring3[1][0] - o[0], ring3[1][1] - o[1], ring3[1][2] - o[2]];
    let len = (e1[0] * e1[0] + e1[1] * e1[1] + e1[2] * e1[2]).sqrt();
    let area_vec = polygon_area_vector(ring3);
    let amag = (area_vec[0].powi(2) + area_vec[1].powi(2) + area_vec[2].powi(2)).sqrt();
    if len <= DIRECTION_TOL || amag <= DIRECTION_TOL {
        return None;
    }
    let u = [e1[0] / len, e1[1] / len, e1[2] / len];
    let n = [area_vec[0] / amag, area_vec[1] / amag, area_vec[2] / amag];
    let v = [
        n[1] * u[2] - n[2] * u[1],
        n[2] * u[0] - n[0] * u[2],
        n[0] * u[1] - n[1] * u[0],
    ];
    Some((o, u, v))
}

fn project_ring_to_2d(ring3: &[[f64; 3]]) -> Option<Vec<[f64; 2]>> {
    let (origin, u, v) = ring_plane_basis(ring3)?;
    Some(
        ring3
            .iter()
            .map(|p| {
                let d = [p[0] - origin[0], p[1] - origin[1], p[2] - origin[2]];
                [
                    d[0] * u[0] + d[1] * u[1] + d[2] * u[2],
                    d[0] * v[0] + d[1] * v[1] + d[2] * v[2],
                ]
            })
            .collect(),
    )
}

fn require_polygon_ring(ring: &[[f64; 2]]) -> Result<(), Error> {
    if ring.len() >= 3 {
        return Ok(());
    }
    Err(Error(format!(
        "region properties: profile has {} vertices (expected >= 3)",
        ring.len()
    )))
}

fn compute_polygon_region_properties(
    ring: &[[f64; 2]],
    accuracy: &str,
) -> Result<RegionPropertiesResult, Error> {
    require_polygon_ring(ring)?;
    let (sa2, perim, cx_a, cy_a, ixx0, iyy0, ixy0) = integrate_polygon(ring);
    let area = 0.5 * sa2.abs();
    if area <= SINGULARITY_TOL {
        return Err(Error(format!(
            "region properties: profile area {area} is degenerate (expected > {SINGULARITY_TOL})"
        )));
    }
    Ok(build_region_result(
        sa2,
        area,
        perim,
        (cx_a, cy_a),
        (ixx0, iyy0, ixy0),
        accuracy,
    ))
}

fn build_region_result(
    sa2: f64,
    area: f64,
    perimeter: f64,
    (cx_a, cy_a): (f64, f64),
    (ixx0, iyy0, ixy0): (f64, f64, f64),
    accuracy: &str,
) -> RegionPropertiesResult {
    let sign = if sa2 >= 0.0 { 1.0 } else { -1.0 };
    let (cx, cy) = (cx_a / (3.0 * sa2), cy_a / (3.0 * sa2));
    let ixx = (sign * ixx0 / 12.0) - area * cy * cy;
    let iyy = (sign * iyy0 / 12.0) - area * cx * cx;
    let ixy = (sign * ixy0 / 24.0) - area * cx * cy;
    let (i1, i2, theta) = principal_inertia(ixx, iyy, ixy);
    let (ct, st) = (theta.cos(), theta.sin());
    RegionPropertiesResult {
        area,
        perimeter,
        centroid: Some(vec![cx, cy]),
        moments_of_inertia: Some(vec![ixx, iyy, ixy]),
        principal_moments: Some(vec![i1, i2]),
        rotation_angle: theta,
        principal_axes: Some(vec![Some(vec![ct, st]), Some(vec![-st, ct])]),
        accuracy: accuracy.into(),
    }
}

fn integrate_polygon(ring: &[[f64; 2]]) -> (f64, f64, f64, f64, f64, f64, f64) {
    let (mut sa2, mut perim, mut cxa, mut cya, mut ixx, mut iyy, mut ixy) =
        (0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
    let n = ring.len();
    for i in 0..n {
        let ([x0, y0], [x1, y1]) = (ring[i], ring[(i + 1) % n]);
        let cross = x0 * y1 - x1 * y0;
        sa2 += cross;
        perim += (x1 - x0).hypot(y1 - y0);
        cxa += (x0 + x1) * cross;
        cya += (y0 + y1) * cross;
        ixx += (y0 * y0 + y0 * y1 + y1 * y1) * cross;
        iyy += (x0 * x0 + x0 * x1 + x1 * x1) * cross;
        ixy += (x0 * y1 + 2.0 * x0 * y0 + 2.0 * x1 * y1 + x1 * y0) * cross;
    }
    (sa2, perim, cxa, cya, ixx, iyy, ixy)
}

fn principal_inertia(ixx: f64, iyy: f64, ixy: f64) -> (f64, f64, f64) {
    let avg = 0.5 * (ixx + iyy);
    let radius = (0.5 * (ixx - iyy)).hypot(ixy);
    let theta = 0.5 * (-2.0 * ixy).atan2(ixx - iyy);
    (avg + radius, (avg - radius).max(0.0), theta)
}
