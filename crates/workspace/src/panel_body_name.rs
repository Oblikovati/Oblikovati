// SPDX-License-Identifier: GPL-2.0-only
//! Show the name of the body that the feature in the panel makes (#4424, #4425).

use crate::Workspace;
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::DatumFeatureId;
use oblikovati_part::{EvaluatedPart, PartFeatureSlice};
use oblikovati_storage::DocumentFiles;

/// The fields that tell if the feature makes a body, and of which type.
const CAUSES: [&str; 2] = ["boolean", "surface"];

impl<F: DocumentFiles> Workspace<F> {
    /// The name follows the operation and the output type of the open panel.
    pub(crate) fn follow_body_name(&mut self, field_id: &str) {
        if !CAUSES.contains(&field_id) {
            return;
        }
        let Some(mut tool) = self.state.repl.take_active_tool() else {
            return;
        };
        self.show_body_name(tool.as_mut());
        self.state.repl.restore_active_tool(tool);
    }

    /// New material joins the solid that the part has, and the first one makes the solid.
    pub(crate) fn show_first_operation(
        &mut self,
        tool: &mut dyn InteractiveTool,
        operation: impl FnOnce(&str, &EvaluatedPart) -> Option<&'static str>,
    ) {
        if tool.launch_mode() != ToolLaunchMode::Create {
            return;
        }
        let Ok(part) = self.picked_part() else {
            return;
        };
        let Ok((evaluated, _)) = self.part_with_result(part) else {
            return;
        };
        if let Some(operation) = operation(tool.command_id(), &evaluated) {
            tool.on_panel_edit("boolean", PanelValue::Choice(operation.into()));
        }
    }

    /// Put the name in the panel of `tool`. A name that the user typed stays there. A panel
    /// without such a field, and a part without a result, do not change.
    pub(crate) fn show_body_name(&mut self, tool: &mut dyn InteractiveTool) {
        let Ok(part) = self.picked_part() else {
            return;
        };
        if !has_body_name_control(tool) {
            return;
        }
        let target = match tool.launch_mode() {
            ToolLaunchMode::Edit { target_id } => Some(DatumFeatureId(target_id.raw())),
            ToolLaunchMode::Create => None,
        };
        let Ok((evaluated, part)) = self.part_with_result(part) else {
            return;
        };
        let (panel, values) = ((tool.command_id(), target), tool.commit_values());
        if let Some(name) = PartFeatureSlice::shown_body_name(part, &evaluated, panel, &values) {
            tool.on_panel_edit(PartFeatureSlice::BODY_NAME, PanelValue::Text(name));
        }
    }
}

fn has_body_name_control(tool: &dyn InteractiveTool) -> bool {
    tool.panel_spec()
        .sections
        .iter()
        .flat_map(|section| &section.controls)
        .any(|control| control.id() == PartFeatureSlice::BODY_NAME)
}
