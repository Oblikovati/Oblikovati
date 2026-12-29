// SPDX-License-Identifier: GPL-2.0-only
//! The faces that one click selects: a chain through the shared edges of the exact body (#4432).

use super::{
    NamedSolid,
    thicken_offset_chain::{collect_shapes, is_curved_face},
};
use crate::{
    history::DocumentEditHistory,
    identity::DocumentGuid,
    kernel::{body_outline::outward_normal_at_edge, body_queries::hex_key},
    tolerances::FACE_TANGENT_DOT_MIN,
    vec3::dot,
};
use martensite_tkbrep::{
    brep::BRepTool,
    topods::{self, Shape},
    toptools::IndexedMapOfShape,
};
use martensite_tkg3d::top_abs::ShapeEnum;
use std::collections::{BTreeMap, BTreeSet, VecDeque};

/// The places on a shared edge where the two faces must have the same normal.
const EDGE_SHARES: [f64; 3] = [0.0, 0.5, 1.0];

/// The rule that takes the next face into a chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FaceChain {
    /// Tangent faces that are planar or curved, as the first one.
    TangentSameClass,
    /// All tangent faces; a planar first face stays alone.
    ShellTangent,
    /// All faces with a common edge.
    Connected,
}

/// The faces of a body, and which of them have a common edge.
///
/// # Example
/// `FaceGraph::of(&body, history, guid)?.chain(&key, FaceChain::Connected)?`
pub(crate) struct FaceGraph {
    keys: Vec<Vec<u8>>,
    faces: Vec<Shape>,
    /// For each face, the common edges with each other face.
    neighbours: Vec<BTreeMap<usize, Vec<Shape>>>,
}

impl FaceGraph {
    pub(crate) fn of(
        body: &NamedSolid,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<Self, String> {
        let keys = body.face_reference_keys(history, document)?;
        let faces = keys.iter().map(|key| {
            let face = body.native_face(history, document, key)?;
            Ok(face.clone())
        });
        let faces = faces.collect::<Result<Vec<_>, String>>()?;
        let neighbours = common_edges(&faces)?;
        Ok(Self {
            keys,
            faces,
            neighbours,
        })
    }

    pub(crate) fn position(&self, key: &[u8]) -> Option<usize> {
        self.keys.iter().position(|own| own == key)
    }

    /// The keys of the chain, the first face at the start and the closest faces next.
    pub(crate) fn chain(&self, seed: &[u8], rule: FaceChain) -> Result<Vec<Vec<u8>>, String> {
        let first = self.position(seed).ok_or_else(|| {
            let key = hex_key(seed);
            format!("face chain {key}: expected a face of the body now")
        })?;
        let is_curved = is_curved_face(&self.faces[first])?;
        if rule == FaceChain::ShellTangent && !is_curved {
            return Ok(vec![seed.to_vec()]);
        }
        self.chain_from(first, (rule, is_curved))
    }

    fn chain_from(&self, first: usize, rule: (FaceChain, bool)) -> Result<Vec<Vec<u8>>, String> {
        let (mut seen, mut waiting) = (BTreeSet::from([first]), VecDeque::from([first]));
        let mut chain = Vec::new();
        while let Some(face) = waiting.pop_front() {
            chain.push(self.keys[face].clone());
            let next = self.next_faces(face, &seen, rule)?;
            seen.extend(&next);
            waiting.extend(next);
        }
        Ok(chain)
    }

    fn next_faces(
        &self,
        face: usize,
        seen: &BTreeSet<usize>,
        rule: (FaceChain, bool),
    ) -> Result<Vec<usize>, String> {
        let mut found = Vec::new();
        for (&next, edges) in &self.neighbours[face] {
            if !seen.contains(&next) && self.continues([face, next], edges, rule)? {
                found.push(next);
            }
        }
        Ok(found)
    }

    fn continues(
        &self,
        [face, next]: [usize; 2],
        edges: &[Shape],
        (rule, is_curved): (FaceChain, bool),
    ) -> Result<bool, String> {
        if rule == FaceChain::Connected {
            return Ok(true);
        }
        let next = &self.faces[next];
        if rule == FaceChain::TangentSameClass && is_curved_face(next)? != is_curved {
            return Ok(false);
        }
        for edge in edges {
            if are_tangent(&self.faces[face], next, edge)? {
                return Ok(true);
            }
        }
        Ok(false)
    }
}

/// For each face, the edges that it has in common with other faces.
fn common_edges(faces: &[Shape]) -> Result<Vec<BTreeMap<usize, Vec<Shape>>>, String> {
    let mut neighbours = vec![BTreeMap::<usize, Vec<Shape>>::new(); faces.len()];
    let mut edges = IndexedMapOfShape::default();
    // The faces before this one that have the edge, in the order of `edges`.
    let mut users: Vec<Vec<usize>> = Vec::new();
    for (face, shape) in faces.iter().enumerate() {
        for edge in collect_shapes(shape, ShapeEnum::Edge)? {
            let place = edges.add(edge.clone());
            users.resize_with(users.len().max(place), Vec::new);
            let users = &mut users[place - 1];
            for (one, other) in users.iter().flat_map(|&it| [(face, it), (it, face)]) {
                let common = neighbours[one].entry(other).or_default();
                common.push(edge.clone());
            }
            users.push(face);
        }
    }
    Ok(neighbours)
}

/// True when the outward normals agree along the edge. A place without a normal, such as the end
/// of a cone, does not decide.
fn are_tangent(first: &Shape, second: &Shape, edge: &Shape) -> Result<bool, String> {
    let native = topods::edge(edge).map_err(|cause| cause.to_string())?;
    if BRepTool::degenerated(&native).map_err(|cause| cause.to_string())? {
        return Ok(false);
    }
    let mut is_known = false;
    for share in EDGE_SHARES {
        let normals = [first, second].map(|face| outward_normal_at_edge(face, edge, share));
        let [Some(one), Some(other)] = [normals[0].clone()?, normals[1].clone()?] else {
            continue;
        };
        if dot(one, other) < FACE_TANGENT_DOT_MIN {
            return Ok(false);
        }
        is_known = true;
    }
    Ok(is_known)
}
