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
use oblikovati_part::PartDocument;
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
        self.join_first_solid(tool.as_mut());
        self.show_body_name(tool.as_mut());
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
        let reply = self.state.repl.apply_panel_edit(field_id, value);
        self.follow_chamfer_edge(field_id);
        self.follow_extrude_side(field_id);
        self.follow_body_name(field_id);
        self.follow_pattern_member(field_id);
        self.follow_parent_view(reply)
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
        if !starts || self.selected_sketch_entities().is_empty() {
            return self.submit_words(line);
        }
        let line = line.trim();
        let (word, input) = line.split_once(char::is_whitespace).unwrap_or((line, ""));
        let mut reply = self.submit_words(word);
        if !reply.error.is_empty() {
            return reply;
        }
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
    pub(crate) fn commit_finished_tool(&mut self, mut res: CommandLineResult) -> CommandLineResult {
        let Some(tool) = self.state.repl.take_pending_commit() else {
            return res;
        };
        match commit_tool_into_workspace(self, tool.as_ref()) {
            Ok(msg) => {
                self.state.repl.record_commit_message(&msg);
                // The document can report more than the tool did, such as measured values.
                let output = res.output.get_or_insert_default();
                if output.last() != Some(&msg) {
                    output.push(msg);
                }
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
        match tool.on_enter() {
            ToolStepOutcome::Rejected { reason } => {
                return Err(self.reject_tool_commit(tool, reason));
            }
            // The tool closed only a page of its panel, thus it has nothing to store yet.
            ToolStepOutcome::Continue { prompt, .. } => {
                self.state.repl.restore_active_tool(tool);
                return Ok(prompt);
            }
            _ => {}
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

fn restore_tool_for_apply(
    state: &mut WorkspaceState,
    mut fallback: Box<dyn InteractiveTool>,
) -> Result<(), String> {
    if let ToolLaunchMode::Edit { target_id } = fallback.launch_mode()
        && let Some(doc_id) = state.active_document_id()
        && let Ok(fresh) = state.edit_feature_tool(doc_id, target_id)
    {
        state.repl.restore_active_tool(fresh);
        return Ok(());
    }
    // The clicks of a sheet command are used up; a second OK must not make the same view again.
    let is_drawing = state
        .active_document()
        .is_some_and(|doc| doc.kind() == DocumentKind::Drawing);
    if is_drawing
        && fallback.launch_mode() == ToolLaunchMode::Create
        && let Ok(fresh) = state.start_command_tool(fallback.command_id(), ToolLaunchMode::Create)
    {
        state.repl.restore_active_tool(fresh);
        return Ok(());
    }
    // A tool that keeps its items would make the same feature again, thus it does not stay open.
    clear_selections(fallback.as_mut())?;
    state.repl.restore_active_tool(fallback);
    Ok(())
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
    let err = || WorkspaceError::Invalid("commit tool: no active document".into());
    let doc_id = ws.state.active_document_id().ok_or_else(err)?;
    let kind = ws.state.require_document(doc_id)?.kind();
    let values = tool.commit_values();
    match kind {
        DocumentKind::Part => {
            let source = ws.panel_source(doc_id, tool.command_id(), &values)?;
            let filled = (&tool.panel_spec(), &values);
            commit_part_tool(&mut ws.state, doc_id, tool, filled, source)
        }
        DocumentKind::Assembly => commit_tool_into_assembly(ws, doc_id, tool, &values),
        DocumentKind::Drawing => {
            crate::workspace_drawing_commit::commit_drawing_tool(ws, doc_id, tool, &values)
        }
        DocumentKind::Presentation => Err(WorkspaceError::Invalid(format!(
            "commit {:?}: expected a part, an assembly, or a drawing, got a presentation",
            tool.command_id()
        ))),
    }
}

/// An assembly has sketches and work features too, and they use the tools of a part.
fn commit_tool_into_assembly<F: DocumentFiles>(
    ws: &mut Workspace<F>,
    doc_id: DocumentId,
    tool: &dyn InteractiveTool,
    values: &BTreeMap<String, PanelValue>,
) -> Result<String, WorkspaceError> {
    let command = tool.command_id();
    let drawn = crate::workspace_sketch_commit::try_commit_in_assembly(
        &mut ws.state,
        doc_id,
        command,
        values,
    );
    if let Some(done) = drawn {
        return done;
    }
    if is_work_feature(command) {
        let filled = (&tool.panel_spec(), values);
        return ws.state.on_sketch_owner(doc_id, |state| {
            commit_part_tool(state, doc_id, tool, filled, None)
        })?;
    }
    commit_assembly_tool(ws, doc_id, command, values)
}

/// An assembly can have its own work planes, axes, and points, and no other part feature (#4428).
fn is_work_feature(command: &str) -> bool {
    ["WorkPlane.", "WorkAxis.", "WorkPoint."]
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
    if PartDocument::has_editor(tool.command_id()) {
        let command = tool.command_id();
        state.edit_part(doc_id, &spec.title, |part| {
            part.adopt_editor(command, values)
        })?;
        state.evaluate_part(doc_id)?;
        return Ok(format!("Stored the changes of {}", spec.title));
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
    let sketch_commit =
        crate::workspace_sketch_commit::try_commit(state, doc_id, tool.command_id(), values);
    if let Some(committed) = sketch_commit {
        return committed;
    }
    crate::part_panel_commit::commit_part_feature_create(
        state,
        doc_id,
        tool.command_id(),
        spec,
        values,
        source,
    )
}

pub(crate) fn domain_err(subject: &str, expected: impl Into<String>) -> DomainError {
    DomainError::Validation {
        subject: subject.into(),
        expected: expected.into(),
    }
}
