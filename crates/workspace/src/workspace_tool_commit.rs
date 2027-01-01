// SPDX-License-Identifier: GPL-2.0-only
//! Single authoritative interactive-tool execution and transactional `Workspace` commit path
//! backing `PropertyPanelEvent::Ok`, `PropertyPanelEvent::Apply`, and `CommandRepl` commits.

use crate::{
    derived_sources::LoadedSource, types::WorkspaceError, workspace::Workspace,
    workspace_assembly_commit::commit_assembly_tool, workspace_state::WorkspaceState,
};
use oblikovati_api::wire::{CommandLineResult, SubmitCommandLineArgs};
use oblikovati_command_core::{
    InteractiveTool, PanelValue, PropertyPanelSpec, ToolLaunchMode, ToolStepOutcome,
};
use oblikovati_foundation::{DocumentId, DocumentKind, DomainError, FeatureId};
use oblikovati_part::{PartDocument, PartFeatureSlice};
use oblikovati_storage::DocumentFiles;
use std::collections::BTreeMap;

impl<F: DocumentFiles> Workspace<F> {
    /// Install a hydrated Edit tool for `feature_id` into `CommandRepl` as the single active tool.
    pub fn edit_feature_in_repl(
        &mut self,
        doc_id: DocumentId,
        feature_id: FeatureId,
    ) -> Result<PropertyPanelSpec, WorkspaceError> {
        let mut tool = self.state.edit_feature_tool(doc_id, feature_id)?;
        self.show_body_name(tool.as_mut());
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
        let mut tool = match PartDocument::has_editor(command_id) {
            true => self.state.part_editor(command_id)?,
            false => self.state.start_command_tool(command_id, mode)?,
        };
        self.start_drawing_panel(tool.as_mut())?;
        self.show_first_operation(tool.as_mut(), PartFeatureSlice::first_operation);
        self.show_body_name(tool.as_mut());
        let spec = tool.panel_spec();
        let _ = self.state.repl.install_tool(tool);
        self.follow_tool_start();
        let shown = self.state.repl.active_tool().map(|tool| tool.panel_spec());
        Ok(shown.unwrap_or(spec))
    }

    /// Apply one Property Panel field edit to the single active tool owned by `CommandRepl`.
    pub fn edit_active_tool_field(
        &mut self,
        field_id: &str,
        value: PanelValue,
    ) -> CommandLineResult {
        if let Some(error) = self.trim_tool_refusal(field_id, &value) {
            return CommandLineResult {
                error,
                awaiting: true,
                ..Default::default()
            };
        }
        let reply = self.state.repl.apply_panel_edit(field_id, value);
        self.follow_chamfer_edge(field_id);
        self.follow_extrude_side(field_id);
        self.follow_body_name(field_id);
        self.follow_pattern_member(field_id);
        self.follow_parent_view(reply)
    }

    /// Only the document knows that a curve is visual, thus the panel of the trim cannot refuse it.
    fn trim_tool_refusal(&mut self, field_id: &str, value: &PanelValue) -> Option<String> {
        let command = self.state.repl.active_tool()?.command_id();
        let PanelValue::Selection(items) = value else {
            return None;
        };
        if command != "Surface.Trim" || field_id != "tool" {
            return None;
        }
        let id = self.picked_part().ok()?;
        let (evaluated, part) = self.part_with_result(id).ok()?;
        part.trim_tool_refusal(&evaluated, items)
    }

    /// Submit a command line to `CommandRepl` and transactionally commit any completed tool.
    /// A sketch tool that the line starts takes the selected entities first, then the other words.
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
        let starts = self.state.repl.active_tool().is_none();
        let line = line.trim();
        let (word, input) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let has_picks = !self.selected_sketch_entities().is_empty();
        if !starts {
            return self.submit_words(line);
        }
        if !has_picks && !self.starts_fillet(word) {
            return self.start_with_words(line);
        }
        let reply = self.start_with_words(word);
        if !reply.error.is_empty() {
            return reply;
        }
        self.use_picks_and_words(reply, input)
    }

    fn start_with_words(&mut self, line: &str) -> CommandLineResult {
        let reply = self.submit_words(line);
        if reply.error.is_empty() {
            self.follow_tool_start();
        }
        reply
    }

    /// Give the selection and then the other words of the line to the tool that started.
    fn use_picks_and_words(
        &mut self,
        mut reply: CommandLineResult,
        input: &str,
    ) -> CommandLineResult {
        if let Some(picked) = self.pick_selection_with_sketch_tool() {
            reply = followed_by(reply, picked);
        }
        if input.is_empty() || !reply.error.is_empty() {
            return reply;
        }
        let answer = self.submit_words(input);
        followed_by(reply, answer)
    }

    fn submit_words(&mut self, line: &str) -> CommandLineResult {
        if let Some(res) = self.undo_line_segment(line) {
            return res;
        }
        let res = self.state.submit_repl(&SubmitCommandLineArgs {
            line: line.to_owned(),
        });
        let res = self.commit_finished_tool(res);
        self.place_line_segments(res)
    }

    /// Commit the tool that the last step finished. A refused commit gives the tool back.
    pub(crate) fn commit_finished_tool(&mut self, res: CommandLineResult) -> CommandLineResult {
        let Some(tool) = self.state.repl.take_pending_commit() else {
            return res;
        };
        match commit_tool_into_workspace(self, tool.as_ref()) {
            Ok(msg) => record_finished_commit(&mut self.state, res, msg),
            Err(err) => restore_rejected_tool(&mut self.state, tool, res, err.to_string()),
        }
    }

    /// Validate and transactionally commit the active `CommandRepl` tool into `Workspace`.
    /// When `keep_open` is `true` (`Apply`), the tool stays installed and re-hydrated.
    pub fn commit_active_tool(&mut self, keep_open: bool) -> Result<String, WorkspaceError> {
        let mut tool = self.take_active_tool_or_err()?;
        match tool.on_enter() {
            ToolStepOutcome::Rejected { reason } => {
                return Err(self.reject_tool_commit(tool, reason));
            }
            ToolStepOutcome::Continue { prompt, .. } => {
                self.state.repl.restore_active_tool(tool);
                return Ok(prompt);
            }
            _ => {}
        }
        self.finish_active_tool_commit(tool, keep_open)
    }

    fn finish_active_tool_commit(
        &mut self,
        tool: Box<dyn InteractiveTool>,
        keep_open: bool,
    ) -> Result<String, WorkspaceError> {
        let message = match commit_tool_into_workspace(self, tool.as_ref()) {
            Ok(msg) => msg,
            Err(err) => {
                let _ = self.reject_tool_commit(tool, err.to_string());
                return Err(err);
            }
        };
        self.after_tool_committed(tool, message, keep_open)
    }

    fn after_tool_committed(
        &mut self,
        tool: Box<dyn InteractiveTool>,
        message: String,
        keep_open: bool,
    ) -> Result<String, WorkspaceError> {
        self.state.repl.record_commit_message(&message);
        if keep_open {
            if let Err(reason) = restore_tool_for_apply(&mut self.state, tool) {
                return Ok(format!("{message}. The panel closed, because {reason}"));
            }
            self.start_restored_panel()?;
        }
        Ok(message)
    }

    /// The panel that stays open after Apply makes the next view, thus it starts as a new one.
    fn start_restored_panel(&mut self) -> Result<(), WorkspaceError> {
        let Some(mut tool) = self.state.repl.take_active_tool() else {
            return Ok(());
        };
        let started = self.start_drawing_panel(tool.as_mut());
        self.show_first_operation(tool.as_mut(), PartFeatureSlice::next_operation);
        self.show_body_name(tool.as_mut());
        self.state.repl.restore_active_tool(tool);
        started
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

fn record_finished_commit(
    state: &mut WorkspaceState,
    mut res: CommandLineResult,
    msg: String,
) -> CommandLineResult {
    state.repl.record_commit_message(&msg);
    let output = res.output.get_or_insert_default();
    if output.last() != Some(&msg) {
        output.push(msg);
    }
    res
}

fn restore_rejected_tool(
    state: &mut WorkspaceState,
    tool: Box<dyn InteractiveTool>,
    mut res: CommandLineResult,
    reason: String,
) -> CommandLineResult {
    state.repl.restore_active_tool(tool);
    state.repl.record_rejection(&reason);
    res.output.as_mut().and_then(Vec::pop);
    res.error = reason;
    res.awaiting = true;
    res
}

fn restore_tool_for_apply(
    state: &mut WorkspaceState,
    mut fallback: Box<dyn InteractiveTool>,
) -> Result<(), String> {
    if let Some(fresh) = reopen_fresh_tool_for_apply(state, fallback.as_ref()) {
        state.repl.restore_active_tool(fresh);
        return Ok(());
    }
    clear_selections(fallback.as_mut())?;
    state.repl.restore_active_tool(fallback);
    Ok(())
}

fn reopen_fresh_tool_for_apply(
    state: &WorkspaceState,
    fallback: &dyn InteractiveTool,
) -> Option<Box<dyn InteractiveTool>> {
    if let ToolLaunchMode::Edit { target_id } = fallback.launch_mode() {
        let doc_id = state.active_document_id()?;
        return state.edit_feature_tool(doc_id, target_id).ok();
    }
    let is_drawing = state
        .active_document()
        .is_some_and(|doc| doc.kind() == DocumentKind::Drawing);
    if is_drawing && fallback.launch_mode() == ToolLaunchMode::Create {
        return state
            .start_command_tool(fallback.command_id(), ToolLaunchMode::Create)
            .ok();
    }
    None
}

/// The feature that Apply made used the selected items. Without them, the next Apply or OK cannot
/// make the same feature again; the sizes and the options stay for the next items.
pub(crate) fn clear_selections(tool: &mut dyn InteractiveTool) -> Result<(), String> {
    let values = tool.commit_values().into_iter();
    // A field that the panel does not show now can also have items.
    let selected = values.filter_map(|(id, value)| match value {
        PanelValue::Selection(items) if !items.is_empty() => Some(id),
        _ => None,
    });
    for id in selected {
        let cleared = tool.on_panel_edit(&id, PanelValue::Selection(Vec::new()));
        if let ToolStepOutcome::Rejected { reason } = cleared {
            return Err(format!("field {id:?} keeps its selection: {reason}"));
        }
    }
    Ok(())
}

/// The state after `next`, with the output of the two steps.
fn followed_by(first: CommandLineResult, mut next: CommandLineResult) -> CommandLineResult {
    let mut output = first.output.unwrap_or_default();
    output.append(next.output.get_or_insert_default());
    next.output = Some(output);
    next
}

fn commit_tool_into_workspace<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    tool: &dyn InteractiveTool,
) -> Result<String, WorkspaceError> {
    let doc_id = ws.state.active_document_id();
    let doc_id =
        doc_id.ok_or_else(|| WorkspaceError::Invalid("commit tool: no active document".into()))?;
    let kind = ws.state.require_document(doc_id)?.kind();
    let values = tool.commit_values();
    match kind {
        DocumentKind::Part => commit_part_with_source(ws, doc_id, tool, &values),
        DocumentKind::Assembly => commit_tool_into_assembly(ws, doc_id, tool, &values),
        DocumentKind::Drawing => {
            crate::workspace_drawing_commit::commit_drawing_tool(ws, doc_id, tool, &values)
        }
        DocumentKind::Presentation => Err(presentation_commit_err(tool.command_id())),
    }
}

fn presentation_commit_err(command_id: &str) -> WorkspaceError {
    WorkspaceError::Invalid(format!(
        "commit {command_id:?}: expected a part, an assembly, or a drawing, got a presentation"
    ))
}

fn commit_part_with_source<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    doc_id: DocumentId,
    tool: &dyn InteractiveTool,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let source = ws.panel_source(doc_id, tool.command_id(), values)?;
    let filled = (&tool.panel_spec(), values);
    commit_part_tool(&mut ws.state, doc_id, tool, filled, source)
}

/// An assembly has sketches and work features too, and they use the tools of a part.
fn commit_tool_into_assembly<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    doc_id: DocumentId,
    tool: &dyn InteractiveTool,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let cmd = tool.command_id();
    if let Some(done) =
        crate::workspace_sketch_commit::try_commit_in_assembly(&mut ws.state, doc_id, cmd, values)
    {
        return done;
    }
    if is_work_feature(cmd) {
        let filled = (&tool.panel_spec(), values);
        return ws
            .state
            .on_sketch_owner(doc_id, |s| commit_part_tool(s, doc_id, tool, filled, None))?;
    }
    commit_assembly_tool(ws, doc_id, cmd, values)
}

/// An assembly can have its own work planes, axes, points, and user coordinate systems (#4428, #4433).
fn is_work_feature(command: &str) -> bool {
    command == "Work.UCS"
        || ["WorkPlane.", "WorkAxis.", "WorkPoint."]
            .iter()
            .any(|kind| command.starts_with(kind))
}

fn commit_part_tool(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    tool: &dyn InteractiveTool,
    (spec, values): (&PropertyPanelSpec, &BTreeMap<String, PanelValue>),
    source: Option<LoadedSource>,
) -> Result<String, WorkspaceError> {
    if let ToolLaunchMode::Edit { target_id } = tool.launch_mode() {
        return crate::part_panel_commit::commit_part_feature_edit(
            state, doc_id, target_id, spec, values, source,
        );
    }
    let command = tool.command_id();
    if PartDocument::has_editor(command) {
        return commit_part_editor(state, doc_id, command, &spec.title, values);
    }
    commit_part_create(state, doc_id, command, (spec, values), source)
}

fn commit_part_editor(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    command: &str,
    title: &str,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    state.edit_part(doc_id, title, |part| part.adopt_editor(command, values))?;
    state.evaluate_part(doc_id)?;
    Ok(format!("Stored the changes of {title}"))
}

fn commit_part_create(
    state: &mut WorkspaceState,
    doc_id: DocumentId,
    command: &str,
    (spec, values): (&PropertyPanelSpec, &BTreeMap<String, PanelValue>),
    source: Option<LoadedSource>,
) -> Result<String, WorkspaceError> {
    if command.starts_with("Sketch3D.") {
        return crate::workspace_sketch3d_commit::commit_sketch3d_repl_tool(
            state, doc_id, command, spec, values,
        );
    }
    if let Some(done) = crate::workspace_sketch_commit::try_commit(state, doc_id, command, values) {
        return done;
    }
    crate::part_panel_commit::commit_part_feature_create(
        state, doc_id, command, spec, values, source,
    )
}

pub(crate) fn domain_err(subject: &str, expected: impl Into<String>) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}
