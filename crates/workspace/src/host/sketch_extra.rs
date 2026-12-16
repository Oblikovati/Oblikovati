// SPDX-License-Identifier: GPL-2.0-only
//! Routing of all 60 extended 2D sketch and exchange wire endpoints on `WorkspaceHost`.

use super::sketch::active_part_id;
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::SketchDependent};
use oblikovati_foundation::{DomainError, FeatureReadKey};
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
    let mut session = ws
        .sketch_wire_sessions
        .get(&doc_id)
        .cloned()
        .unwrap_or_default();
    let (reply, _) = ws
        .edit_part(doc_id, method, |doc| {
            run_with_document_context(doc, &mut session, method, request)
        })
        .map_err(|e| Error(e.to_string()))?;
    ws.sketch_wire_sessions.insert(doc_id, session);
    Ok(reply)
}

fn run_with_document_context(
    doc: &mut PartDocument,
    session: &mut SketchWireSession,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, DomainError> {
    let units = doc.parameters().units().clone();
    session.set_host_state(doc.parameters().clone(), collect_feature_dependents(doc));
    let reply = doc.edit_sketches(|sketches, alloc, guid| {
        run_slice_dispatch(sketches, alloc, guid, units, session, method, request)
    })?;
    apply_host_parameter_mutations(doc, session)?;
    Ok(reply)
}

fn collect_feature_dependents(doc: &PartDocument) -> BTreeMap<u64, Vec<SketchDependent>> {
    let mut map: BTreeMap<u64, Vec<SketchDependent>> = BTreeMap::new();
    for feat in doc.features().features() {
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
    map
}

fn apply_host_parameter_mutations(
    doc: &mut PartDocument,
    session: &mut SketchWireSession,
) -> Result<(), DomainError> {
    for (param_id, expr) in session.take_updated_expressions() {
        if let Some(param) = doc.parameters().get(param_id) {
            let name = param.name.clone();
            doc.set_parameter_expression(&name, &expr)?;
        }
    }
    for (_param_id, name, expr, _dim) in session.take_added_parameters() {
        if doc.parameters().find(&name).is_none() {
            let _ = doc.add_model_parameter(&expr);
        }
    }
    Ok(())
}

fn run_slice_dispatch(
    sketches: &mut oblikovati_sketch::DocumentSketches,
    alloc: &mut oblikovati_foundation::RecipeIdAllocator,
    guid: oblikovati_foundation::DocumentGuid,
    units: oblikovati_foundation::UnitsOfMeasure,
    session: &mut SketchWireSession,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, DomainError> {
    let result = SketchToolSlice::dispatch_extra_wire(
        sketches, alloc, guid, units, session, method, request,
    )
    .ok_or_else(|| DomainError::Validation {
        subject: method.into(),
        expected: "supported sketch wire method".into(),
    })?;
    result.map_err(|e| DomainError::Validation {
        subject: method.into(),
        expected: e.0,
    })
}
