// SPDX-License-Identifier: GPL-2.0-only
//! Make or change a part feature from the panel of the active tool.
use crate::{
    derived_sources::LoadedSource, types::WorkspaceError, workspace_state::WorkspaceState,
};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{DatumFeatureId, DocumentId, FeatureId};
use oblikovati_part::{PartDocument, PartEvaluationService, PartFeatureKind, PartFeatureSlice};
use std::collections::BTreeMap;

pub(crate) fn commit_part_feature_create(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    command_id: &str,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
    source: Option<LoadedSource>,
) -> Result<String, WorkspaceError> {
    let mut kinds = PartFeatureKind::ALL.iter();
    let kind = kinds.find(|kind| kind.command_id() == command_id);
    let kind = kind.ok_or_else(|| {
        let expected = "expected a tool that makes a part feature";
        WorkspaceError::Invalid(format!("commit {command_id:?}: {expected}"))
    })?;
    let mut eval = PartEvaluationService::new();
    state.edit_part(doc_id, format!("Create {}", spec.title), |doc| {
        register(doc, source);
        PartFeatureSlice::new(*kind).create_from_panel(doc, &mut eval, values)
    })?;
    state.evaluate_part(doc_id)?;
    Ok(format!("Created {}", spec.title))
}

pub(crate) fn commit_part_feature_edit(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    target_id: FeatureId,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
    source: Option<LoadedSource>,
) -> Result<String, WorkspaceError> {
    let done = format!("Updated {}", spec.title);
    // Without a change there must be no new step in the undo history.
    if state.edit_feature_tool(doc_id, target_id)?.commit_values() == *values {
        return Ok(done);
    }
    let id = DatumFeatureId(target_id.raw());
    let mut eval = PartEvaluationService::new();
    state.edit_part(doc_id, format!("Edit {}", spec.title), |doc| {
        register(doc, source);
        PartFeatureSlice::edit_from_panel(doc, &mut eval, id, values)
    })?;
    state.evaluate_part(doc_id)?;
    Ok(done)
}

/// The source of a derived part is in the same undo step as its feature.
fn register(doc: &mut PartDocument, source: Option<LoadedSource>) {
    if let Some((path, part)) = source {
        doc.register_derived_source(path, &part);
    }
}
