// SPDX-License-Identifier: GPL-2.0-only
//! Pure geometric diagnostics for 2D sketches (Sketch Diagnostics / Sketch Doctor).
use super::SketchDoctorFindingRecord;
use oblikovati_gui::{GuiSketchDoctorChecks, GuiSketchDoctorKind, GuiSketchDoctorTreatment};
use oblikovati_model::sketch::{PlanarConstraint, Sketch2D, SketchEntityId};
use std::collections::{BTreeMap, BTreeSet};

const EPS: f64 = 1e-5;
const COINCIDENT_EPS: f64 = 1e-4;

#[derive(Clone, Debug)]
struct ProfileEdge {
    id: SketchEntityId,
    endpoints: [SketchEntityId; 2],
    positions: [[f64; 2]; 2],
    is_line: bool,
}

/// Run the selected diagnostic checks on `geometry` and return ordered findings.
pub(crate) fn diagnose_sketch(
    geometry: &Sketch2D,
    checks: GuiSketchDoctorChecks,
) -> Vec<SketchDoctorFindingRecord> {
    let edges = collect_profile_edges(geometry);
    let coincident_pairs = coincident_point_pairs(geometry);
    let vertex_clusters = build_vertex_clusters(&edges, &coincident_pairs);
    let components = connected_components(&edges, &vertex_clusters);

    let mut findings = Vec::new();
    let mut self_intersecting_components = BTreeSet::new();

    if checks.self_intersecting_loops {
        for (comp_idx, comp) in components.iter().enumerate() {
            let crossings = component_crossings(&edges, comp);
            if !crossings.is_empty() {
                self_intersecting_components.insert(comp_idx);
                let entities = comp.iter().map(|&idx| edges[idx].id).collect();
                findings.push(SketchDoctorFindingRecord {
                    id: findings.len(),
                    kind: GuiSketchDoctorKind::SelfIntersectingLoop,
                    label: GuiSketchDoctorKind::SelfIntersectingLoop.label().to_owned(),
                    explanation: "The loop crosses itself. Add an intersection point and split the curves, or convert a crossing curve to construction geometry.".to_owned(),
                    treatments: vec![
                        GuiSketchDoctorTreatment::CloseLoop,
                        GuiSketchDoctorTreatment::EditSketch,
                    ],
                    entities,
                    crossings,
                });
            }
        }
    }

    if checks.overlapping_curves {
        for pair in overlapping_line_pairs(&edges) {
            findings.push(SketchDoctorFindingRecord {
                id: findings.len(),
                kind: GuiSketchDoctorKind::OverlappingCurves,
                label: GuiSketchDoctorKind::OverlappingCurves.label().to_owned(),
                explanation: "Curves overlap along a shared segment. Edit the sketch to remove or trim overlapping geometry.".to_owned(),
                treatments: vec![GuiSketchDoctorTreatment::EditSketch],
                entities: vec![pair[0], pair[1]],
                crossings: Vec::new(),
            });
        }
    }

    if checks.open_loops || checks.self_intersecting_loops {
        for (comp_idx, comp) in components.iter().enumerate() {
            if self_intersecting_components.contains(&comp_idx) {
                continue;
            }
            if component_is_open(&edges, comp, &vertex_clusters) {
                let entities = comp.iter().map(|&idx| edges[idx].id).collect();
                findings.push(SketchDoctorFindingRecord {
                    id: findings.len(),
                    kind: GuiSketchDoctorKind::OpenLoop,
                    label: GuiSketchDoctorKind::OpenLoop.label().to_owned(),
                    explanation:
                        "The loop is open. Use Close Loop or edit the sketch to close the gap."
                            .to_owned(),
                    treatments: vec![
                        GuiSketchDoctorTreatment::CloseLoop,
                        GuiSketchDoctorTreatment::EditSketch,
                    ],
                    entities,
                    crossings: Vec::new(),
                });
            }
        }
    }

    if checks.missing_coincident {
        for (edge_a, edge_b, pos) in missing_coincident_endpoints(&edges, &coincident_pairs) {
            findings.push(SketchDoctorFindingRecord {
                id: findings.len(),
                kind: GuiSketchDoctorKind::MissingCoincident,
                label: GuiSketchDoctorKind::MissingCoincident.label().to_owned(),
                explanation: "Adjacent curve endpoints meet without a coincident constraint."
                    .to_owned(),
                treatments: vec![GuiSketchDoctorTreatment::EditSketch],
                entities: vec![edge_a, edge_b],
                crossings: vec![pos],
            });
        }
    }

    if checks.redundant_points {
        for (pt_a, pt_b, pos) in redundant_standalone_points(geometry) {
            findings.push(SketchDoctorFindingRecord {
                id: findings.len(),
                kind: GuiSketchDoctorKind::RedundantPoint,
                label: GuiSketchDoctorKind::RedundantPoint.label().to_owned(),
                explanation: "Duplicate sketch points occupy the same location.".to_owned(),
                treatments: vec![GuiSketchDoctorTreatment::EditSketch],
                entities: vec![pt_a, pt_b],
                crossings: vec![pos],
            });
        }
    }

    findings
}

fn collect_profile_edges(geometry: &Sketch2D) -> Vec<ProfileEdge> {
    let mut edges = Vec::new();
    for line in geometry.lines() {
        if geometry.is_construction(line.id).unwrap_or(false) {
            continue;
        }
        let (Ok(a), Ok(b)) = (
            geometry.point(line.endpoints[0]),
            geometry.point(line.endpoints[1]),
        ) else {
            continue;
        };
        edges.push(ProfileEdge {
            id: line.id,
            endpoints: line.endpoints,
            positions: [a.position, b.position],
            is_line: true,
        });
    }
    for arc in geometry.arcs() {
        if geometry.is_construction(arc.id).unwrap_or(false) {
            continue;
        }
        let (Ok(a), Ok(b)) = (geometry.point(arc.start), geometry.point(arc.end)) else {
            continue;
        };
        edges.push(ProfileEdge {
            id: arc.id,
            endpoints: [arc.start, arc.end],
            positions: [a.position, b.position],
            is_line: false,
        });
    }
    edges
}

fn coincident_point_pairs(geometry: &Sketch2D) -> BTreeSet<(SketchEntityId, SketchEntityId)> {
    let mut pairs = BTreeSet::new();
    for constraint in geometry.constraints() {
        if let PlanarConstraint::Coincident { points: [a, b] } = constraint.relation {
            let pair = if a <= b { (a, b) } else { (b, a) };
            pairs.insert(pair);
        }
    }
    pairs
}

fn build_vertex_clusters(
    edges: &[ProfileEdge],
    coincident_pairs: &BTreeSet<(SketchEntityId, SketchEntityId)>,
) -> BTreeMap<SketchEntityId, usize> {
    let mut point_ids = Vec::new();
    let mut point_pos = BTreeMap::new();
    for edge in edges {
        for (id, pos) in edge.endpoints.into_iter().zip(edge.positions) {
            if point_pos.insert(id, pos).is_none() {
                point_ids.push(id);
            }
        }
    }
    let mut parent: Vec<usize> = (0..point_ids.len()).collect();
    for i in 0..point_ids.len() {
        for j in (i + 1)..point_ids.len() {
            let a = point_ids[i];
            let b = point_ids[j];
            let pair = if a <= b { (a, b) } else { (b, a) };
            let near = point_pos
                .get(&a)
                .zip(point_pos.get(&b))
                .is_some_and(|(pa, pb)| dist(*pa, *pb) <= EPS);
            if coincident_pairs.contains(&pair) || near {
                union(&mut parent, i, j);
            }
        }
    }
    let mut clusters = BTreeMap::new();
    for (idx, id) in point_ids.into_iter().enumerate() {
        clusters.insert(id, find(&mut parent, idx));
    }
    clusters
}

fn connected_components(
    edges: &[ProfileEdge],
    clusters: &BTreeMap<SketchEntityId, usize>,
) -> Vec<Vec<usize>> {
    let mut parent: Vec<usize> = (0..edges.len()).collect();
    let mut by_cluster: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for (edge_idx, edge) in edges.iter().enumerate() {
        for pt in edge.endpoints {
            if let Some(&cluster) = clusters.get(&pt) {
                by_cluster.entry(cluster).or_default().push(edge_idx);
            }
        }
    }
    for incident in by_cluster.values() {
        if let Some(&first) = incident.first() {
            for &other in &incident[1..] {
                union(&mut parent, first, other);
            }
        }
    }
    let mut groups: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
    for edge_idx in 0..edges.len() {
        let root = find(&mut parent, edge_idx);
        groups.entry(root).or_default().push(edge_idx);
    }
    groups.into_values().collect()
}

fn component_is_open(
    edges: &[ProfileEdge],
    comp: &[usize],
    clusters: &BTreeMap<SketchEntityId, usize>,
) -> bool {
    let mut degree: BTreeMap<usize, usize> = BTreeMap::new();
    for &idx in comp {
        for pt in edges[idx].endpoints {
            if let Some(&cluster) = clusters.get(&pt) {
                *degree.entry(cluster).or_insert(0) += 1;
            }
        }
    }
    degree.values().any(|&deg| deg % 2 != 0 || deg < 2)
}

fn component_crossings(edges: &[ProfileEdge], comp: &[usize]) -> Vec<[f64; 2]> {
    let mut crossings = Vec::new();
    for i in 0..comp.len() {
        let a = &edges[comp[i]];
        if !a.is_line {
            continue;
        }
        for j in (i + 1)..comp.len() {
            let b = &edges[comp[j]];
            if !b.is_line {
                continue;
            }
            if let Some(hit) = strict_segment_intersection(a.positions, b.positions) {
                crossings.push(hit);
            }
        }
    }
    crossings
}

fn strict_segment_intersection(a: [[f64; 2]; 2], b: [[f64; 2]; 2]) -> Option<[f64; 2]> {
    let r = [a[1][0] - a[0][0], a[1][1] - a[0][1]];
    let s = [b[1][0] - b[0][0], b[1][1] - b[0][1]];
    let denom = cross(r, s);
    if denom.abs() <= 1e-9 {
        return None;
    }
    let qp = [b[0][0] - a[0][0], b[0][1] - a[0][1]];
    let t = cross(qp, s) / denom;
    let u = cross(qp, r) / denom;
    let margin = 1e-4;
    if t > margin && t < 1.0 - margin && u > margin && u < 1.0 - margin {
        Some([a[0][0] + t * r[0], a[0][1] + t * r[1]])
    } else {
        None
    }
}

fn overlapping_line_pairs(edges: &[ProfileEdge]) -> Vec<[SketchEntityId; 2]> {
    let mut pairs = Vec::new();
    for i in 0..edges.len() {
        let a = &edges[i];
        if !a.is_line {
            continue;
        }
        for b in edges.iter().skip(i + 1) {
            if !b.is_line {
                continue;
            }
            if segments_overlap(a.positions, b.positions) {
                pairs.push([a.id, b.id]);
            }
        }
    }
    pairs
}

fn segments_overlap(a: [[f64; 2]; 2], b: [[f64; 2]; 2]) -> bool {
    let d = [a[1][0] - a[0][0], a[1][1] - a[0][1]];
    let len = d[0].hypot(d[1]);
    if len <= EPS {
        return false;
    }
    let dir = [d[0] / len, d[1] / len];
    let dist_b0 = cross([b[0][0] - a[0][0], b[0][1] - a[0][1]], dir).abs();
    let dist_b1 = cross([b[1][0] - a[0][0], b[1][1] - a[0][1]], dir).abs();
    if dist_b0 > EPS || dist_b1 > EPS {
        return false;
    }
    let t0 = (b[0][0] - a[0][0]) * dir[0] + (b[0][1] - a[0][1]) * dir[1];
    let t1 = (b[1][0] - a[0][0]) * dir[0] + (b[1][1] - a[0][1]) * dir[1];
    let b_min = t0.min(t1);
    let b_max = t0.max(t1);
    let overlap = b_max.min(len) - b_min.max(0.0);
    overlap > EPS
}

fn missing_coincident_endpoints(
    edges: &[ProfileEdge],
    coincident_pairs: &BTreeSet<(SketchEntityId, SketchEntityId)>,
) -> Vec<(SketchEntityId, SketchEntityId, [f64; 2])> {
    let mut out = Vec::new();
    let mut seen = BTreeSet::new();
    for i in 0..edges.len() {
        for j in (i + 1)..edges.len() {
            for (pa_id, pa_pos) in edges[i].endpoints.into_iter().zip(edges[i].positions) {
                for (pb_id, pb_pos) in edges[j].endpoints.into_iter().zip(edges[j].positions) {
                    if pa_id == pb_id {
                        continue;
                    }
                    let pair = if pa_id <= pb_id {
                        (pa_id, pb_id)
                    } else {
                        (pb_id, pa_id)
                    };
                    if !coincident_pairs.contains(&pair)
                        && dist(pa_pos, pb_pos) <= COINCIDENT_EPS
                        && seen.insert(pair)
                    {
                        out.push((edges[i].id, edges[j].id, pa_pos));
                    }
                }
            }
        }
    }
    out
}

fn redundant_standalone_points(
    geometry: &Sketch2D,
) -> Vec<(SketchEntityId, SketchEntityId, [f64; 2])> {
    let mut owned = BTreeSet::new();
    for line in geometry.lines() {
        owned.extend(line.endpoints);
    }
    for arc in geometry.arcs() {
        owned.insert(arc.center);
        owned.insert(arc.start);
        owned.insert(arc.end);
    }
    for circle in geometry.circles() {
        owned.insert(circle.center);
    }
    for ellipse in geometry.ellipses() {
        owned.insert(ellipse.center());
    }
    let standalone: Vec<_> = geometry
        .points()
        .iter()
        .filter(|pt| !owned.contains(&pt.id))
        .collect();
    let mut out = Vec::new();
    for i in 0..standalone.len() {
        for j in (i + 1)..standalone.len() {
            if dist(standalone[i].position, standalone[j].position) <= EPS {
                out.push((standalone[i].id, standalone[j].id, standalone[i].position));
            }
        }
    }
    out
}

fn cross(a: [f64; 2], b: [f64; 2]) -> f64 {
    a[0] * b[1] - a[1] * b[0]
}

fn dist(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

fn find(parent: &mut [usize], mut x: usize) -> usize {
    while parent[x] != x {
        parent[x] = parent[parent[x]];
        x = parent[x];
    }
    x
}

fn union(parent: &mut [usize], a: usize, b: usize) {
    let ra = find(parent, a);
    let rb = find(parent, b);
    if ra != rb {
        parent[rb] = ra;
    }
}
