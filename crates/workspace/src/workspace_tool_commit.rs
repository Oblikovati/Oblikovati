// SPDX-License-Identifier: GPL-2.0-only
//! Single authoritative interactive-tool execution and transactional `Workspace` commit path
//! backing `PropertyPanelEvent::Ok`, `PropertyPanelEvent::Apply`, and `CommandRepl` commits.

use crate::{types::WorkspaceError, workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::wire::{
    CommandLineResult, EditFeatureArgs, METHOD_FEATURES_ADD, METHOD_FEATURES_EDIT,
    PlaceOccurrenceArgs, ScalarEdit, SubmitCommandLineArgs, featureargs,
};
use oblikovati_assembly::AssemblyCommandSlice;
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode,
    ToolStepOutcome,
};
use oblikovati_drawing::DrawingCommandSlice;
use oblikovati_foundation::{Dimension, DocumentId, DocumentKind, DomainError, FeatureId};
use oblikovati_part::{PartDocument, PartFeatureSlice};
use oblikovati_storage::DocumentFiles;
use serde_json::{Map, Value, json};
use std::collections::BTreeMap;

impl<F: DocumentFiles> Workspace<F> {
    /// Install a hydrated Edit tool for `feature_id` into `CommandRepl` as the single active tool.
    pub fn edit_feature_in_repl(
        &mut self,
        doc_id: DocumentId,
        feature_id: FeatureId,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        let tool = self.state.edit_feature_tool(doc_id, feature_id)?;
        let spec = tool.panel_spec();
        let _ = self.state.repl.install_tool(tool);
        Ok(spec)
    }

    /// Install a Create or Edit tool for `command_id` into `CommandRepl` as the single active tool.
    pub fn start_command_in_repl(
        &mut self,
        command_id: &str,
        mode: ToolLaunchMode,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        let tool = self.state.start_command_tool(command_id, mode)?;
        let spec = tool.panel_spec();
        let _ = self.state.repl.install_tool(tool);
        Ok(spec)
    }

    /// Apply one Property Panel field edit to the single active tool owned by `CommandRepl`.
    pub fn edit_active_tool_field(
        &mut self,
        field_id: &str,
        value: PanelValue,
    ) -> CommandLineResult {
        self.state.repl.apply_panel_edit(field_id, value)
    }

    /// Submit a command line to `CommandRepl` and transactionally commit any completed tool.
    pub fn submit_command_line(&mut self, line: &str) -> CommandLineResult {
        let mut res = self.state.repl.submit(&SubmitCommandLineArgs {
            line: line.to_owned(),
        });
        let Some(tool) = self.state.repl.take_pending_commit() else {
            return res;
        };
        match commit_tool_into_state(&mut self.state, tool.as_ref()) {
            Ok(msg) => {
                self.state.repl.record_commit_message(&msg);
                res
            }
            Err(err) => {
                let reason = err.to_string();
                self.state.repl.restore_active_tool(tool);
                self.state.repl.record_rejection(&reason);
                res.error = reason;
                res.awaiting = true;
                res
            }
        }
    }

    /// Validate and transactionally commit the active `CommandRepl` tool into `Workspace`.
    /// When `keep_open` is `true` (`Apply`), the tool stays installed and re-hydrated.
    pub fn commit_active_tool(&mut self, keep_open: bool) -> Result<String, WorkspaceError> {
        let mut tool =
            self.state.repl.take_active_tool().ok_or_else(|| {
                WorkspaceError::Invalid("commit: no active interactive tool".into())
            })?;
        let outcome = tool.on_enter();
        if let ToolStepOutcome::Rejected { reason } = outcome {
            self.state.repl.restore_active_tool(tool);
            self.state.repl.record_rejection(&reason);
            return Err(WorkspaceError::Invalid(reason));
        }
        let message = match commit_tool_into_state(&mut self.state, tool.as_ref()) {
            Ok(msg) => msg,
            Err(err) => {
                self.state.repl.restore_active_tool(tool);
                self.state.repl.record_rejection(&err.to_string());
                return Err(err);
            }
        };
        self.state.repl.record_commit_message(&message);
        if keep_open {
            restore_tool_for_apply(&mut self.state, tool);
        }
        Ok(message)
    }
}

fn restore_tool_for_apply(state: &mut WorkspaceState, fallback: Box<dyn InteractiveTool>) {
    if let ToolLaunchMode::Edit { target_id } = fallback.launch_mode()
        && let Some(doc_id) = state.active_document_id()
        && let Ok(fresh) = state.edit_feature_tool(doc_id, target_id)
    {
        state.repl.restore_active_tool(fresh);
        return;
    }
    state.repl.restore_active_tool(fallback);
}

fn commit_tool_into_state(
    state: &mut WorkspaceState,
    tool: &dyn InteractiveTool,
) -> Result<String, WorkspaceError> {
    if tool.command_id() == crate::update_slice::HELP_CHECK_FOR_UPDATES_ID {
        return Ok("Checked for software updates".into());
    }
    let doc_id = state
        .active_document_id()
        .ok_or_else(|| WorkspaceError::Invalid("commit tool: no active document".into()))?;
    let kind = state.require_document(doc_id)?.kind();
    let spec = tool.panel_spec();
    let values = tool.commit_values();
    match kind {
        DocumentKind::Part => commit_part_tool(state, doc_id, tool, &spec, &values),
        DocumentKind::Assembly => commit_assembly_tool(state, doc_id, tool.command_id(), &values),
        DocumentKind::Drawing => commit_drawing_tool(state, doc_id, tool.command_id(), &values),
        DocumentKind::Presentation => Ok(format!("Committed {}", tool.command_id())),
    }
}

fn commit_part_tool(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    tool: &dyn InteractiveTool,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    if let ToolLaunchMode::Edit { target_id } = tool.launch_mode() {
        return commit_part_feature_edit(state, doc_id, target_id, spec, values);
    }
    commit_part_feature_create(state, doc_id, tool.command_id(), spec, values)
}

fn commit_part_feature_edit(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    target_id: FeatureId,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let scalars = build_scalar_edits(state, doc_id, spec, values)?;
    let req = EditFeatureArgs {
        id: target_id.raw(),
        scalars: (!scalars.is_empty()).then_some(scalars),
        ..EditFeatureArgs::default()
    };
    let payload = encode_json(&req)?;
    let label = format!("Edit {}", spec.title);
    let mut temp_eval = oblikovati_part::PartEvaluationService::new();
    let (_, _) = state.edit_part(doc_id, label, |doc| {
        PartFeatureSlice::dispatch_wire(doc, &mut temp_eval, METHOD_FEATURES_EDIT, &payload)
    })?;
    let _ = state.evaluate_part(doc_id)?;
    Ok(format!("Updated {}", spec.title))
}

fn commit_part_feature_create(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    command_id: &str,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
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

fn commit_assembly_tool(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    command_id: &str,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    if command_id != "Assembly.Place" {
        return Ok(format!("Committed {command_id}"));
    }
    let raw_target = text_value(values, "component").unwrap_or_default();
    let target_doc = raw_target
        .trim()
        .trim_start_matches("doc:")
        .parse::<u64>()
        .map_err(|_| {
            WorkspaceError::Invalid("Assembly.Place: numeric target document id is required".into())
        })?;
    let req = PlaceOccurrenceArgs {
        document: target_doc,
        name: format!("Component:{target_doc}"),
        transform: oblikovati_api::types::Matrix {
            cells: [
                1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ],
        },
    };
    let payload = encode_json(&req)?;
    let (_, _) = state.edit_assembly(doc_id, "Place Component", |doc| {
        AssemblyCommandSlice::dispatch_wire(
            doc,
            oblikovati_api::wire::METHOD_ASSEMBLY_PLACE,
            &payload,
        )
    })?;
    Ok("Placed component".into())
}

fn commit_drawing_tool(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    command_id: &str,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    if command_id != "Drawing.AddSheet" {
        return Ok(format!("Committed {command_id}"));
    }
    let name = text_value(values, "name").unwrap_or_else(|| "Sheet".into());
    let payload = serde_json::to_string(&json!({ "name": name }))
        .map_err(|e| WorkspaceError::Codec(e.to_string()))?;
    let (_, _) = state.edit_drawing(doc_id, "Add Drawing Sheet", |doc| {
        DrawingCommandSlice::dispatch_wire(
            doc,
            None,
            oblikovati_api::wire::METHOD_DRAWING_ADD_SHEET,
            &payload,
        )
    })?;
    Ok("Added drawing sheet".into())
}

fn build_scalar_edits(
    state: &WorkspaceState,
    doc_id: DocumentId,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Result<Vec<ScalarEdit>, WorkspaceError> {
    let doc = state
        .require_document(doc_id)?
        .as_part()
        .ok_or_else(|| WorkspaceError::Invalid("edit feature: expected a Part document".into()))?
        .document();
    let mut edits = Vec::new();
    let mut scalar_idx = 0i64;
    for control in spec.sections.iter().flat_map(|s| &s.controls) {
        if let PanelControlSpec::QuantityInput {
            id,
            dimension,
            expression,
            ..
        } = control
        {
            let raw = expr_value(values, id).unwrap_or(expression.as_str());
            let model_val = eval_quantity_for_edit(doc, id, *dimension, raw)?;
            edits.push(ScalarEdit {
                index: scalar_idx,
                value: format!("{model_val:.6}"),
            });
            scalar_idx += 1;
        }
    }
    Ok(edits)
}

fn eval_quantity_for_edit(
    doc: &PartDocument,
    field_id: &str,
    dim: Dimension,
    raw: &str,
) -> Result<f64, WorkspaceError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(WorkspaceError::Invalid(format!(
            "{field_id}: expected a non-empty quantity expression"
        )));
    }
    let qty = doc
        .parameters()
        .evaluate_expression(trimmed)
        .map_err(|e| WorkspaceError::Domain(e.to_string()))?;
    convert_quantity(doc, field_id, dim, qty.dimension, qty.value).map_err(Into::into)
}

fn convert_quantity(
    doc: &PartDocument,
    field_id: &str,
    expected: Dimension,
    actual: Dimension,
    value: f64,
) -> Result<f64, DomainError> {
    if !value.is_finite() {
        return Err(domain_err(field_id, "finite numeric quantity"));
    }
    match (expected, actual) {
        (Dimension::Length, Dimension::Length) => Ok(value),
        (Dimension::Length, Dimension::Unitless) => Ok(doc
            .parameters()
            .units()
            .from_preferred(value, Dimension::Length)
            .value),
        (Dimension::Angle, Dimension::Angle) => Ok(value.to_degrees()),
        (Dimension::Angle, Dimension::Unitless) => Ok(value),
        (Dimension::Unitless, Dimension::Unitless) => Ok(value),
        _ => Err(domain_err(
            field_id,
            format!("{expected:?} quantity, got {actual:?}"),
        )),
    }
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
    match control {
        PanelControlSpec::QuantityInput {
            id,
            dimension,
            expression,
            ..
        } => {
            let raw = expr_value(values, id).unwrap_or(expression.as_str());
            let _ = eval_quantity_for_edit(doc, id, *dimension, raw)?;
            out.insert(id.clone(), json!(raw));
        }
        PanelControlSpec::EnumChoice { id, selected, .. } => {
            let chosen = choice_value(values, id).unwrap_or(selected.as_str());
            out.insert(id.clone(), json!(chosen));
        }
        PanelControlSpec::Toggle { id, checked, .. } => {
            let on = toggle_value(values, id).unwrap_or(*checked);
            out.insert(id.clone(), json!(on));
        }
        PanelControlSpec::TextInput { id, value, .. } => {
            let txt = text_value(values, id).unwrap_or_else(|| value.clone());
            out.insert(id.clone(), json!(txt));
        }
        PanelControlSpec::Selector { id, max_count, .. } => {
            if let Some(PanelValue::Selection(items)) = values.get(id)
                && !items.is_empty()
            {
                let v = if *max_count == Some(1) && items.len() == 1 {
                    json!(items[0])
                } else {
                    json!(items)
                };
                out.insert(id.clone(), v);
            }
        }
        PanelControlSpec::CustomView { .. } => {}
    }
    Ok(())
}

const WIRE_ADD_ALIASES: &[(&str, &str)] = &[
    ("Surface.Patch", featureargs::KIND_BOUNDARY_PATCH),
    ("Surface.Ruled", featureargs::KIND_RULED_SURFACE),
    ("Surface.Stitch", featureargs::KIND_STITCH),
    ("Surface.Sculpt", featureargs::KIND_SCULPT),
    ("Surface.ThickenOffset", featureargs::KIND_THICKEN),
    ("Surface.DeleteFace", featureargs::KIND_DELETE_FACE),
    ("Surface.ReplaceFace", featureargs::KIND_REPLACE_FACE),
];

pub(crate) fn wire_add_kind_for_command(command_id: &str) -> Option<&'static str> {
    if let Some((_, kind)) = WIRE_ADD_ALIASES.iter().find(|(id, _)| *id == command_id) {
        return Some(*kind);
    }
    oblikovati_part::PartFeatureKind::ALL
        .iter()
        .find(|k| !k.is_datum() && k.command_id() == command_id)
        .map(|k| k.wire_kind())
}

fn expr_value<'a>(values: &'a BTreeMap<String, PanelValue>, key: &str) -> Option<&'a str> {
    match values.get(key) {
        Some(PanelValue::Expression(s)) => Some(s.as_str()),
        _ => None,
    }
}

fn choice_value<'a>(values: &'a BTreeMap<String, PanelValue>, key: &str) -> Option<&'a str> {
    match values.get(key) {
        Some(PanelValue::Choice(s)) => Some(s.as_str()),
        _ => None,
    }
}

fn toggle_value(values: &BTreeMap<String, PanelValue>, key: &str) -> Option<bool> {
    match values.get(key) {
        Some(PanelValue::Toggle(v)) => Some(*v),
        _ => None,
    }
}

fn text_value(values: &BTreeMap<String, PanelValue>, key: &str) -> Option<String> {
    match values.get(key) {
        Some(PanelValue::Text(s)) => Some(s.clone()),
        _ => None,
    }
}

fn encode_json<T: serde::Serialize>(val: &T) -> Result<String, WorkspaceError> {
    serde_json::to_string(val).map_err(|e| WorkspaceError::Codec(e.to_string()))
}

fn domain_err(subject: &str, expected: impl Into<String>) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}
