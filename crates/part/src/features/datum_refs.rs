// SPDX-License-Identifier: GPL-2.0-only
//! The API text of the datums and body entities that a work feature follows (#4425).
use super::spec::{InitialPanelValues, sel_val};
use super::wire_helpers::{
    axis_ref,
    dto::{decode_wire_ref, format_axis_ref, format_point_ref},
    json_str_list, plane_ref, point_ref, wire_err,
};
use crate::{
    feature::{
        work_axis::WorkAxisReference,
        work_geometry::WorkPointReference,
        work_plane::{
            WorkPlaneEdgeReference, WorkPlaneFaceReference, WorkPlaneReference,
            WorkPlaneSurfaceReference, WorkPlaneTopologyRef, WorkPlaneVertexReference,
        },
    },
    kernel::body_queries::hex_key,
};
use oblikovati_api::wire::EditFeatureArgs;
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

fn entity_key(raw: &str, kind: &str) -> Result<Vec<u8>, DomainError> {
    let prefix = format!("{kind}:");
    let key = raw.strip_prefix(&prefix).unwrap_or(raw);
    decode_wire_ref(key, &format!("{kind} reference {raw:?}"))
}

fn refuse(raw: &str, expected: &str) -> DomainError {
    wire_err(format!("reference {raw:?}"), expected)
}

/// A work plane, an origin plane, or a planar face with or without its prefix.
pub(crate) fn plane_link(raw: &str) -> Result<WorkPlaneReference, DomainError> {
    if let Ok(plane) = plane_ref(raw) {
        return Ok(plane);
    }
    surface_link(raw).map(|surface| WorkPlaneReference::Face(surface.face))
}

pub(crate) fn surface_link(raw: &str) -> Result<WorkPlaneSurfaceReference, DomainError> {
    let face = WorkPlaneFaceReference::new(entity_key(raw, "face")?);
    let face = face.map_err(|cause| refuse(raw, &format!("a face: {cause}")))?;
    Ok(WorkPlaneSurfaceReference { face })
}

pub(crate) fn edge_key_link(raw: &str) -> Result<WorkPlaneTopologyRef, DomainError> {
    let edge = WorkPlaneTopologyRef::edge(entity_key(raw, "edge")?);
    edge.map_err(|cause| refuse(raw, &format!("an edge: {cause}")))
}

pub(crate) fn line_link(raw: &str) -> Result<WorkPlaneEdgeReference, DomainError> {
    Ok(match axis_ref(raw) {
        Ok(WorkAxisReference::OriginX) => WorkPlaneEdgeReference::OriginX,
        Ok(WorkAxisReference::OriginY) => WorkPlaneEdgeReference::OriginY,
        Ok(WorkAxisReference::OriginZ) => WorkPlaneEdgeReference::OriginZ,
        Ok(WorkAxisReference::Feature(id)) => WorkPlaneEdgeReference::WorkAxis(id),
        Err(_) => WorkPlaneEdgeReference::TopologyEdge(edge_key_link(raw)?),
    })
}

pub(crate) fn vertex_link(raw: &str) -> Result<WorkPlaneVertexReference, DomainError> {
    match point_ref(raw) {
        Ok(WorkPointReference::Origin) => return Ok(WorkPlaneVertexReference::Origin),
        Ok(WorkPointReference::Feature(id)) => return Ok(WorkPlaneVertexReference::WorkPoint(id)),
        Err(_) => {}
    }
    vertex_key_link(raw).map(WorkPlaneVertexReference::TopologyVertex)
}

pub(crate) fn vertex_key_link(raw: &str) -> Result<WorkPlaneTopologyRef, DomainError> {
    let vertex = WorkPlaneTopologyRef::vertex(entity_key(raw, "vertex")?);
    vertex.map_err(|cause| refuse(raw, &format!("a point or a vertex: {cause}")))
}

pub(crate) fn edge_text(edge: &WorkPlaneTopologyRef) -> String {
    format!("edge:{}", hex_key(edge.key()))
}

pub(crate) fn surface_text(surface: &WorkPlaneSurfaceReference) -> String {
    format!("face:{}", hex_key(surface.face.key()))
}

pub(crate) fn line_text(line: &WorkPlaneEdgeReference) -> String {
    match line {
        WorkPlaneEdgeReference::OriginX => format_axis_ref(WorkAxisReference::OriginX),
        WorkPlaneEdgeReference::OriginY => format_axis_ref(WorkAxisReference::OriginY),
        WorkPlaneEdgeReference::OriginZ => format_axis_ref(WorkAxisReference::OriginZ),
        WorkPlaneEdgeReference::WorkAxis(id) => format_axis_ref(WorkAxisReference::Feature(*id)),
        WorkPlaneEdgeReference::TopologyEdge(edge) => edge_text(edge),
    }
}

pub(crate) fn vertex_text(vertex: &WorkPlaneVertexReference) -> String {
    match vertex {
        WorkPlaneVertexReference::Origin => format_point_ref(WorkPointReference::Origin),
        WorkPlaneVertexReference::WorkPoint(id) => {
            format_point_ref(WorkPointReference::Feature(*id))
        }
        WorkPlaneVertexReference::TopologyVertex(vertex) => {
            format!("vertex:{}", hex_key(vertex.key()))
        }
    }
}

/// The references of a work feature in the order of the API, each with its selector in the panel.
pub(crate) type SelectorRefs = Vec<(&'static str, String)>;

pub(crate) fn line_selection(line: &WorkPlaneEdgeReference) -> (&'static str, String) {
    let selector = match line {
        WorkPlaneEdgeReference::TopologyEdge(_) => "edge",
        _ => "axis",
    };
    (selector, line_text(line))
}

pub(crate) fn ref_texts(refs: SelectorRefs) -> Vec<String> {
    refs.into_iter().map(|(_, text)| text).collect()
}

/// The panel values that show these references.
pub(crate) fn selector_values(refs: SelectorRefs) -> InitialPanelValues {
    let mut shown: BTreeMap<&str, Vec<String>> = BTreeMap::new();
    for (selector, text) in refs {
        shown.entry(selector).or_default().push(text);
    }
    let shown = shown.into_iter();
    shown
        .map(|(id, items)| (id.to_owned(), sel_val(items)))
        .collect()
}

/// The new references of an edit, which replace all references of the feature.
pub(crate) fn edited_refs(request: &EditFeatureArgs) -> Result<Vec<String>, DomainError> {
    let scalars = request.scalars.as_deref().unwrap_or_default();
    match request.args.0.as_ref() {
        Some(args) if scalars.is_empty() && args.get("refs").is_some() => {
            json_str_list(args, "refs")
        }
        args => Err(wire_err(
            format!("edit of a work feature, args {args:?}, scalars {scalars:?}"),
            "args with refs and no scalar",
        )),
    }
}
