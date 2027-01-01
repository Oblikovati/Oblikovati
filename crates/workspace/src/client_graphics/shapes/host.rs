// SPDX-License-Identifier: GPL-2.0-only
//! Bodies, faces, and edges of the model that a client shows with its own color and place.

use crate::{workspace::WorkspaceError, workspace_state::WorkspaceState};
use oblikovati_api::wire::{GraphicsNode, GraphicsPrimitive};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{DisplayDetail, EvaluatedPart, NamedFaceMesh, PartDocument};
use std::collections::{BTreeMap, BTreeSet};

/// A part of the model, as the client names it.
#[derive(Clone, Debug, Eq, Ord, PartialEq, PartialOrd)]
pub(in crate::client_graphics) struct HostShapeKey {
    curve: bool,
    pub(in crate::client_graphics) key: String,
}

type Corner = ([f64; 3], Option<[f64; 3]>);

pub(in crate::client_graphics) enum HostShape {
    /// Position and normal of each corner.
    Surface(Vec<[Corner; 3]>),
    Curve(Vec<[[f64; 3]; 2]>),
}

pub(in crate::client_graphics) type HostShapes = BTreeMap<HostShapeKey, HostShape>;

impl HostShapeKey {
    pub(super) fn of(primitive: &GraphicsPrimitive) -> Option<Self> {
        let curve = primitive.kind == "curve";
        (curve || primitive.kind == "surface").then(|| Self {
            curve,
            key: primitive.body_key.clone(),
        })
    }

    /// The mesh of a face has the `detail` of the view, or the picture of the face covers it.
    fn find(
        &self,
        (evaluated, part): (&EvaluatedPart, &PartDocument),
        detail: DisplayDetail,
    ) -> Option<HostShape> {
        if self.curve {
            let item = format!("edge:{}", self.key);
            return evaluated
                .item_outline(part, &item)
                .ok()
                .map(HostShape::Curve);
        }
        let faces = evaluated.reference_mesh(&self.key, detail);
        let triangles = faces.ok()??.into_iter().flat_map(face_corners).collect();
        Some(HostShape::Surface(triangles))
    }
}

fn face_corners(face: NamedFaceMesh) -> Vec<[Corner; 3]> {
    let NamedFaceMesh {
        triangles, normals, ..
    } = face;
    let corners = triangles.into_iter().enumerate().map(|(index, at)| {
        let normals = normals.get(index);
        std::array::from_fn(|corner| (at[corner], normals.map(|all| all[corner])))
    });
    corners.collect()
}

pub(in crate::client_graphics) fn host_shape_keys<'a>(
    nodes: impl IntoIterator<Item = &'a GraphicsNode>,
) -> BTreeSet<HostShapeKey> {
    let primitives = nodes
        .into_iter()
        .flat_map(|node| &node.primitives)
        .flatten();
    primitives.filter_map(HostShapeKey::of).collect()
}

impl WorkspaceState {
    /// The shapes of `wanted` that the model has now, and the keys that it does not have.
    pub(in crate::client_graphics) fn host_shapes(
        &mut self,
        id: DocumentId,
        wanted: &BTreeSet<HostShapeKey>,
    ) -> Result<(HostShapes, Vec<String>), WorkspaceError> {
        if wanted.is_empty() {
            return Ok((HostShapes::new(), Vec::new()));
        }
        let (evaluated, detail) = (self.evaluate_part(id)?, self.display_detail());
        let part = self
            .document(id)
            .and_then(|open| open.as_part())
            .ok_or_else(|| {
                WorkspaceError::Invalid(format!(
                    "graphics of a model part in {id:?}: expected a Part"
                ))
            })?;
        let model = (&*evaluated, part.document());
        Ok(collect_host_shapes(wanted, model, detail))
    }
}

fn collect_host_shapes(
    wanted: &BTreeSet<HostShapeKey>,
    model: (&EvaluatedPart, &PartDocument),
    detail: DisplayDetail,
) -> (HostShapes, Vec<String>) {
    let mut found = HostShapes::new();
    let mut missing = Vec::new();
    for key in wanted {
        match key.find(model, detail) {
            Some(shape) => drop(found.insert(key.clone(), shape)),
            None => missing.push(key.key.clone()),
        }
    }
    (found, missing)
}

impl WorkspaceState {
    /// Refuse graphics that cannot be drawn, also those of a model part that the document does
    /// not have.
    pub(crate) fn check_graphics(
        &mut self,
        id: DocumentId,
        nodes: &[GraphicsNode],
    ) -> Result<(), String> {
        self.client_graphics.check(nodes)?;
        let (_, missing) = self
            .host_shapes(id, &host_shape_keys(nodes))
            .map_err(|cause| cause.to_string())?;
        if missing.is_empty() {
            return Ok(());
        }
        Err(format!(
            "bodyKey {missing:?}: expected the reference key of a body, face, or edge of the active part"
        ))
    }
}
