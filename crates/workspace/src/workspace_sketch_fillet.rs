// SPDX-License-Identifier: GPL-2.0-only
//! The radius and the group of equal arcs that the fillet tool keeps, for each document and sketch.

use crate::{
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{PanelValues, sketch_error},
    workspace_state::WorkspaceState,
};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId, SketchToolSlice, SketchWireSession};
use oblikovati_storage::DocumentFiles;

const FILLET: &str = "Sketch.Fillet";
const CHAMFER: &str = "Sketch.Chamfer";
/// The switch of the tool for fillets that are not equal to the other ones.
const OWN_RADIUS: &str = "equal";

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
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let geometry = placed.geometry().clone();
    let session = sketch_session(state, document);
    match tool.makes_independent_fillet(values) {
        true => session.note_independent_fillet(sketch.0, radius),
        false => session.note_fillet(sketch.0, &geometry, (SketchEntityId(arc), radius)),
    }
    Ok(made)
}

pub(crate) fn sketch_session(
    state: &mut WorkspaceState,
    document: DocumentId,
) -> &mut SketchWireSession {
    let sessions = &mut state.session_scalars.sketch.sketch_wire_sessions;
    sessions.entry(document).or_default()
}

impl<F: DocumentFiles> Workspace<F> {
    /// True when `word` starts the fillet tool.
    pub(crate) fn starts_fillet(&self, word: &str) -> bool {
        let command = self.state.catalog().resolve_id_or_alias(word);
        command.is_some_and(|command| command.id == FILLET)
    }

    fn is_active(&self, command: &str) -> bool {
        let tool = self.state.repl.active_tool();
        tool.is_some_and(|tool| tool.command_id() == command)
    }

    /// A new fillet tool gets the last radius of the open sketch, and fillets stay independent.
    /// Each other tool ends the group of a corner tool.
    pub(crate) fn follow_tool_start(&mut self) {
        self.propose_block_name();
        let is_fillet = self.is_active(FILLET);
        self.end_corner_groups(!is_fillet, !self.is_active(CHAMFER));
        if is_fillet {
            self.offer_last_radius();
        }
    }

    fn offer_last_radius(&mut self) {
        let Some((document, sketch)) = self.open_sketch() else {
            return;
        };
        let sessions = &self.state.session_scalars.sketch.sketch_wire_sessions;
        let Some(session) = sessions.get(&document) else {
            return;
        };
        let radius = session.fillet_radius(sketch.0).map(str::to_owned);
        let is_independent = session.fillets_are_independent(sketch.0);
        let radius = radius.map(|radius| ("primary", PanelValue::Expression(radius)));
        let switch = is_independent.then_some((OWN_RADIUS, PanelValue::Toggle(true)));
        for (field, value) in radius.into_iter().chain(switch) {
            let _ = self.state.repl.apply_panel_edit(field, value);
        }
    }

    /// Escape closes the corner tool, thus the next corners are a new group.
    pub(crate) fn leave_corner_tool(&mut self) {
        self.end_corner_groups(self.is_active(FILLET), self.is_active(CHAMFER));
    }

    fn end_corner_groups(&mut self, fillets: bool, chamfers: bool) {
        let sessions = &mut self.state.session_scalars.sketch.sketch_wire_sessions;
        for session in sessions.values_mut() {
            if fillets {
                session.end_fillet_group();
            }
            if chamfers {
                session.end_chamfer_group();
            }
        }
    }
}
