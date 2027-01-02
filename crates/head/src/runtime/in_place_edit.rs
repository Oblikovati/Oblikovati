// SPDX-License-Identifier: GPL-2.0-only
//! The window during the edit of a component in its assembly (#4438). The workspace has the levels;
//! this file ends the work that belongs to the document that goes to the back.

use super::DesktopRuntime;
use oblikovati_api::wire::{METHOD_ASSEMBLY_OCCURRENCES, OccurrenceInfo, OccurrencesResult};
use oblikovati_gui::{GuiCommandState, GuiEditedLevel, GuiInPlaceReturns, GuiOccurrencePath};
use oblikovati_workspace::{DocumentFiles, Workspace, WorkspaceError};

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The Return button ends an open sketch first, and then goes one level up.
    pub(super) fn try_return_command(&mut self, command: &str) -> Result<bool, String> {
        let go_back = match command {
            "Assembly.Return" | "Assembly.ReturnToParent" => Workspace::return_to_parent,
            "Assembly.ReturnToTop" => Workspace::return_to_top,
            _ => return Ok(false),
        };
        if command == "Assembly.Return" && self.frame.edited_sketch.is_some() {
            self.finish_active_sketch_shell_action();
            return Ok(true);
        }
        self.leave_edited_sketch()?;
        self.change_level(go_back)?;
        let shown = self.workspace.active_document();
        let name = shown.map_or("", |document| document.display_name());
        self.status_message = format!("Editing {name}");
        Ok(true)
    }

    /// Edit the component of a browser row; the row can be in a subassembly.
    pub(super) fn edit_browser_component(&mut self, row: &GuiOccurrencePath) -> Result<(), String> {
        let path = self.occurrence_path(row)?;
        self.edit_component(&path)
    }

    pub(super) fn edit_component(&mut self, path: &[u64]) -> Result<(), String> {
        self.change_level(|workspace| workspace.edit_in_place(path))?;
        let edited = self.workspace.active_document();
        let name = edited.map_or("", |document| document.display_name());
        self.status_message = format!("Editing {name} in its assembly");
        Ok(())
    }

    /// A panel or a command of one document has no meaning in the next one.
    fn change_level(
        &mut self,
        change: impl FnOnce(&mut Workspace<F>) -> Result<(), WorkspaceError>,
    ) -> Result<(), String> {
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.change_window(|workspace| change(workspace).map_err(|cause| cause.to_string()))
    }

    pub(super) fn builtin_undo(&mut self) -> Result<bool, String> {
        if self.line_has_open_chain() {
            // The next segment starts at the end of the last one, thus that one must stay (#4430).
            return Ok(true);
        }
        let [step, _] = self.workspace.in_place_steps();
        if step.is_none() && self.undo_finished_sketch()? {
            return Ok(true);
        }
        self.run_history_step(step.is_some(), Workspace::undo_step)?;
        self.status_message = self.resting_status();
        Ok(true)
    }

    pub(super) fn builtin_redo(&mut self) -> Result<bool, String> {
        let [_, step] = self.workspace.in_place_steps();
        if step.is_none() && self.redo_finished_sketch() {
            return Ok(true);
        }
        self.run_history_step(step.is_some(), Workspace::redo_step)?;
        self.follow_redone_change()?;
        self.status_message = self.resting_status();
        Ok(true)
    }

    fn run_history_step(
        &mut self,
        between_levels: bool,
        step: impl FnOnce(&mut Workspace<F>) -> Result<(), WorkspaceError>,
    ) -> Result<(), String> {
        if between_levels {
            return self.change_level(step);
        }
        step(&mut self.workspace).map_err(|cause| cause.to_string())?;
        // The step can remove the open sketch, for example Undo of its creation (#4430).
        if self.active_sketch().is_some() && self.active_sketch_index().is_none() {
            self.frame.edited_sketch = None;
            self.follow_sketch_environment();
        }
        self.sync_display_from_workspace().map(drop)
    }

    /// Call it after the document projection, which gives the history of the document.
    pub(super) fn apply_in_place_edit(&self, commands: &mut GuiCommandState) {
        let [parent, top] = self.workspace.in_place_returns();
        commands.in_place_returns = GuiInPlaceReturns { parent, top };
        let [undo, redo] = self.workspace.in_place_steps();
        if let Some(label) = undo {
            commands.undo_labels.push(label.clone());
            commands.undo_label = Some(label);
        }
        commands.redo_label = redo.or(commands.redo_label.take());
    }

    /// The assemblies around the edited component, for its rows in the browser.
    pub(super) fn edited_levels(&self) -> Vec<GuiEditedLevel> {
        let levels = self.workspace.in_place_assemblies().into_iter();
        let level = |(assembly, components, edited)| GuiEditedLevel {
            assembly,
            components,
            edited,
        };
        levels.map(level).collect()
    }

    /// The identity at each level of a browser row, which has the ordinals.
    fn occurrence_path(&mut self, row: &GuiOccurrencePath) -> Result<Vec<u64>, String> {
        let request = serde_json::json!({});
        let reply = self.call_assembly_wire(METHOD_ASSEMBLY_OCCURRENCES, &request)?;
        let reply: OccurrencesResult = serde_json::from_slice(&reply)
            .map_err(|cause| format!("{METHOD_ASSEMBLY_OCCURRENCES} reply: {cause}"))?;
        let ordinals = row.iter().map(|(_, _, ordinal)| *ordinal);
        identities(reply.occurrences.unwrap_or_default(), ordinals)
            .ok_or_else(|| format!("component {row:?}: expected a row of the open assembly"))
    }
}

fn identities(
    mut placed: Vec<OccurrenceInfo>,
    ordinals: impl Iterator<Item = usize>,
) -> Option<Vec<u64>> {
    let mut path = Vec::new();
    for ordinal in ordinals {
        let row = placed.into_iter().nth(ordinal)?;
        path.push(row.id);
        placed = row.children.unwrap_or_default();
    }
    Some(path)
}
