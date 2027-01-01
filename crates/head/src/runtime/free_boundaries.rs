// SPDX-License-Identifier: GPL-2.0-only
//! Tells the open Boundary Patch panel which of its boundaries are free curves (#4405).
//!
//! A free curve has other continuity choices than the edge of a surface. The panel knows only the
//! text of a pick, and this text does not tell which body has the edge.

use super::DesktopRuntime;
use oblikovati_api::wire::BodyInfo;
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::DocumentFiles;

const COMMAND: &str = "Surface.BoundaryPatch";
const EDGES: &str = "edges";
/// The field without a place in the panel that keeps the free curves, one on each line.
const FREE: &str = "freeBoundaries";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Write the free curves of the selection into the panel, when they are different now.
    pub(super) fn note_free_boundaries(&mut self) {
        let tool = self.workspace.repl().active_tool();
        let Some(tool) = tool.filter(|tool| tool.command_id() == COMMAND) else {
            return;
        };
        let values = tool.commit_values();
        let Some(PanelValue::Selection(picks)) = values.get(EDGES) else {
            return;
        };
        let noted = self.free_curves(picks);
        if values.get(FREE) != Some(&noted) {
            self.write_free_boundaries(noted);
        }
    }

    fn free_curves(&mut self, picks: &[String]) -> PanelValue {
        let bodies = self.listed_bodies().unwrap_or_default();
        let free = picks.iter().filter(|pick| is_free_curve(pick, &bodies));
        let free: Vec<_> = free.map(String::as_str).collect();
        PanelValue::Text(free.join("\n"))
    }

    fn write_free_boundaries(&mut self, noted: PanelValue) {
        let edited = self.workspace.edit_active_tool_field(FREE, noted);
        if !edited.error.is_empty() {
            self.status_message = edited.error;
        }
        self.show_tool_panel();
    }
}

/// A body without a face has only free curves.
fn is_free_curve(pick: &str, bodies: &[BodyInfo]) -> bool {
    let key = pick.strip_prefix("edge:").unwrap_or(pick);
    let has_edge = |body: &&BodyInfo| {
        let edges = body.edge_keys.as_deref().unwrap_or_default();
        edges.iter().any(|edge| edge == key)
    };
    let body = bodies.iter().find(has_edge);
    body.is_some_and(|body| body.face_keys.as_deref().unwrap_or_default().is_empty())
}
