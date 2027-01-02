// SPDX-License-Identifier: GPL-2.0-only
//! Caps that close the cut surface of a section. The loops of the cut keep their holes (#4400).
use super::{SECTION_CAP_COLOR, SectionClipPlane, sub, vec_len};
use crate::ViewportTriangle;
use oblikovati_foundation::{Defect, PlanarRegion};
use std::collections::HashMap;

// tol:sew — 1e-3 cm: the largest gap between the meshes of two faces that share an edge.
const LARGEST_MESH_GAP_CM: f64 = 1.0e-3;

/// The place where a mesh edge goes through the plane. Two triangles that share an edge give the
/// same crossing, thus the loops of a closed mesh close without a tolerance.
type EdgeKey = [[u32; 3]; 2];

#[derive(Clone, Copy)]
struct Crossing {
    edge: EdgeKey,
    point: [f64; 3],
}

/// Close the cut of `triangles` by `plane`. A cut that has no closed border gives a defect.
pub(crate) fn build_cap_triangles(
    triangles: &[ViewportTriangle],
    plane: SectionClipPlane,
) -> (Vec<ViewportTriangle>, Vec<Defect>) {
    let cuts = triangles.iter().filter_map(|tri| cut_triangle(tri, plane));
    let (closed, open) = close_chains(chain_cuts(cuts.collect()));
    let mut defects: Vec<Defect> = open
        .iter()
        .filter_map(|chain| Some(open_cut(chain.first()?.point, chain.last()?.point)))
        .collect();
    let flat = |chain: Vec<Crossing>| chain.iter().map(|at| plane.project_2d(at.point)).collect();
    let (regions, alone) = PlanarRegion::from_loops(closed.into_iter().map(flat).collect());
    defects.extend(alone.iter().map(|hole| hole_alone(hole, plane)));
    let caps = triangulate_regions(&regions, plane, &mut defects);
    (caps, defects)
}

fn triangulate_regions(
    regions: &[PlanarRegion],
    plane: SectionClipPlane,
    defects: &mut Vec<Defect>,
) -> Vec<ViewportTriangle> {
    let mut caps = Vec::new();
    for region in regions {
        match region.triangles() {
            Ok(found) => caps.extend(lift(region, &found, plane)),
            Err(cause) => defects.push(cap_defect(cause.to_string(), "a border that is simple")),
        }
    }
    caps
}

fn cap_defect(offending: String, expected: &str) -> Defect {
    Defect::new("section.cap", "section cap", offending, expected)
}

fn open_cut(from: [f64; 3], to: [f64; 3]) -> Defect {
    let found = format!("the cut from {from:.3?} to {to:.3?} is open");
    cap_defect(found, "a solid body: a surface body has no cap")
}

fn hole_alone(hole: &[[f64; 2]], plane: SectionClipPlane) -> Defect {
    let at = hole.first().map(|point| plane.lift_3d(*point));
    let found = format!("the hole at {at:.3?} has no border around it");
    cap_defect(found, "a solid body with its faces outward")
}

fn lift(
    region: &PlanarRegion,
    triangles: &[[usize; 3]],
    plane: SectionClipPlane,
) -> Vec<ViewportTriangle> {
    let points: Vec<[f32; 3]> = region
        .points()
        .into_iter()
        .map(|point| plane.lift_3d(point).map(|v| v as f32))
        .collect();
    let normal = plane.normal.map(|v| v as f32);
    let cap = |triangle: &[usize; 3]| ViewportTriangle {
        positions: triangle.map(|at| points[at]),
        normals: Some([normal; 3]),
        color: SECTION_CAP_COLOR,
        face_index: None,
    };
    triangles.iter().map(cap).collect()
}

/// The directed line where a triangle goes through the plane; the material is on its left.
fn cut_triangle(tri: &ViewportTriangle, plane: SectionClipPlane) -> Option<[Crossing; 2]> {
    let kept = tri
        .positions
        .map(|p| plane.signed_dist(p.map(f64::from)) <= 0.0);
    // Seen from outside, the border of the triangle enters the kept side first.
    let step = |from_kept: bool| {
        let edge = (0..3).find(|i| kept[*i] == from_kept && kept[(i + 1) % 3] != from_kept)?;
        let ends = [tri.positions[edge], tri.positions[(edge + 1) % 3]];
        Some(cross_edge(ends, plane))
    };
    Some([step(false)?, step(true)?])
}

fn cross_edge(ends: [[f32; 3]; 2], plane: SectionClipPlane) -> Crossing {
    // Negative zero is equal to zero but has other bits.
    let mut ends = ends.map(|p| p.map(|v| v + 0.0));
    let bits = |p: [f32; 3]| p.map(f32::to_bits);
    // One order of the ends gives the same rounding for the two triangles of the edge.
    if bits(ends[1]) < bits(ends[0]) {
        ends.swap(0, 1);
    }
    let [a, b] = ends.map(|p| p.map(f64::from));
    let [da, db] = [a, b].map(|p| plane.signed_dist(p));
    let at = da / (da - db);
    Crossing {
        edge: ends.map(bits),
        point: std::array::from_fn(|k| a[k] + (b[k] - a[k]) * at),
    }
}

/// Follow the cuts from edge to edge. A chain that comes back ends with its first crossing.
fn chain_cuts(cuts: Vec<[Crossing; 2]>) -> Vec<Vec<Crossing>> {
    let (mut from, arrivals) = index_cuts(&cuts);
    // An open chain must start at its first cut, thus those cuts come before the others.
    let is_first = |cut: &[Crossing; 2]| {
        from[&cut[0].edge].len() > arrivals.get(&cut[0].edge).copied().unwrap_or(0)
    };
    let (first, others): (Vec<&[Crossing; 2]>, Vec<_>) = cuts.iter().partition(|cut| is_first(cut));
    first
        .into_iter()
        .chain(others)
        .filter_map(|start| trace_chain(start[0], &cuts, &mut from))
        .collect()
}

fn index_cuts(cuts: &[[Crossing; 2]]) -> (HashMap<EdgeKey, Vec<usize>>, HashMap<EdgeKey, usize>) {
    let mut from: HashMap<EdgeKey, Vec<usize>> = HashMap::new();
    let mut arrivals: HashMap<EdgeKey, usize> = HashMap::new();
    for (at, [start, end]) in cuts.iter().enumerate() {
        from.entry(start.edge).or_default().push(at);
        *arrivals.entry(end.edge).or_default() += 1;
    }
    (from, arrivals)
}

fn trace_chain(
    start: Crossing,
    cuts: &[[Crossing; 2]],
    from: &mut HashMap<EdgeKey, Vec<usize>>,
) -> Option<Vec<Crossing>> {
    let mut chain = vec![start];
    while let Some(at) = next_cut(&chain, from) {
        chain.push(cuts[at][1]);
    }
    (chain.len() > 1).then_some(chain)
}

fn next_cut(chain: &[Crossing], from: &mut HashMap<EdgeKey, Vec<usize>>) -> Option<usize> {
    let end = chain.last()?;
    let is_back = chain.len() > 1 && end.edge == chain[0].edge;
    let starts = from.get_mut(&end.edge).filter(|_| !is_back)?;
    starts.pop()
}

/// Close each chain, and join the chains whose ends are apart only by the gap of two face meshes.
fn close_chains(mut chains: Vec<Vec<Crossing>>) -> (Vec<Vec<Crossing>>, Vec<Vec<Crossing>>) {
    let (mut closed, mut open) = (Vec::new(), Vec::new());
    while let Some(mut chain) = chains.pop() {
        while let Some(next) = nearest_start(&chain, &chains) {
            chain.extend(chains.swap_remove(next));
        }
        let gap = chain_gap(&chain, &chain);
        let list = if gap <= LARGEST_MESH_GAP_CM {
            &mut closed
        } else {
            &mut open
        };
        list.push(chain);
    }
    (closed, open)
}

fn nearest_start(chain: &[Crossing], others: &[Vec<Crossing>]) -> Option<usize> {
    let own = chain_gap(chain, chain);
    let gap = |at: &usize| chain_gap(chain, &others[*at]);
    let near = (0..others.len()).min_by(|a, b| gap(a).total_cmp(&gap(b)))?;
    (gap(&near) < own && gap(&near) <= LARGEST_MESH_GAP_CM).then_some(near)
}

/// The distance from the end of `chain` to the start of `next`.
fn chain_gap(chain: &[Crossing], next: &[Crossing]) -> f64 {
    match (chain.last(), next.first()) {
        (Some(end), Some(start)) => vec_len(sub(end.point, start.point)),
        _ => f64::INFINITY,
    }
}
