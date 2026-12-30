// SPDX-License-Identifier: GPL-2.0-only
//! The direction of the camera for a surface tool that projects along the view (#4405).

use super::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::DocumentFiles;

/// The tools with this choice, and the hidden field that takes the direction.
const TOOLS: [&str; 1] = ["Surface.PlanarizeCurve"];
const CHOICE: (&str, &str) = ("projection", "View");
const DIRECTION: &str = "viewDirection";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The tool keeps the direction that the camera has when the user chooses the view.
    pub(super) fn follow_view_projection(&mut self, field: &str, value: &PanelValue) {
        let tool = self.workspace.repl().active_tool();
        let has_choice = tool.is_some_and(|tool| TOOLS.contains(&tool.command_id()));
        let is_view = matches!(value, PanelValue::Choice(choice) if choice == CHOICE.1);
        if !has_choice || field != CHOICE.0 || !is_view {
            return;
        }
        let camera = self.workspace.camera();
        let direction: [f64; 3] =
            std::array::from_fn(|axis| camera.eye[axis] - camera.target[axis]);
        let text = direction.map(|part| part.to_string()).join(",");
        self.workspace
            .edit_active_tool_field(DIRECTION, PanelValue::Text(text));
    }
}
