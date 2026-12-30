// SPDX-License-Identifier: GPL-2.0-only
//! The radius and the group of equal arcs that the fillet tool keeps, for each document and sketch.

use crate::{
    types::WorkspaceError, workspace::Workspace, workspace_sketch_commit::PanelValues,
    workspace_state::WorkspaceState,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId, SketchToolSlice};
use oblikovati_storage::DocumentFiles;

const FILLET: &str = "Sketch.Fillet";

/// Keep a fillet after its commit, and return the entities `made`. A refused commit does not come
/// here, thus it leaves no arc that a later one can use.
pub(crate) fn note_fillet(
    state: &mut WorkspaceState,
    (document, sketch): (DocumentId, DocumentSketchId),
    (tool, values): (&SketchToolSlice, &PanelValues),
    made: Vec<u64>,
) -> Result<Vec<u64>, WorkspaceError> {
    let part = state.require_part(document)?.document();
    let radius = tool.fillet_radius(values, part.parameters());
    let Some((arc, radius)) = made.first().copied().zip(radius) else {
        return Ok(made);
    };
    let placed = part.sketches().get(sketch);
    let placed = placed.map_err(crate::workspace_sketch_commit::sketch_error)?;
    let geometry = placed.geometry().clone();
    let sessions = &mut state.session_scalars.sketch.sketch_wire_sessions;
    let session = sessions.entry(document).or_default();
    session.note_fillet(sketch.0, &geometry, (SketchEntityId(arc), radius));
    Ok(made)
}

impl<F: DocumentFiles> Workspace<F> {
    /// True when `word` starts the fillet tool.
    pub(crate) fn starts_fillet(&self, word: &str) -> bool {
        let command = self.state.catalog().resolve_id_or_alias(word);
        command.is_some_and(|command| command.id == FILLET)
    }

    fn fillet_is_active(&self) -> bool {
        let tool = self.state.repl.active_tool();
        tool.is_some_and(|tool| tool.command_id() == FILLET)
    }

    /// A new fillet tool gets the last radius of the open sketch. Each other tool ends the group.
    pub(crate) fn follow_tool_start(&mut self) {
        if !self.fillet_is_active() {
            return self.end_fillet_groups();
        }
        let Some((document, sketch)) = self.open_sketch() else {
            return;
        };
        let sessions = &self.state.session_scalars.sketch.sketch_wire_sessions;
        let session = sessions.get(&document);
        let radius = session.and_then(|session| session.fillet_radius(sketch.0));
        if let Some(radius) = radius.map(|radius| PanelValue::Expression(radius.to_owned())) {
            let _ = self.state.repl.apply_panel_edit("primary", radius);
        }
    }

    /// Escape closes the fillet tool, thus the next arcs are a new group.
    pub(crate) fn leave_fillet(&mut self) {
        if self.fillet_is_active() {
            self.end_fillet_groups();
        }
    }

    fn end_fillet_groups(&mut self) {
        let sessions = &mut self.state.session_scalars.sketch.sketch_wire_sessions;
        for session in sessions.values_mut() {
            session.end_fillet_group();
        }
    }
}
