// SPDX-License-Identifier: GPL-2.0-only
//! Tell the Chamfer panel how long its edge is, thus it can show the driven dimension (#4425).

use crate::Workspace;
use oblikovati_command_core::PanelValue;
use oblikovati_storage::DocumentFiles;

const COMMAND: &str = "Modify.Chamfer";
const EDGE_LENGTH: &str = "edge_length";

impl<F: DocumentFiles> Workspace<F> {
    /// Measure the selected edge after a change of the field `edges`.
    pub(crate) fn follow_chamfer_edge(&mut self, field_id: &str) {
        let tool = self.repl().active_tool();
        let Some(tool) = tool.filter(|tool| field_id == "edges" && tool.command_id() == COMMAND)
        else {
            return;
        };
        let edges = match tool.commit_values().remove("edges") {
            Some(PanelValue::Selection(edges)) => edges,
            _ => Vec::new(),
        };
        // Zero tells that there is not one edge with a length; the panel then shows no value, and
        // OK refuses a partial chamfer with the reason.
        let length = match edges.as_slice() {
            [edge] => self.edge_length(edge).unwrap_or(0.0),
            _ => 0.0,
        };
        let value = PanelValue::Expression(format!("{length} cm"));
        self.state.repl.apply_panel_edit(EDGE_LENGTH, value);
    }

    fn edge_length(&mut self, edge: &str) -> Option<f64> {
        let id = self.picked_part().ok()?;
        let (evaluated, _) = self.part_with_result(id).ok()?;
        evaluated.edge_length(edge).ok()
    }
}
