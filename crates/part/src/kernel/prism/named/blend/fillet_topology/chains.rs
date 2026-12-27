// SPDX-License-Identifier: GPL-2.0-only
//! Tangent edge and shell-face chain queries for Fillet and Shell selection modes.
use super::super::*;
use super::dist3;
use crate::{
    kernel::PrismSurfaceKind,
    vec3::{dot as dot3, sub as sub3},
};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorSurface, topexp, topods, toptools::IndexedMapOfShape,
};
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::ShapeEnum};
use martensite_tkmath::geom_abs::SurfaceType;

type EdgeEnds = (Vec<u8>, [([f64; 3], [f64; 3]); 2]);

impl NamedSolid {
    /// Expand a seed named edge to all G1 tangent-continuous edges on this solid.
    pub fn tangent_edge_chain(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        seed_edge: &[u8],
    ) -> Result<Vec<Vec<u8>>, String> {
        let endpoints = self.collect_edge_tangents(history, document)?;
        let Some(seed_idx) = endpoints
            .iter()
            .position(|(k, _)| k.as_slice() == seed_edge)
        else {
            return Ok(vec![seed_edge.to_vec()]);
        };
        Ok(bfs_tangent_chain(&endpoints, seed_idx))
    }

    fn collect_edge_tangents(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Vec<EdgeEnds>, String> {
        let mut endpoints = Vec::new();
        for key in self.edge_reference_keys(history, document)? {
            if let Ok(segs) = self.edge_display_segments(history, document, &key, 0.001)
                && let (Some(first), Some(last)) = (segs.first(), segs.last())
                && let Some(t_start) = unit_vec3(sub3(first[1], first[0]))
                && let Some(t_end) = unit_vec3(sub3(last[0], last[1]))
            {
                endpoints.push((key, [(first[0], t_start), (last[1], t_end)]));
            }
        }
        Ok(endpoints)
    }

    /// Expand a clicked rounded/curved face to its tangent face chain; planar clicks return only themselves.
    pub fn shell_tangent_face_chain(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
    ) -> Result<Vec<Vec<u8>>, String> {
        if self.face_topology(history, document, face_key)?.surface == PrismSurfaceKind::Plane {
            return Ok(vec![face_key.to_vec()]);
        }
        let seed_shape = self.native_face(history, document, face_key)?;
        self.collect_tangent_neighbors(history, document, face_key, seed_shape)
    }

    fn collect_tangent_neighbors(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &[u8],
        seed_shape: &Shape,
    ) -> Result<Vec<Vec<u8>>, String> {
        let seed_edges = face_edge_shapes(seed_shape)?;
        let seed_axis = face_cylinder_axis(seed_shape);
        let mut chain = vec![face_key.to_vec()];
        for key in self.face_reference_keys(history, document)? {
            if key.as_slice() != face_key
                && self.is_tangent_neighbor(history, document, &key, (&seed_edges, seed_axis))
            {
                chain.push(key);
            }
        }
        Ok(chain)
    }

    fn is_tangent_neighbor(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        other_key: &[u8],
        (seed_edges, seed_axis): (&[Shape], Option<[f64; 3]>),
    ) -> bool {
        let Ok(other_shape) = self.native_face(history, document, other_key) else {
            return false;
        };
        if !shares_any_edge(seed_edges, other_shape) {
            return false;
        }
        if let Some(parallel) = seed_axis.and_then(|ax| plane_parallel_to_axis(other_shape, ax)) {
            return parallel;
        }
        self.face_topology(history, document, other_key)
            .is_ok_and(|t| t.surface != PrismSurfaceKind::Plane)
    }
}

fn shares_any_edge(seed_edges: &[Shape], other_shape: &Shape) -> bool {
    let Ok(other_edges) = face_edge_shapes(other_shape) else {
        return false;
    };
    seed_edges
        .iter()
        .any(|se| other_edges.iter().any(|oe| se.is_same(oe)))
}

fn bfs_tangent_chain(endpoints: &[EdgeEnds], seed_idx: usize) -> Vec<Vec<u8>> {
    let mut visited = vec![false; endpoints.len()];
    let mut queue = std::collections::VecDeque::from([seed_idx]);
    let mut chain = Vec::new();
    visited[seed_idx] = true;
    while let Some(cur) = queue.pop_front() {
        chain.push(endpoints[cur].0.clone());
        let cur_ends = endpoints[cur].1;
        for (next_idx, (_, next_ends)) in endpoints.iter().enumerate() {
            if !visited[next_idx] && edges_tangent_linked(&cur_ends, next_ends) {
                visited[next_idx] = true;
                queue.push_back(next_idx);
            }
        }
    }
    chain
}

fn edges_tangent_linked(
    cur_ends: &[([f64; 3], [f64; 3]); 2],
    next_ends: &[([f64; 3], [f64; 3]); 2],
) -> bool {
    cur_ends.iter().any(|(cp, ct)| {
        next_ends
            .iter()
            .any(|(np, nt)| dist3(*cp, *np) < 1e-3 && dot3(*ct, *nt) < -0.985)
    })
}

fn plane_parallel_to_axis(shape: &Shape, axis: [f64; 3]) -> Option<bool> {
    let native = topods::face(shape).ok()?;
    let adaptor = BRepAdaptorSurface::with_face(&native, false).ok()?;
    if adaptor.get_type().ok()? != SurfaceType::Plane {
        return None;
    }
    let plane = adaptor.plane().ok()?;
    let n = *plane.position().direction().coordinates();
    Some((axis[0] * n[0] + axis[1] * n[1] + axis[2] * n[2]).abs() < 0.05)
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
    let native = topods::face(face).ok()?;
    let adaptor = BRepAdaptorSurface::with_face(&native, false).ok()?;
    if adaptor.get_type().ok()? != SurfaceType::Cylinder {
        return None;
    }
    let cyl = adaptor.cylinder().ok()?;
    Some(*cyl.axis().direction().coordinates())
}

fn unit_vec3(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (len > crate::tolerances::DIRECTION_TOL).then_some([v[0] / len, v[1] / len, v[2] / len])
}
