// SPDX-License-Identifier: GPL-2.0-only
//! Deterministic open-chain discovery from sketch curves for thin features (#4361).
use super::incidence::CoincidentPoints;
use crate::{
    feature::sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
    sketch::{OwnedSketchGeometry, Sketch2D, SketchEntityId},
};
use std::collections::{BTreeMap, BTreeSet};

struct OpenEdge {
    curve: SketchEntityId,
    start: SketchEntityId,
    end: SketchEntityId,
}

/// Discover deterministic open curve chains from non-construction sketch entities.
///
/// # Example
/// ```
/// use oblikovati_part::legacy::kernel::sketch_prism::discover_open_sketch_chains;
/// use oblikovati_sketch::Sketch2D;
/// let sketch = Sketch2D::default();
/// assert!(discover_open_sketch_chains(&sketch, None).is_empty());
/// ```
pub fn discover_open_sketch_chains(
    sketch: &Sketch2D,
    exclude: Option<SketchEntityId>,
) -> Vec<SketchPrismSelection> {
    let edges = collect_open_edges(sketch, exclude);
    let adjacency = build_adjacency(&edges);
    let mut visited = BTreeSet::new();
    let mut chains = Vec::new();
    for (&vertex, incident) in &adjacency {
        if incident.len() != 1 {
            continue;
        }
        if let Some(chain) = trace_chain(vertex, &edges, &adjacency, &mut visited) {
            chains.push(SketchPrismSelection {
                outer: chain,
                holes: Vec::new(),
            });
        }
    }
    chains
}

fn collect_open_edges(sketch: &Sketch2D, exclude: Option<SketchEntityId>) -> Vec<OpenEdge> {
    let coincidence = CoincidentPoints::new(sketch);
    let index = sketch.read_index();
    let mut clusters: Vec<(SketchEntityId, [f64; 2])> = Vec::new();
    index
        .entity_ids()
        .iter()
        .copied()
        .filter(|&id| Some(id) != exclude && !index.is_construction(id).unwrap_or(true))
        .filter_map(|id| {
            open_edge_for_entity(id, index.entity(id).ok()?, &coincidence, &mut clusters)
        })
        .collect()
}

fn open_edge_for_entity(
    id: SketchEntityId,
    geometry: OwnedSketchGeometry<'_>,
    coincidence: &CoincidentPoints,
    clusters: &mut Vec<(SketchEntityId, [f64; 2])>,
) -> Option<OpenEdge> {
    let (a, b) = curve_endpoints(geometry)?;
    let (va, vb) = (coincidence.vertex(a).ok()?, coincidence.vertex(b).ok()?);
    Some(OpenEdge {
        curve: id,
        start: canonical_vertex(va.id, va.position, clusters),
        end: canonical_vertex(vb.id, vb.position, clusters),
    })
}

fn canonical_vertex(
    id: SketchEntityId,
    pos: [f64; 2],
    clusters: &mut Vec<(SketchEntityId, [f64; 2])>,
) -> SketchEntityId {
    let tol = crate::tolerances::CONFUSION_TOL;
    for &(canon, cpos) in clusters.iter() {
        if canon == id || (pos[0] - cpos[0]).hypot(pos[1] - cpos[1]) <= tol {
            return canon;
        }
    }
    clusters.push((id, pos));
    id
}

fn curve_endpoints(geometry: OwnedSketchGeometry<'_>) -> Option<(SketchEntityId, SketchEntityId)> {
    match geometry {
        OwnedSketchGeometry::Line(line) => Some((line.endpoints[0], line.endpoints[1])),
        OwnedSketchGeometry::Arc(arc) => Some((arc.start, arc.end)),
        OwnedSketchGeometry::Spline(spline) => {
            let pts = spline.points();
            Some((*pts.first()?, *pts.last()?))
        }
        _ => None,
    }
}

fn build_adjacency(edges: &[OpenEdge]) -> BTreeMap<SketchEntityId, Vec<usize>> {
    let mut map: BTreeMap<SketchEntityId, Vec<usize>> = BTreeMap::new();
    for (idx, edge) in edges.iter().enumerate() {
        map.entry(edge.start).or_default().push(idx);
        map.entry(edge.end).or_default().push(idx);
    }
    map
}

fn trace_chain(
    start_vertex: SketchEntityId,
    edges: &[OpenEdge],
    adjacency: &BTreeMap<SketchEntityId, Vec<usize>>,
    visited: &mut BTreeSet<usize>,
) -> Option<Vec<SketchDirectedCurve>> {
    let mut current = start_vertex;
    let mut chain = Vec::new();
    while let Some(edge_idx) = next_unvisited_edge(current, adjacency, visited) {
        visited.insert(edge_idx);
        let edge = &edges[edge_idx];
        let reversed = edge.end == current;
        chain.push(SketchDirectedCurve {
            curve: edge.curve,
            reversed,
        });
        current = if reversed { edge.start } else { edge.end };
    }
    (!chain.is_empty()).then_some(chain)
}

fn next_unvisited_edge(
    vertex: SketchEntityId,
    adjacency: &BTreeMap<SketchEntityId, Vec<usize>>,
    visited: &BTreeSet<usize>,
) -> Option<usize> {
    adjacency
        .get(&vertex)?
        .iter()
        .copied()
        .find(|idx| !visited.contains(idx))
}
