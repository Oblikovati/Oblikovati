// SPDX-License-Identifier: GPL-2.0-only
//! The evaluated features of an assembly in the replies of the host (#4428).

use crate::{session::OpenDocument, types::WorkspaceError, workspace_state::WorkspaceState};
use oblikovati_api::Error;
use oblikovati_assembly::{AssemblyLoadMode, EvaluatedAssembly};
use oblikovati_foundation::DocumentId;
use oblikovati_part::EvaluatedPart;
use serde_json::Value;
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

/// The assembly with all its parts as its features leave them.
pub(super) fn evaluated(
    ws: &mut WorkspaceState,
    assembly: DocumentId,
) -> Result<Arc<EvaluatedAssembly>, WorkspaceError> {
    let evaluated = ws.evaluate_assembly(assembly)?;
    if evaluated.load_mode() == AssemblyLoadMode::Express {
        return Err(WorkspaceError::Invalid(format!(
            "assembly {}: is in Express mode, expected a fully loaded assembly",
            assembly.raw()
        )));
    }
    Ok(evaluated)
}

/// The parts that features changed, by their path of identities such as "2/1". It is empty when
/// no assembly in the tree has an active feature: then each part has the shape of its document.
pub(super) fn machined_parts(
    ws: &mut WorkspaceState,
    assembly: DocumentId,
) -> Result<BTreeMap<String, Arc<EvaluatedPart>>, WorkspaceError> {
    if !tree_has_features(ws, assembly, &mut BTreeSet::new()) {
        return Ok(BTreeMap::new());
    }
    let evaluated = evaluated(ws, assembly)?;
    let parts = evaluated.occurrences().iter().map(|placed| {
        let path = placed.occurrence_path.iter().map(u64::to_string);
        let path: Vec<String> = path.collect();
        (path.join("/"), Arc::clone(&placed.part))
    });
    Ok(parts.collect())
}

fn tree_has_features(
    ws: &WorkspaceState,
    assembly: DocumentId,
    visited: &mut BTreeSet<DocumentId>,
) -> bool {
    if !visited.insert(assembly) {
        return false;
    }
    let session = ws.document(assembly).and_then(OpenDocument::as_assembly);
    let Some(session) = session else {
        return false;
    };
    let mut rows = session.document().occurrences().iter();
    session.document().has_active_features()
        || rows.any(|row| {
            let source = ws.dependencies.source_of(assembly, &row.component);
            source.is_some_and(|source| tree_has_features(ws, source, visited))
        })
}

/// Put the reason for each failed feature in the field `health` of a reply with features.
pub(super) fn with_health(
    ws: &mut WorkspaceState,
    assembly: DocumentId,
    reply: Vec<u8>,
) -> Result<Vec<u8>, Error> {
    let session = ws
        .require_assembly(assembly)
        .map_err(|cause| Error(cause.to_string()))?;
    if !session.document().has_active_features() {
        return Ok(reply);
    }
    let mut value: Value =
        serde_json::from_slice(&reply).map_err(|cause| Error(cause.to_string()))?;
    let evaluated = evaluated(ws, assembly);
    apply_health(&mut value, &evaluated);
    serde_json::to_vec(&value).map_err(|cause| Error(cause.to_string()))
}

fn apply_health(
    value: &mut Value,
    evaluated: &Result<std::sync::Arc<EvaluatedAssembly>, WorkspaceError>,
) {
    for row in feature_rows(value) {
        let Some(id) = row["id"].as_u64() else {
            continue;
        };
        let reason = match evaluated {
            Ok(evaluated) => evaluated.feature_failure(id).map(str::to_owned),
            Err(cause) => Some(cause.to_string()),
        };
        if let Some(reason) = reason {
            row["health"] = reason.into();
        }
    }
}

fn feature_rows(reply: &mut Value) -> Vec<&mut Value> {
    let Some(fields) = reply.as_object_mut() else {
        return Vec::new();
    };
    let mut rows = Vec::new();
    for (name, field) in fields {
        match (name.as_str(), field) {
            ("features", Value::Array(all)) => rows.extend(all),
            ("feature", row) => rows.push(row),
            _ => {}
        }
    }
    rows
}
