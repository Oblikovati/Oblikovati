// SPDX-License-Identifier: GPL-2.0-only
//! Part feature, datum, B-Rep, work-surface, and body wire routing for [`crate::WorkspaceHost`].

use super::encode_wire_reply;
use crate::{session::OpenDocument, workspace::Workspace};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{PartFeatureKind, PartFeatureSlice};
use oblikovati_storage::DocumentFiles;

pub(super) const METHODS: &[&str] = &[
    METHOD_FEATURES_LIST,
    METHOD_FEATURES_ADD,
    METHOD_FEATURES_GET,
    METHOD_FEATURES_EDIT,
    METHOD_WORK_PLANES_CREATE,
    METHOD_WORK_PLANES_REDEFINE,
    METHOD_WORK_PLANES_LIST,
    METHOD_WORK_AXES_CREATE,
    METHOD_WORK_AXES_LIST,
    METHOD_WORK_POINTS_CREATE,
    METHOD_WORK_POINTS_LIST,
    METHOD_BODY_LIST,
    METHOD_BODY_DELETE,
    METHOD_BODY_PHYSICAL_PROPS,
    METHOD_BREP_LIST,
    METHOD_BREP_CREATE_PRIMITIVE,
    METHOD_BREP_CREATE_FROM_DEFINITION,
    METHOD_BREP_DESCRIBE,
    METHOD_BREP_DELETE,
    METHOD_WORK_SURFACES_LIST,
    METHOD_MODEL_REFERENCE_KEYS,
    METHOD_SKETCH_PROJECT_CUT_EDGES,
];

pub(super) fn try_dispatch<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method == METHOD_FEATURES_LIST {
        return Some(features_list());
    }
    if method == METHOD_BODY_PHYSICAL_PROPS {
        return Some(body_properties(ws));
    }
    if METHODS.contains(&method) {
        return Some(dispatch_part_slice(ws, method, request));
    }
    None
}

fn features_list() -> Result<Vec<u8>, Error> {
    let kinds: Vec<FeatureKindInfo> = PartFeatureKind::ALL
        .iter()
        .map(|k| FeatureKindInfo {
            kind: k.label().to_ascii_lowercase(),
            summary: k.label().to_owned(),
            ..FeatureKindInfo::default()
        })
        .collect();
    encode_wire_reply(&ListFeatureKindsResult { kinds: Some(kinds) })
}

fn body_properties<F: DocumentFiles>(ws: &mut Workspace<F>) -> Result<Vec<u8>, Error> {
    let id = active_part_id(ws)?;
    let evaluated = ws.evaluate_part(id).map_err(|e| Error(e.to_string()))?;
    let volumes = evaluated
        .all_body_volumes()
        .map_err(|e| Error(e.to_string()))?;
    let total_volume: f64 = volumes.iter().map(|(_, _, v)| *v).sum();
    let area: f64 = evaluated
        .assembly_body_summaries()
        .map(|rows| rows.iter().map(|r| r.properties.area).sum())
        .unwrap_or(0.0);
    encode_wire_reply(&serde_json::json!({
        "bodyCount": volumes.len(),
        "volume": total_volume,
        "surfaceArea": area,
    }))
}

fn dispatch_part_slice<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let id = active_part_id(ws)?;
    let json = request_str(request)?;
    let mut candidate = clone_active_part(ws, id)?;
    let svc = ws.part_service_mut(id);
    let reply = PartFeatureSlice::dispatch_wire(&mut candidate, svc, method, json)
        .map_err(|e| Error(e.to_string()))?;
    if is_mutating_part_method(method) {
        commit_part_candidate(ws, id, method, candidate)?;
    }
    Ok(reply.into_bytes())
}

fn clone_active_part<F: DocumentFiles>(
    ws: &Workspace<F>,
    id: DocumentId,
) -> Result<oblikovati_part::PartDocument, Error> {
    ws.document(id)
        .and_then(OpenDocument::as_part)
        .map(|s| s.document().clone())
        .ok_or_else(|| Error("part: active document must be a Part".into()))
}

fn commit_part_candidate<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    id: DocumentId,
    method: &str,
    candidate: oblikovati_part::PartDocument,
) -> Result<(), Error> {
    ws.edit_part(id, method, |doc| {
        *doc = candidate;
        Ok(())
    })
    .map_err(|e| Error(e.to_string()))?;
    Ok(())
}

fn is_mutating_part_method(method: &str) -> bool {
    matches!(
        method,
        METHOD_FEATURES_ADD
            | METHOD_FEATURES_EDIT
            | METHOD_BODY_DELETE
            | METHOD_WORK_PLANES_CREATE
            | METHOD_WORK_PLANES_REDEFINE
            | METHOD_WORK_AXES_CREATE
            | METHOD_WORK_POINTS_CREATE
            | METHOD_SKETCH_PROJECT_CUT_EDGES
    )
}

fn active_part_id<F: DocumentFiles>(ws: &Workspace<F>) -> Result<DocumentId, Error> {
    let id = ws
        .active_document_id()
        .ok_or_else(|| Error("part: no active document".into()))?;
    if ws.document(id).and_then(OpenDocument::as_part).is_none() {
        return Err(Error("part: active document must be a Part".into()));
    }
    Ok(id)
}

fn request_str(request: &[u8]) -> Result<&str, Error> {
    if request.is_empty() {
        return Ok("{}");
    }
    std::str::from_utf8(request).map_err(|e| Error(format!("invalid UTF-8 wire JSON: {e}")))
}
