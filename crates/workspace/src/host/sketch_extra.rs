// SPDX-License-Identifier: GPL-2.0-only
//! Routing of all 60 extended 2D sketch and exchange wire endpoints on `WorkspaceHost`.

use super::{
    sketch::{active_part, active_part_id},
    sketch_brep_projection::prepare_brep_projection_state,
};
use crate::{open_document::OpenDocument, workspace_state::WorkspaceState};
use oblikovati_api::{Error, wire::SketchDependent};
use oblikovati_foundation::{Document, DocumentId, DomainError, FeatureReadKey};
use oblikovati_part::PartDocument;
use oblikovati_sketch::{SketchToolSlice, SketchWireSession};
use std::collections::BTreeMap;

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if !SketchToolSlice::EXTRA_WIRE_METHODS.contains(&method) {
        return None;
    }
    Some(dispatch_extra(ws, method, request))
}

fn dispatch_extra(ws: &mut WorkspaceState, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
    let doc_id = active_part_id(ws)?;
    let mut session = clone_wire_session(ws, doc_id);
    prepare_brep_projection_state(ws, doc_id, &mut session, method, request);
    let mut staged = active_part(ws)?.clone();
    let reply = run_with_document_context(&mut staged, &mut session, method, request)
        .map_err(|e| Error(e.to_string()))?;
    let query = SketchToolSlice::DOCUMENT_QUERY_METHODS.contains(&method);
    if !query {
        keep_staged(ws, doc_id, method, staged)?;
    }
    ws.session_scalars
        .sketch
        .sketch_wire_sessions
        .insert(doc_id, session);
    Ok(reply)
}

fn clone_wire_session(ws: &WorkspaceState, doc_id: DocumentId) -> SketchWireSession {
    ws.session_scalars
        .sketch
        .sketch_wire_sessions
        .get(&doc_id)
        .cloned()
        .unwrap_or_default()
}

/// The API changes the visibility of the formats without an undo step (#4426), but the document has
/// it, thus the view and the command Show Format read the same state (#4430).
fn keep_staged(
    ws: &mut WorkspaceState,
    doc_id: DocumentId,
    label: &str,
    staged: PartDocument,
) -> Result<(), Error> {
    let before = active_part(ws)?;
    if !same_document_state(before, &staged) {
        return commit_staged(ws, doc_id, label, staged);
    }
    let shown = staged.sketches().show_format();
    if before.sketches().show_format() == shown {
        return Ok(());
    }
    if let Some(OpenDocument::Part(part)) = ws.documents.get_mut(&doc_id) {
        part.sync_derived_in_place(|part| *part = staged);
    }
    Ok(())
}

fn commit_staged(
    ws: &mut WorkspaceState,
    doc_id: DocumentId,
    label: &str,
    staged: PartDocument,
) -> Result<(), Error> {
    ws.edit_part(doc_id, label, |doc| {
        *doc = staged;
        Ok(())
    })
    .map(drop)
    .map_err(|e| Error(e.to_string()))
}

/// A request that changes only the session must not add an undo step or delete the redo steps
/// (#4426). A new reservation counts as a change, because the session can hold the new identity.
pub(super) fn same_document_state(before: &PartDocument, after: &PartDocument) -> bool {
    let mark = |doc: &PartDocument| doc.base().reservations().high_water();
    before.sketches().same_evaluated_state(after.sketches())
        && before.parameters().same_evaluated_state(after.parameters())
        && before.sketch_settings() == after.sketch_settings()
        && mark(before) == mark(after)
}

fn run_with_document_context(
    doc: &mut PartDocument,
    session: &mut SketchWireSession,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, DomainError> {
    let (units, settings) = prepare_session_context(doc, session);
    let mut added = Vec::new();
    let reply = doc.edit_sketches_and_parameters(|sketches, params, alloc, guid| {
        let out = run_slice_dispatch(sketches, alloc, guid, units, session, method, request)?;
        added = stage_added_parameters(params, session)?;
        Ok(out)
    })?;
    apply_host_parameter_mutations(doc, session, &added)?;
    if *session.settings() != settings {
        doc.set_sketch_settings(session.settings().clone());
    }
    Ok(reply)
}

fn prepare_session_context(
    doc: &PartDocument,
    session: &mut SketchWireSession,
) -> (
    oblikovati_foundation::UnitsOfMeasure,
    oblikovati_api::types::SketchSettings,
) {
    let units = doc.parameters().units().clone();
    let settings = doc.sketch_settings();
    session.set_settings(settings.clone());
    session.set_host_state(doc.parameters().clone(), collect_feature_dependents(doc));
    (units, settings)
}

fn stage_added_parameters(
    params: &mut oblikovati_parameters::ParameterSheet,
    session: &mut SketchWireSession,
) -> Result<Vec<(u64, String, String)>, DomainError> {
    let mut out = Vec::new();
    for (pid, name, expr, _dim) in session.take_added_parameters() {
        if params.get(pid).is_none() {
            params
                .insert_expression(pid, &name, oblikovati_api::types::MODEL_PARAM, &expr)
                .map_err(|e| validation_error("autoDimension", e.to_string()))?;
        }
        out.push((pid, name, expr));
    }
    Ok(out)
}

fn collect_feature_dependents(doc: &PartDocument) -> BTreeMap<u64, Vec<SketchDependent>> {
    let mut map: BTreeMap<u64, Vec<SketchDependent>> = BTreeMap::new();
    for feat in doc.features().features() {
        record_feature_sketch_reads(feat, &mut map);
    }
    map
}

fn record_feature_sketch_reads(
    feat: &oblikovati_part::AuthoredFeature<oblikovati_part::PartFeatureDefinition>,
    map: &mut BTreeMap<u64, Vec<SketchDependent>>,
) {
    for key in feat.reads().keys() {
        if let FeatureReadKey::Sketch(sk_id) = *key {
            map.entry(sk_id).or_default().push(SketchDependent {
                id: feat.id().0,
                name: feat.name().to_owned(),
                kind: feat.definition().kind().to_owned(),
            });
        }
    }
}

fn apply_host_parameter_mutations(
    doc: &mut PartDocument,
    session: &mut SketchWireSession,
    added_params: &[(u64, String, String)],
) -> Result<(), DomainError> {
    for (param_id, expr) in session.take_updated_expressions() {
        if let Some(param) = doc.parameters().get(param_id) {
            let name = param.name.clone();
            doc.set_parameter_expression(&name, &expr)?;
        }
    }
    for (param_id, name, expr) in added_params {
        doc.register_allocated_model_parameter(*param_id, name, expr)?;
    }
    Ok(())
}

pub(super) fn run_slice_dispatch(
    sketches: &mut oblikovati_sketch::DocumentSketches,
    alloc: &mut oblikovati_foundation::RecipeIdAllocator,
    guid: oblikovati_foundation::DocumentGuid,
    units: oblikovati_foundation::UnitsOfMeasure,
    session: &mut SketchWireSession,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, DomainError> {
    SketchToolSlice::dispatch_extra_wire(sketches, alloc, guid, units, session, method, request)
        .unwrap_or_else(|| {
            Err(Error(format!(
                "method {method:?}: expected a supported sketch wire method"
            )))
        })
        .map_err(|e| validation_error(method, e.0))
}

fn validation_error(subject: &str, expected: String) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected,
    }
}
