// SPDX-License-Identifier: GPL-2.0-only
//! An arc of two points and a radius is on the side of the pointer when the user types the radius
//! (#4405).
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A point of the arc that waits for its radius, and the field for its side.
    fn waiting_arc(&self) -> Option<(Option<[f64; 3]>, &'static str)> {
        let part = self.workspace.active_document()?.as_part()?;
        let tool = self.workspace.repl().active_tool()?;
        let values = tool.commit_values();
        part.document().arc_side(tool.command_id(), &values)
    }

    /// Give the place of the pointer to the arc, before the tool gets the typed radius.
    pub(in crate::runtime) fn tell_arc_side(&mut self, line: &str) {
        if line.trim().parse::<f64>().is_err() {
            return;
        }
        let Some((point, field)) = self.waiting_arc() else {
            return;
        };
        let beside = point.unwrap_or(self.current_camera.target);
        let pointer = self.cursor_over_model();
        let place = pointer.and_then(|pixel| self.point_beside(pixel, beside).ok());
        let tool = self.workspace.repl_mut().active_tool_mut();
        if let Some((tool, [x, y, z])) = tool.zip(place) {
            let side = PanelValue::Selection(vec![format!("{x},{y},{z}")]);
            let _ = tool.on_panel_edit(field, side);
        }
    }
}

#[cfg(test)]
#[path = "arc_side_tests.rs"]
mod tests;
