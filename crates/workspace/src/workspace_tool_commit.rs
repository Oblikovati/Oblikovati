// SPDX-License-Identifier: GPL-2.0-only
//! Single authoritative interactive-tool execution and transactional `Workspace` commit path
//! backing `PropertyPanelEvent::Ok`, `PropertyPanelEvent::Apply`, and `CommandRepl` commits.

use crate::{
    standalone_panel_tool::{
        choice_value, control_id, expr_value, insert_selector_arg, text_value, toggle_value,
    },
    types::WorkspaceError,
    workspace::Workspace,
    workspace_assembly_commit::commit_assembly_tool,
    workspace_state::WorkspaceState,
};
use oblikovati_api::{
    json::JsonValue,
    wire::{
        CommandLineResult, EditFeatureArgs, METHOD_FEATURES_EDIT, ScalarEdit, SubmitCommandLineArgs,
    },
};
use oblikovati_command_core::{
    InteractiveTool, PanelControlSpec, PanelValue, PropertyPanelSpec, ToolLaunchMode,
    ToolStepOutcome,
};
use oblikovati_drawing::DrawingCommandSlice;
use oblikovati_foundation::{
    DatumFeatureId, Dimension, DocumentId, DocumentKind, DomainError, FeatureId,
};
use oblikovati_part::{PartDocument, PartFeatureKind, PartFeatureSlice};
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
    ///
    /// # Example
    /// ```
    /// let mut ws = oblikovati_workspace::Workspace::new(
    ///     oblikovati_workspace::MemoryDocumentFiles::default(),
    /// );
    /// let res = ws.submit_command_line("EXTRUDE");
    /// assert!(res.awaiting || !res.error.is_empty());
    /// ```
    pub fn submit_command_line(&mut self, line: &str) -> CommandLineResult {
        let mut res = self.state.submit_repl(&SubmitCommandLineArgs {
            line: line.to_owned(),
        });
        let Some(tool) = self.state.repl.take_pending_commit() else {
            return res;
        };
        match commit_tool_into_workspace(self, tool.as_ref()) {
            Ok(msg) => {
                self.state.repl.record_commit_message(&msg);
                res
            }
            Err(err) => {
                let reason = err.to_string();
                self.state.repl.restore_active_tool(tool);
                self.state.repl.record_rejection(&reason);
                // The tool reported its end before the document refused the change.
                res.output.as_mut().and_then(Vec::pop);
                res.error = reason;
                res.awaiting = true;
                res
            }
        }
    }

    /// Validate and transactionally commit the active `CommandRepl` tool into `Workspace`.
    /// When `keep_open` is `true` (`Apply`), the tool stays installed and re-hydrated.
    pub fn commit_active_tool(&mut self, keep_open: bool) -> Result<String, WorkspaceError> {
        let mut tool = self.take_active_tool_or_err()?;
        if let ToolStepOutcome::Rejected { reason } = tool.on_enter() {
            return Err(self.reject_tool_commit(tool, reason));
        }
        let message = match commit_tool_into_workspace(self, tool.as_ref()) {
            Ok(msg) => msg,
            Err(err) => {
                let _ = self.reject_tool_commit(tool, err.to_string());
                return Err(err);
            }
        };
        self.state.repl.record_commit_message(&message);
        if keep_open {
            restore_tool_for_apply(&mut self.state, tool);
        }
        Ok(message)
    }

    fn take_active_tool_or_err(&mut self) -> Result<Box<dyn InteractiveTool>, WorkspaceError> {
        self.state
            .repl
            .take_active_tool()
            .ok_or_else(|| WorkspaceError::Invalid("commit: no active interactive tool".into()))
    }

    fn reject_tool_commit(
        &mut self,
        tool: Box<dyn InteractiveTool>,
        reason: String,
    ) -> WorkspaceError {
        self.state.repl.restore_active_tool(tool);
        self.state.repl.record_rejection(&reason);
        WorkspaceError::Invalid(reason)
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

fn commit_tool_into_workspace<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    tool: &dyn InteractiveTool,
) -> Result<String, WorkspaceError> {
    if tool.command_id() == crate::update_slice::HELP_CHECK_FOR_UPDATES_ID {
        return Ok("Checked for software updates".into());
    }
    let err = || WorkspaceError::Invalid("commit tool: no active document".into());
    let doc_id = ws.state.active_document_id().ok_or_else(err)?;
    let kind = ws.state.require_document(doc_id)?.kind();
    let (spec, values) = (tool.panel_spec(), tool.commit_values());
    match kind {
        DocumentKind::Part => commit_part_tool(&mut ws.state, doc_id, tool, &spec, &values),
        DocumentKind::Assembly => commit_assembly_tool(ws, doc_id, tool.command_id(), &values),
        DocumentKind::Drawing => {
            commit_drawing_tool(&mut ws.state, doc_id, tool.command_id(), &values)
        }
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
    if tool.command_id().starts_with("Sketch3D.") {
        return crate::workspace_sketch3d_commit::commit_sketch3d_repl_tool(
            state,
            doc_id,
            tool.command_id(),
            spec,
            values,
        );
    }
    if let Some(wire_kind) =
        crate::workspace_sketch_commit::sketch_constraint_wire_kind(tool.command_id())
    {
        return crate::workspace_sketch_commit::commit_sketch_constraint_repl_tool(
            state, doc_id, wire_kind, values,
        );
    }
    crate::part_panel_commit::commit_part_feature_create(
        state,
        doc_id,
        tool.command_id(),
        spec,
        values,
    )
}

fn commit_part_feature_edit(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    target_id: FeatureId,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    if edits_through_its_panel(state, doc_id, target_id)? {
        return edit_from_panel(state, doc_id, target_id, spec, values);
    }
    let Some(payload) = build_edit_payload(state, doc_id, target_id, spec, values)? else {
        return Ok(format!("Updated {}", spec.title));
    };
    let mut temp_eval = oblikovati_part::PartEvaluationService::new();
    let (_, _) = state.edit_part(doc_id, format!("Edit {}", spec.title), |doc| {
        PartFeatureSlice::dispatch_wire(doc, &mut temp_eval, METHOD_FEATURES_EDIT, &payload)
    })?;
    let _ = state.evaluate_part(doc_id)?;
    Ok(format!("Updated {}", spec.title))
}

/// Tell if the feature has a panel that can make it again.
fn edits_through_its_panel(
    state: &WorkspaceState,
    doc_id: DocumentId,
    target_id: FeatureId,
) -> Result<bool, WorkspaceError> {
    let command = state
        .edit_feature_tool(doc_id, target_id)?
        .command_id()
        .to_owned();
    let mut kinds = PartFeatureKind::ALL.iter();
    let kind = kinds.find(|kind| kind.command_id() == command);
    Ok(kind.is_some_and(|kind| PartFeatureSlice::new(*kind).has_panel_request()))
}

fn edit_from_panel(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    target_id: FeatureId,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let done = format!("Updated {}", spec.title);
    // Without a change there must be no new step in the undo history.
    if state.edit_feature_tool(doc_id, target_id)?.commit_values() == *values {
        return Ok(done);
    }
    let id = DatumFeatureId(target_id.raw());
    let mut eval = oblikovati_part::PartEvaluationService::new();
    state.edit_part(doc_id, format!("Edit {}", spec.title), |doc| {
        PartFeatureSlice::edit_from_panel(doc, &mut eval, id, values)
    })?;
    state.evaluate_part(doc_id)?;
    Ok(done)
}

fn build_edit_payload(
    state: &WorkspaceState,
    doc_id: DocumentId,
    target_id: FeatureId,
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
) -> Result<Option<String>, WorkspaceError> {
    let baseline = state.edit_feature_tool(doc_id, target_id)?.commit_values();
    let scalars = build_scalar_edits(state, doc_id, spec, values)?;
    let args = build_edit_args(spec, values, &baseline);
    if scalars.is_empty() && args.0.is_none() {
        return Ok(None);
    }
    let mut req = EditFeatureArgs::default();
    (req.id, req.args) = (target_id.raw(), args);
    req.scalars = (!scalars.is_empty()).then_some(scalars);
    encode_json(&req).map(Some)
}

fn commit_drawing_tool(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    command_id: &str,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    if command_id != "Drawing.AddSheet" {
        return Err(WorkspaceError::Invalid(format!(
            "commit {command_id:?}: expected Drawing.AddSheet; place this item on the sheet instead"
        )));
    }
    let name = text_value(values, "name").unwrap_or_default();
    let size = choice_value(values, "size")
        .unwrap_or("a3")
        .to_ascii_lowercase();
    let orientation = choice_value(values, "orientation")
        .unwrap_or_default()
        .to_ascii_lowercase();
    let payload = encode_json(&json!({ "name": name, "size": size, "orientation": orientation }))?;
    let method = oblikovati_api::wire::METHOD_DRAWING_ADD_SHEET;
    let (_, _) = state.edit_drawing(doc_id, "Add Drawing Sheet", |doc| {
        DrawingCommandSlice::dispatch_wire(doc, None, method, &payload)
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
            let raw = expr_value(values, id).unwrap_or_else(|| expression.clone());
            let model_val = eval_quantity_for_edit(doc, id, *dimension, &raw)?;
            edits.push(ScalarEdit {
                index: scalar_idx,
                value: format!("{model_val:.6}"),
            });
            scalar_idx += 1;
        }
    }
    Ok(edits)
}

pub(crate) fn build_edit_args(
    spec: &PropertyPanelSpec,
    values: &BTreeMap<String, PanelValue>,
    baseline: &BTreeMap<String, PanelValue>,
) -> JsonValue {
    let mut map = Map::new();
    for control in spec.sections.iter().flat_map(|s| &s.controls) {
        let dirty = control_id(control)
            .is_some_and(|id| values.get(id).is_some_and(|v| baseline.get(id) != Some(v)));
        if !dirty {
            continue;
        }
        if let PanelControlSpec::Selector { id, max_count, .. } = control {
            insert_selector_arg(id, *max_count, values, &mut map, true);
        } else if let Some((id, val)) = explicit_edit_arg(control, values) {
            map.insert(id.to_owned(), val);
        }
    }
    JsonValue((!map.is_empty()).then_some(Value::Object(map)))
}

fn explicit_edit_arg<'a>(
    c: &'a PanelControlSpec,
    vals: &BTreeMap<String, PanelValue>,
) -> Option<(&'a str, Value)> {
    match c {
        PanelControlSpec::EnumChoice { id, .. } => {
            choice_value(vals, id).map(|v| (id.as_str(), json!(v)))
        }
        PanelControlSpec::Toggle { id, .. } => {
            toggle_value(vals, id).map(|v| (id.as_str(), json!(v)))
        }
        PanelControlSpec::TextInput { id, .. } => {
            text_value(vals, id).map(|v| (id.as_str(), json!(v)))
        }
        _ => None,
    }
}

pub(crate) fn eval_quantity_for_edit(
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

fn encode_json<T: serde::Serialize>(val: &T) -> Result<String, WorkspaceError> {
    serde_json::to_string(val).map_err(|e| WorkspaceError::Codec(e.to_string()))
}

pub(crate) fn domain_err(subject: &str, expected: impl Into<String>) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}
