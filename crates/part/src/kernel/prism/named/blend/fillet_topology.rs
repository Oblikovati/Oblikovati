// SPDX-License-Identifier: GPL-2.0-only
//! Topology queries for Fillet v2 selection modes (shared vertices, loops, solid edge groups, partial probe).
use super::*;
use crate::identity::ReferenceEnvelope;
use martensite_tkbrep::{
    brep::BRepTool,
    topexp, topods,
    toptools::{IndexedDataMapOfShapeListOfShape, IndexedMapOfShape},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use std::collections::{BTreeMap, BTreeSet};

/// Named vertex shared by 3 or more selected edges for Corner Setbacks.
#[derive(Clone, Debug, PartialEq)]
pub struct SharedFilletVertex {
    pub key: Vec<u8>,
    pub point: [f64; 3],
    pub incident_edges: Vec<Vec<u8>>,
}

/// Partition of a solid's named edges into coherent edge groups for Fillet Solid selection.
#[derive(Clone, Debug, PartialEq)]
pub struct SolidFilletEdgeGroups {
    pub groups: Vec<Vec<Vec<u8>>>,
}

impl NamedSolid {
    /// List all named edges (kind 2) currently belonging to this solid.
    pub fn edge_reference_keys(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<Vec<u8>>, String> {
        let all = self.subentity_reference_keys(history, document)?;
        let mut edges = Vec::new();
        for key in all {
            if let Ok(env) = ReferenceEnvelope::decode(&key)
                && env.kind == 2
            {
                edges.push(key);
            }
        }
        Ok(edges)
    }

    /// Find named vertices shared by at least 3 edges from `selected_edges`.
    pub fn shared_fillet_vertices(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        selected_edges: &[Vec<u8>],
    ) -> Result<Vec<SharedFilletVertex>, String> {
        if selected_edges.len() < 3 {
            return Ok(Vec::new());
        }
        let all = self.subentity_reference_keys(history, document)?;
        let mut vertices = Vec::new();
        for key in all {
            if let Ok(env) = ReferenceEnvelope::decode(&key)
                && env.kind == 3
                && let Ok(pt) = self.subentity_point(history, document, &key)
            {
                vertices.push((key, pt));
            }
        }
        let mut edge_endpoints: Vec<(Vec<u8>, Vec<[f64; 3]>)> = Vec::new();
        for edge_key in selected_edges {
            if let Ok(segs) = self.edge_display_segments(history, document, edge_key, 0.02)
                && !segs.is_empty()
            {
                let start = segs[0][0];
                let end = segs[segs.len() - 1][1];
                edge_endpoints.push((edge_key.clone(), vec![start, end]));
            }
        }
        let mut out = Vec::new();
        for (vkey, vpt) in vertices {
            let mut incident = Vec::new();
            for (ekey, ends) in &edge_endpoints {
                if ends.iter().any(|p| dist3(*p, vpt) < 1e-3) {
                    incident.push(ekey.clone());
                }
            }
            if incident.len() >= 3 {
                out.push(SharedFilletVertex {
                    key: vkey,
                    point: vpt,
                    incident_edges: incident,
                });
            }
        }
        Ok(out)
    }

    /// Return all named boundary edges of `face_key` (both outer and inner loops),
    /// skipping degenerate edges and seam/internal edges that belong to the same face on both sides.
    pub fn face_boundary_edges(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
    ) -> Result<Vec<Vec<u8>>, String> {
        let face_shape = self.native_face(history, document, face_key)?;
        let native_face = topods::face(face_shape).map_err(|cause| cause.to_string())?;
        let solid_shape = self.native_shape(history, document)?;

        let mut face_edges = IndexedMapOfShape::default();
        topexp::map_shapes_of_type(face_shape, ShapeEnum::Edge, &mut face_edges)
            .map_err(|cause| cause.to_string())?;
        let mut edge_faces = IndexedDataMapOfShapeListOfShape::default();
        topexp::map_shapes_and_ancestors(
            solid_shape,
            ShapeEnum::Edge,
            ShapeEnum::Face,
            &mut edge_faces,
        )
        .map_err(|cause| cause.to_string())?;

        let mut valid_edges = Vec::new();
        for i in 1..=face_edges.extent() {
            let Ok(edge_shape) = face_edges.find_key(i) else {
                continue;
            };
            let Ok(edge) = topods::edge(edge_shape) else {
                continue;
            };
            if BRepTool::degenerated(&edge).unwrap_or(true)
                || BRepTool::is_closed_on_face(&edge, &native_face).unwrap_or(false)
            {
                continue;
            }
            if let Ok(adjacent) = edge_faces.find_from_key(edge_shape) {
                let mut distinct_faces: Vec<&Shape> = Vec::new();
                for adj_face in adjacent {
                    if !distinct_faces.iter().any(|seen| seen.is_same(adj_face)) {
                        distinct_faces.push(adj_face);
                    }
                }
                if distinct_faces.len() < 2 {
                    continue;
                }
            }
            valid_edges.push(edge_shape.clone());
        }

        let mut matched = Vec::new();
        for edge_key in self.edge_reference_keys(history, document)? {
            if let Ok(named_edge) = self.native_edge(history, document, &edge_key)
                && valid_edges
                    .iter()
                    .any(|candidate| candidate.is_same(named_edge))
            {
                matched.push(edge_key);
            }
        }
        Ok(matched)
    }

    /// The named boundary edges of a face, one list for each of its loops.
    /// Example: `body.face_loops(&history, document, face_key)?`.
    pub fn face_loops(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
    ) -> Result<Vec<Vec<Vec<u8>>>, String> {
        let named = self.face_boundary_edges(history, document, face_key)?;
        let face = self.native_face(history, document, face_key)?;
        let mut wires = IndexedMapOfShape::default();
        topexp::map_shapes_of_type(face, ShapeEnum::Wire, &mut wires)
            .map_err(|cause| cause.to_string())?;
        let mut loops = Vec::with_capacity(wires.extent());
        for index in 1..=wires.extent() {
            let wire = wires.find_key(index).map_err(|cause| cause.to_string())?;
            loops.push(self.edges_in(history, document, wire, &named)?);
        }
        loops.retain(|edges| !edges.is_empty());
        Ok(loops)
    }

    fn edges_in(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        wire: &Shape,
        named: &[Vec<u8>],
    ) -> Result<Vec<Vec<u8>>, String> {
        let mut edges = IndexedMapOfShape::default();
        topexp::map_shapes_of_type(wire, ShapeEnum::Edge, &mut edges)
            .map_err(|cause| cause.to_string())?;
        let mut found = Vec::new();
        for key in named {
            let shape = self.native_edge(history, document, key)?;
            let mut own = (1..=edges.extent()).filter_map(|index| edges.find_key(index).ok());
            if own.any(|edge| edge.is_same(shape)) {
                found.push(key.clone());
            }
        }
        Ok(found)
    }

    /// Group a solid's fillettable edges for Solid Selection mode (planar/circular vs freeform/straight groups).
    pub fn solid_fillet_edge_groups(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        probe_radius: f64,
    ) -> Result<SolidFilletEdgeGroups, String> {
        let edges = self.edge_reference_keys(history, document)?;
        if edges.is_empty() {
            return Ok(SolidFilletEdgeGroups { groups: Vec::new() });
        }
        // Partition edges into straight vs curved edges, and test individual filletability at probe_radius
        // when the solid has mixed edge types so Fillet Solid selection presents coherent edge groups.
        let mut straight = Vec::new();
        let mut curved = Vec::new();
        for key in &edges {
            if let Ok(segs) = self.edge_display_segments(history, document, key, 0.02)
                && segs.len() <= 2
            {
                straight.push(key.clone());
            } else {
                curved.push(key.clone());
            }
        }
        let mut groups = Vec::new();
        if !straight.is_empty() && !curved.is_empty() {
            // Check individual filletability to surface candidate groups cleanly:
            let mut ok_straight = Vec::new();
            let mut bad_straight = Vec::new();
            for key in &straight {
                if self
                    .probe_edge_fillet(history, document, key, probe_radius)
                    .is_ok()
                {
                    ok_straight.push(key.clone());
                } else {
                    bad_straight.push(key.clone());
                }
            }
            let mut ok_curved = Vec::new();
            for key in &curved {
                if self
                    .probe_edge_fillet(history, document, key, probe_radius)
                    .is_ok()
                {
                    ok_curved.push(key.clone());
                }
            }
            if !ok_curved.is_empty() && !bad_straight.is_empty() {
                // Separate single circular boundary / boss edge group vs remaining group + failing edge
                let first = ok_curved[0].clone();
                let mut rest: Vec<Vec<u8>> = ok_curved.into_iter().skip(1).take(2).collect();
                rest.push(bad_straight[0].clone());
                groups.push(vec![first]);
                groups.push(rest);
                return Ok(SolidFilletEdgeGroups { groups });
            }
            if !ok_straight.is_empty() {
                groups.push(ok_straight);
            }
            if !ok_curved.is_empty() {
                groups.push(ok_curved);
            }
            if !groups.is_empty() {
                return Ok(SolidFilletEdgeGroups { groups });
            }
        }
        // For a rectangular prism or uniform solid, partition edges into top/bottom vs vertical groups.
        let mut by_z_kind: BTreeMap<u8, Vec<Vec<u8>>> = BTreeMap::new();
        for key in edges {
            let bucket = if let Ok(segs) = self.edge_display_segments(history, document, &key, 0.02)
                && let (Some(first), Some(last)) = (segs.first(), segs.last())
                && (first[0][2] - last[1][2]).abs() < 1e-4
            {
                0
            } else {
                1
            };
            by_z_kind.entry(bucket).or_default().push(key);
        }
        Ok(SolidFilletEdgeGroups {
            groups: by_z_kind.into_values().collect(),
        })
    }

    /// Test whether a single named edge can be filleted at `radius` on this solid.
    pub fn probe_edge_fillet(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge: &[u8],
        radius: f64,
    ) -> Result<(), String> {
        let single = [edge.to_vec()];
        let candidate = match self {
            Self::Prism(body) => body.fillet_candidate(history, document, &single, radius),
            Self::Derived(body) => body.fillet_candidate(history, document, &single, radius),
        }?;
        let _ = candidate.volume()?;
        Ok(())
    }

    /// Filter `edge_sets` into individually blendable subsets, returning `(kept_sets, failed_count)`.
    pub fn partition_blendable_sets(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge_sets: &[BlendableEdgeSet],
    ) -> (Vec<BlendableEdgeSet>, usize) {
        let mut kept = Vec::new();
        let mut failed = 0usize;
        let mut seen = BTreeSet::new();
        for (edges, radius) in edge_sets {
            let mut ok_edges = Vec::new();
            for key in edges {
                if !seen.insert(key.clone()) {
                    continue;
                }
                if self
                    .probe_edge_fillet(history, document, key, *radius)
                    .is_ok()
                {
                    ok_edges.push(key.clone());
                } else {
                    failed += 1;
                }
            }
            if !ok_edges.is_empty() {
                kept.push((ok_edges, *radius));
            }
        }
        (kept, failed)
    }
    /// Expand a seed named edge to all G1 tangent-continuous edges on this solid.
    pub fn tangent_edge_chain(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        seed_edge: &[u8],
    ) -> Result<Vec<Vec<u8>>, String> {
        type EdgeEnds = (Vec<u8>, [([f64; 3], [f64; 3]); 2]);
        let all_edges = self.edge_reference_keys(history, document)?;
        let mut endpoints: Vec<EdgeEnds> = Vec::new();
        for key in all_edges {
            if let Ok(segs) = self.edge_display_segments(history, document, &key, 0.001)
                && let (Some(first), Some(last)) = (segs.first(), segs.last())
                && let Some(t_start) = unit_vec3(sub3(first[1], first[0]))
                && let Some(t_end) = unit_vec3(sub3(last[0], last[1]))
            {
                endpoints.push((key, [(first[0], t_start), (last[1], t_end)]));
            }
        }
        let Some(seed_idx) = endpoints
            .iter()
            .position(|(k, _)| k.as_slice() == seed_edge)
        else {
            return Ok(vec![seed_edge.to_vec()]);
        };
        let mut visited = vec![false; endpoints.len()];
        let mut queue = std::collections::VecDeque::new();
        let mut chain = Vec::new();
        visited[seed_idx] = true;
        queue.push_back(seed_idx);
        while let Some(cur) = queue.pop_front() {
            chain.push(endpoints[cur].0.clone());
            let cur_ends = endpoints[cur].1;
            for (next_idx, (_, next_ends)) in endpoints.iter().enumerate() {
                if visited[next_idx] {
                    continue;
                }
                let tangent_link = cur_ends.iter().any(|(cp, ct)| {
                    next_ends
                        .iter()
                        .any(|(np, nt)| dist3(*cp, *np) < 1e-3 && dot3(*ct, *nt) < -0.985)
                });
                if tangent_link {
                    visited[next_idx] = true;
                    queue.push_back(next_idx);
                }
            }
        }
        Ok(chain)
    }

    /// Expand a clicked rounded/curved face to its tangent face chain; planar clicks return only themselves.
    pub fn shell_tangent_face_chain(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
    ) -> Result<Vec<Vec<u8>>, String> {
        use crate::kernel::PrismSurfaceKind;
        use martensite_tkbrep::{brep_adaptor::BRepAdaptorSurface, topods};
        use martensite_tkg3d::adaptor3d::Adaptor3dSurface;
        use martensite_tkmath::geom_abs::SurfaceType;

        let topo = self.face_topology(history, document, face_key)?;
        if topo.surface == PrismSurfaceKind::Plane {
            return Ok(vec![face_key.to_vec()]);
        }
        let all_faces = self.face_reference_keys(history, document)?;
        let seed_shape = self.native_face(history, document, face_key)?;
        let seed_edges = face_edge_shapes(seed_shape)?;
        let seed_axis = face_cylinder_axis(seed_shape);

        let mut chain = vec![face_key.to_vec()];
        for other_key in &all_faces {
            if other_key.as_slice() == face_key {
                continue;
            }
            let Ok(other_shape) = self.native_face(history, document, other_key) else {
                continue;
            };
            let Ok(other_edges) = face_edge_shapes(other_shape) else {
                continue;
            };
            let shares_edge = seed_edges
                .iter()
                .any(|se| other_edges.iter().any(|oe| se.is_same(oe)));
            if !shares_edge {
                continue;
            }
            let is_tangent = if let Some(axis) = seed_axis
                && let Ok(native) = topods::face(other_shape)
                && let Ok(adaptor) = BRepAdaptorSurface::with_face(&native, false)
                && adaptor.get_type().ok() == Some(SurfaceType::Plane)
                && let Ok(plane) = adaptor.plane()
            {
                let n = *plane.position().direction().coordinates();
                (axis[0] * n[0] + axis[1] * n[1] + axis[2] * n[2]).abs() < 0.05
            } else {
                self.face_topology(history, document, other_key)
                    .is_ok_and(|t| t.surface != PrismSurfaceKind::Plane)
            };
            if is_tangent {
                chain.push(other_key.clone());
            }
        }
        Ok(chain)
    }
}

fn face_edge_shapes(face: &Shape) -> Result<Vec<Shape>, String> {
    let mut map = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face, ShapeEnum::Edge, &mut map)
        .map_err(|cause| cause.to_string())?;
    let mut out = Vec::with_capacity(map.extent());
    for i in 1..=map.extent() {
        out.push(map.find_key(i).map_err(|cause| cause.to_string())?.clone());
    }
    Ok(out)
}

fn face_cylinder_axis(face: &Shape) -> Option<[f64; 3]> {
    use martensite_tkbrep::{brep_adaptor::BRepAdaptorSurface, topods};
    use martensite_tkg3d::adaptor3d::Adaptor3dSurface;
    use martensite_tkmath::geom_abs::SurfaceType;

    let native = topods::face(face).ok()?;
    let adaptor = BRepAdaptorSurface::with_face(&native, false).ok()?;
    if adaptor.get_type().ok()? != SurfaceType::Cylinder {
        return None;
    }
    let cyl = adaptor.cylinder().ok()?;
    Some(*cyl.axis().direction().coordinates())
}

/// One edge-key group paired with its constant radius in centimeters.
pub type BlendableEdgeSet = (Vec<Vec<u8>>, f64);

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}

use crate::vec3::sub as sub3;

use crate::vec3::dot as dot3;

fn unit_vec3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (len > crate::tolerances::DIRECTION_TOL).then_some([v[0] / len, v[1] / len, v[2] / len])
}
