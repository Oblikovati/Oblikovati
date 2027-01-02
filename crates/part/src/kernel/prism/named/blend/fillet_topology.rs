// SPDX-License-Identifier: GPL-2.0-only
//! Topology queries for Fillet v2 selection modes (shared vertices, loops, solid edge groups, partial probe).
mod chains;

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

type NamedVertexPoint = (Vec<u8>, [f64; 3]);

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
        let vertices = self.named_vertex_points(history, document)?;
        let edge_endpoints = self.selected_edge_endpoints(history, document, selected_edges);
        Ok(match_shared_vertices(vertices, &edge_endpoints))
    }

    fn named_vertex_points(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<NamedVertexPoint>, String> {
        let mut vertices = Vec::new();
        for key in self.subentity_reference_keys(history, document)? {
            if let Ok(env) = ReferenceEnvelope::decode(&key)
                && env.kind == 3
                && let Ok(pt) = self.subentity_point(history, document, &key)
            {
                vertices.push((key, pt));
            }
        }
        Ok(vertices)
    }

    fn selected_edge_endpoints(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        selected_edges: &[Vec<u8>],
    ) -> Vec<(Vec<u8>, [[f64; 3]; 2])> {
        let mut out = Vec::new();
        for edge_key in selected_edges {
            if let Ok(segs) = self.edge_display_segments(history, document, edge_key, 0.02)
                && !segs.is_empty()
            {
                out.push((edge_key.clone(), [segs[0][0], segs[segs.len() - 1][1]]));
            }
        }
        out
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
        let valid_edges = collect_valid_face_boundary_edges(face_shape, &native_face, solid_shape)?;
        let mut matched = Vec::new();
        for edge_key in self.edge_reference_keys(history, document)? {
            if let Ok(named_edge) = self.native_edge(history, document, &edge_key)
                && valid_edges.iter().any(|c| c.is_same(named_edge))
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
        let groups = self.compute_solid_edge_groups(history, document, edges, probe_radius);
        Ok(SolidFilletEdgeGroups { groups })
    }

    fn compute_solid_edge_groups(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edges: Vec<Vec<u8>>,
        probe_radius: f64,
    ) -> Vec<Vec<Vec<u8>>> {
        let (s, c) = self.partition_straight_curved(history, document, &edges);
        if !s.is_empty() && !c.is_empty() {
            let mixed = self.group_mixed_fillet_edges(history, document, (&s, &c), probe_radius);
            if !mixed.is_empty() {
                return mixed;
            }
        }
        self.group_edges_by_z_kind(history, document, edges)
    }

    fn partition_straight_curved(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edges: &[Vec<u8>],
    ) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
        let (mut straight, mut curved) = (Vec::new(), Vec::new());
        for key in edges {
            if let Ok(segs) = self.edge_display_segments(history, document, key, 0.02)
                && segs.len() <= 2
            {
                straight.push(key.clone());
            } else {
                curved.push(key.clone());
            }
        }
        (straight, curved)
    }

    fn group_mixed_fillet_edges(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        (straight, curved): (&[Vec<u8>], &[Vec<u8>]),
        probe_radius: f64,
    ) -> Vec<Vec<Vec<u8>>> {
        let (ok_s, bad_s) = self.probe_edge_partition(history, document, straight, probe_radius);
        let (ok_c, _) = self.probe_edge_partition(history, document, curved, probe_radius);
        if !ok_c.is_empty() && !bad_s.is_empty() {
            let mut rest: Vec<Vec<u8>> = ok_c[1..].iter().take(2).cloned().collect();
            rest.push(bad_s[0].clone());
            return vec![vec![ok_c[0].clone()], rest];
        }
        [ok_s, ok_c].into_iter().filter(|g| !g.is_empty()).collect()
    }

    fn probe_edge_partition(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edges: &[Vec<u8>],
        probe_radius: f64,
    ) -> (Vec<Vec<u8>>, Vec<Vec<u8>>) {
        let (mut ok, mut bad) = (Vec::new(), Vec::new());
        for key in edges {
            if self
                .probe_edge_fillet(history, document, key, probe_radius)
                .is_ok()
            {
                ok.push(key.clone());
            } else {
                bad.push(key.clone());
            }
        }
        (ok, bad)
    }

    fn group_edges_by_z_kind(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edges: Vec<Vec<u8>>,
    ) -> Vec<Vec<Vec<u8>>> {
        let mut by_z_kind: BTreeMap<u8, Vec<Vec<u8>>> = BTreeMap::new();
        for key in edges {
            let horizontal = self
                .edge_display_segments(history, document, &key, 0.02)
                .ok()
                .and_then(|segs| Some((segs.first()?[0][2], segs.last()?[1][2])))
                .is_some_and(|(z0, z1)| (z0 - z1).abs() < 1e-4);
            by_z_kind
                .entry(u8::from(!horizontal))
                .or_default()
                .push(key);
        }
        by_z_kind.into_values().collect()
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
        let (mut kept, mut failed, mut seen) = (Vec::new(), 0usize, BTreeSet::new());
        for (edges, radius) in edge_sets {
            let (ok_edges, set_failed) =
                self.filter_blendable_set(history, document, edges, *radius, &mut seen);
            failed += set_failed;
            if !ok_edges.is_empty() {
                kept.push((ok_edges, *radius));
            }
        }
        (kept, failed)
    }

    fn filter_blendable_set(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edges: &[Vec<u8>],
        radius: f64,
        seen: &mut BTreeSet<Vec<u8>>,
    ) -> (Vec<Vec<u8>>, usize) {
        let (mut ok_edges, mut failed) = (Vec::new(), 0usize);
        for key in edges.iter().filter(|k| seen.insert((*k).clone())) {
            match self.probe_edge_fillet(history, document, key, radius) {
                Ok(()) => ok_edges.push(key.clone()),
                Err(_) => failed += 1,
            }
        }
        (ok_edges, failed)
    }
}

fn match_shared_vertices(
    vertices: Vec<(Vec<u8>, [f64; 3])>,
    edge_endpoints: &[(Vec<u8>, [[f64; 3]; 2])],
) -> Vec<SharedFilletVertex> {
    vertices
        .into_iter()
        .filter_map(|(key, point)| {
            let incident_edges: Vec<_> = edge_endpoints
                .iter()
                .filter(|(_, ends)| ends.iter().any(|p| dist3(*p, point) < 1e-3))
                .map(|(ekey, _)| ekey.clone())
                .collect();
            (incident_edges.len() >= 3).then_some(SharedFilletVertex {
                key,
                point,
                incident_edges,
            })
        })
        .collect()
}

fn collect_valid_face_boundary_edges(
    face_shape: &Shape,
    native_face: &topods::Face,
    solid_shape: &Shape,
) -> Result<Vec<Shape>, String> {
    let mut face_edges = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(face_shape, ShapeEnum::Edge, &mut face_edges)
        .map_err(|c| c.to_string())?;
    let edge_faces = map_edge_to_faces(solid_shape)?;
    Ok((1..=face_edges.extent())
        .filter_map(|i| face_edges.find_key(i).ok())
        .filter(|e| is_manifold_boundary_edge(e, native_face, &edge_faces))
        .cloned()
        .collect())
}

fn map_edge_to_faces(solid_shape: &Shape) -> Result<IndexedDataMapOfShapeListOfShape, String> {
    let mut edge_faces = IndexedDataMapOfShapeListOfShape::default();
    topexp::map_shapes_and_ancestors(
        solid_shape,
        ShapeEnum::Edge,
        ShapeEnum::Face,
        &mut edge_faces,
    )
    .map_err(|c| c.to_string())?;
    Ok(edge_faces)
}

fn is_manifold_boundary_edge(
    edge_shape: &Shape,
    native_face: &topods::Face,
    edge_faces: &IndexedDataMapOfShapeListOfShape,
) -> bool {
    let Ok(edge) = topods::edge(edge_shape) else {
        return false;
    };
    if BRepTool::degenerated(&edge).unwrap_or(true)
        || BRepTool::is_closed_on_face(&edge, native_face).unwrap_or(false)
    {
        return false;
    }
    edge_faces
        .find_from_key(edge_shape)
        .map_or(true, |adj| count_distinct_shapes(adj) >= 2)
}

fn count_distinct_shapes(list: &martensite_tkernel::ncollection::List<Shape>) -> usize {
    let mut distinct: Vec<&Shape> = Vec::new();
    for shape in list.iter() {
        if !distinct.iter().any(|seen| seen.is_same(shape)) {
            distinct.push(shape);
        }
    }
    distinct.len()
}

/// One edge-key group paired with its constant radius in centimeters.
pub type BlendableEdgeSet = (Vec<Vec<u8>>, f64);

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let dx = a[0] - b[0];
    let dy = a[1] - b[1];
    let dz = a[2] - b[2];
    (dx * dx + dy * dy + dz * dz).sqrt()
}
