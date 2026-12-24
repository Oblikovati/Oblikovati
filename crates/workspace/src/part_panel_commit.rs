// SPDX-License-Identifier: GPL-2.0-only
//! Make or change a part feature from the panel of the active tool.
use crate::{
    derived_sources::LoadedSource, types::WorkspaceError, workspace_state::WorkspaceState,
};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec, ToolLaunchMode};
use oblikovati_foundation::{DatumFeatureId, DocumentId, DomainError, FeatureId};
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
    let mut eval = PartEvaluationService::new();
    if feature_kind(command_id).is_none() {
        let expected = "expected a tool that makes a part feature";
        let subject = format!("commit {command_id:?}: {expected}");
        return Err(WorkspaceError::Invalid(subject));
    }
    let way = (command_id, ToolLaunchMode::Create);
    state.edit_part(doc_id, format!("Create {}", spec.title), |doc| {
        change_part(doc, &mut eval, way, values, source)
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
    // The title of the panel is "Edit Shell".
    let label = spec.title.trim_start_matches("Edit ");
    let done = format!("Updated {label}");
    // Without a change there must be no new step in the undo history.
    if state.edit_feature_tool(doc_id, target_id)?.commit_values() == *values {
        return Ok(done);
    }
    let mut eval = PartEvaluationService::new();
    let way = ("", ToolLaunchMode::Edit { target_id });
    state.edit_part(doc_id, format!("Edit {label}"), |doc| {
        change_part(doc, &mut eval, way, values, source)
    })?;
    state.evaluate_part(doc_id)?;
    Ok(done)
}

/// The kind of feature that a command makes; an editor and a sketch tool make none.
pub(crate) fn feature_kind(command: &str) -> Option<PartFeatureKind> {
    let mut kinds = PartFeatureKind::ALL.iter().copied();
    kinds.find(|kind| kind.command_id() == command)
}

/// Make or change the feature of a panel in `doc`; the commit and the preview both use this.
pub(crate) fn change_part(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (command, mode): (&str, ToolLaunchMode),
    values: &BTreeMap<String, PanelValue>,
    source: Option<LoadedSource>,
) -> Result<(), DomainError> {
    register(doc, source);
    if let ToolLaunchMode::Edit { target_id } = mode {
        let id = DatumFeatureId(target_id.raw());
        return PartFeatureSlice::edit_from_panel(doc, eval, id, values).map(drop);
    }
    let kind = feature_kind(command).ok_or_else(|| DomainError::Validation {
        subject: format!("command {command:?}"),
        expected: "a tool that makes a part feature".into(),
    })?;
    let slice = PartFeatureSlice::new(kind);
    slice.create_from_panel(doc, eval, values).map(drop)
}

/// The source of a derived part is in the same undo step as its feature.
fn register(doc: &mut PartDocument, source: Option<LoadedSource>) {
    if let Some((path, part)) = source {
        doc.register_derived_source(path, &part);
    }
}
