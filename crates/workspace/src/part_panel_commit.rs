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
    if feature_kind(command_id).is_none() {
        return Err(WorkspaceError::Invalid(format!(
            "commit {command_id:?}: expected a tool that makes a part feature"
        )));
    }
    let way = (command_id, ToolLaunchMode::Create);
    let label = format!("Create {}", spec.title);
    apply_part_commit(state, doc_id, label, way, values, source)?;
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
    if state.edit_feature_tool(doc_id, target_id)?.commit_values() == *values {
        return Ok(done);
    }
    let way = ("", ToolLaunchMode::Edit { target_id });
    apply_part_commit(state, doc_id, format!("Edit {label}"), way, values, source)?;
    Ok(done)
}

fn apply_part_commit(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    label: String,
    way: (&str, ToolLaunchMode),
    values: &BTreeMap<String, PanelValue>,
    source: Option<LoadedSource>,
) -> Result<(), WorkspaceError> {
    let mut eval = PartEvaluationService::new();
    state.edit_part(doc_id, label, |doc| {
        change_part(doc, &mut eval, way, values, source)
    })?;
    state.evaluate_part(doc_id)?;
    Ok(())
}

pub(crate) fn give_parameters(
    state: &mut WorkspaceState,
    document: DocumentId,
    feature: FeatureId,
) -> Result<(), WorkspaceError> {
    let mut eval = PartEvaluationService::new();
    let id = DatumFeatureId(feature.raw());
    state.edit_part(document, "Make Size Parameters", |doc| {
        PartFeatureSlice::give_parameters(doc, &mut eval, id)
    })?;
    state.evaluate_part(document).map(drop)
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

/// The reason why the values of a panel describe no feature in `doc`, which is a copy.
pub(crate) fn refused_values(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    (command, mode): (&str, ToolLaunchMode),
    values: &BTreeMap<String, PanelValue>,
    source: Option<LoadedSource>,
) -> Option<String> {
    register(doc, source);
    let refusal = match mode {
        ToolLaunchMode::Edit { target_id } => {
            PartFeatureSlice::edit_refusal(doc, eval, DatumFeatureId(target_id.raw()), values)
        }
        ToolLaunchMode::Create => {
            let slice = PartFeatureSlice::new(feature_kind(command)?);
            slice.panel_refusal(doc, eval, values)
        }
    };
    refusal.map(|cause| cause.to_string())
}

/// The source of a derived part is in the same undo step as its feature.
fn register(doc: &mut PartDocument, source: Option<LoadedSource>) {
    if let Some((path, part)) = source {
        doc.register_derived_source(path, &part);
    }
}
