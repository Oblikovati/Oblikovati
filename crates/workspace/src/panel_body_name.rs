// SPDX-License-Identifier: GPL-2.0-only
//! Show the name of the body that the feature in the panel makes (#4424, #4425).

use crate::Workspace;
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolLaunchMode};
use oblikovati_foundation::DatumFeatureId;
use oblikovati_part::PartFeatureSlice;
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

    /// A new revolution or sweep joins the solid that the part has. The first one makes the solid.
    pub(crate) fn join_first_solid(&mut self, tool: &mut dyn InteractiveTool) {
        let is_new = tool.launch_mode() == ToolLaunchMode::Create;
        if !is_new || !["Create.Revolve", "Create.Sweep"].contains(&tool.command_id()) {
            return;
        }
        let Ok(part) = self.picked_part() else {
            return;
        };
        let Ok((evaluated, _)) = self.part_with_result(part) else {
            return;
        };
        if evaluated.has_solid() {
            tool.on_panel_edit("boolean", PanelValue::Choice("Join".into()));
        }
    }

    /// Put the name in the panel of `tool`. A name that the user typed stays there. A panel
    /// without such a field, and a part without a result, do not change.
    pub(crate) fn show_body_name(&mut self, tool: &mut dyn InteractiveTool) {
        let Ok(part) = self.picked_part() else {
            return;
        };
        let target = match tool.launch_mode() {
            ToolLaunchMode::Edit { target_id } => Some(DatumFeatureId(target_id.raw())),
            ToolLaunchMode::Create => None,
        };
        let has_name = |tool: &dyn InteractiveTool| {
            let sections = tool.panel_spec().sections;
            let mut controls = sections.iter().flat_map(|section| &section.controls);
            controls.any(|control| control.id() == PartFeatureSlice::BODY_NAME)
        };
        if !has_name(tool) {
            return;
        }
        let Ok((evaluated, part)) = self.part_with_result(part) else {
            return;
        };
        let (panel, values) = ((tool.command_id(), target), tool.commit_values());
        let name = PartFeatureSlice::shown_body_name(part, &evaluated, panel, &values);
        if let Some(name) = name {
            tool.on_panel_edit(PartFeatureSlice::BODY_NAME, PanelValue::Text(name));
        }
    }
}
