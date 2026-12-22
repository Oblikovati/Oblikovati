// SPDX-License-Identifier: GPL-2.0-only
//! Make a part feature from the panel of the active tool.
use crate::{
    standalone_panel_tool::{
        expr_value, insert_selector_arg, scalar_create_arg, wire_add_kind_for_command,
    },
    types::WorkspaceError,
    workspace_state::WorkspaceState,
    workspace_tool_commit::eval_quantity_for_edit,
};
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DocumentId;
use oblikovati_part::{PartDocument, PartFeatureKind, PartFeatureSlice};
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

pub(crate) fn commit_part_feature_create(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    command_id: &str,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    if let Some(message) = create_from_panel(state, doc_id, command_id, spec, values)? {
        return Ok(message);
    }
    let Some(feature_kind) = wire_add_kind_for_command(command_id) else {
        return Ok(format!("Committed {command_id}"));
    };
    let args_obj = build_create_args(state, doc_id, spec, values)?;
    let payload = serde_json::to_string(&json!({
        "kind": feature_kind,
        "args": args_obj,
    }))
    .map_err(|e| WorkspaceError::Codec(e.to_string()))?;
    let mut temp_eval = oblikovati_part::PartEvaluationService::new();
    let (_, _) = state.edit_part(doc_id, format!("Create {}", spec.title), |doc| {
        PartFeatureSlice::dispatch_wire(doc, &mut temp_eval, METHOD_FEATURES_ADD, &payload)
    })?;
    let _ = state.evaluate_part(doc_id)?;
    Ok(format!("Created {}", spec.title))
}

/// Make the feature through its panel request; `None` when the tool has none yet.
fn create_from_panel(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    command_id: &str,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Result<Option<String>, WorkspaceError> {
    let mut kinds = PartFeatureKind::ALL.iter();
    let Some(kind) = kinds.find(|kind| kind.command_id() == command_id) else {
        return Ok(None);
    };
    let slice = PartFeatureSlice::new(*kind);
    if !slice.has_panel_request() {
        return Ok(None);
    }
    let mut eval = oblikovati_part::PartEvaluationService::new();
    state.edit_part(doc_id, format!("Create {}", spec.title), |doc| {
        slice.create_from_panel(doc, &mut eval, values)
    })?;
    state.evaluate_part(doc_id)?;
    Ok(Some(format!("Created {}", spec.title)))
}

fn build_create_args(
    state: &WorkspaceState,
    doc_id: DocumentId,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Result<Value, WorkspaceError> {
    let doc = state
        .require_document(doc_id)?
        .as_part()
        .ok_or_else(|| WorkspaceError::Invalid("create feature: expected a Part document".into()))?
        .document();
    let mut map = Map::new();
    for control in spec.sections.iter().flat_map(|s| &s.controls) {
        insert_create_arg(doc, control, values, &mut map)?;
    }
    if !map.contains_key("sketch")
        && let Some(sketch_id) = resolve_create_sketch_id(doc, values)
    {
        map.insert("sketch".into(), json!(sketch_id));
    }
    if !map.contains_key("name") {
        let next_idx = doc.features().features().len() + 1;
        map.insert("name".into(), json!(format!("{}{}", spec.title, next_idx)));
    }
    Ok(Value::Object(map))
}

fn resolve_create_sketch_id(
    doc: &PartDocument,
    values: &BTreeMap<String, PanelValue>,
) -> Option<u64> {
    let selected = match values.get("profiles") {
        Some(PanelValue::Selection(items)) => items.as_slice(),
        _ => &[],
    };
    selected
        .iter()
        .filter_map(|tag| tag.strip_prefix("sketch:")?.parse::<u64>().ok())
        .find(|id| doc.sketches().sketches().iter().any(|sk| sk.id().0 == *id))
        .or_else(|| doc.sketches().sketches().first().map(|sk| sk.id().0))
}

fn insert_create_arg(
    doc: &PartDocument,
    control: &PanelControlSpec,
    values: &BTreeMap<String, PanelValue>,
    out: &mut Map<String, Value>,
) -> Result<(), WorkspaceError> {
    if let PanelControlSpec::QuantityInput {
        id,
        dimension,
        expression,
        ..
    } = control
    {
        let raw = expr_value(values, id).unwrap_or_else(|| expression.clone());
        let _validated = eval_quantity_for_edit(doc, id, *dimension, &raw)?;
        out.insert(id.clone(), json!(raw));
        return Ok(());
    }
    insert_non_quantity_create_arg(control, values, out);
    Ok(())
}

fn insert_non_quantity_create_arg(
    control: &PanelControlSpec,
    values: &BTreeMap<String, PanelValue>,
    out: &mut Map<String, Value>,
) {
    if let PanelControlSpec::Selector { id, max_count, .. } = control {
        return insert_selector_arg(id, *max_count, values, out, false);
    }
    if let Some((id, value)) = scalar_create_arg(control, values) {
        out.insert(id.to_owned(), value);
    }
}
