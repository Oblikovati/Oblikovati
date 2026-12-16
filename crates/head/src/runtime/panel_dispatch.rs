// SPDX-License-Identifier: GPL-2.0-only
//! Declarative bounded-context panel dispatch for [`DesktopRuntime`].

use super::DesktopRuntime;
use oblikovati_command_core::ToolLaunchMode;
use oblikovati_workspace::DocumentFiles;

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn try_open_declarative_panel(&mut self, command_id: &str) -> bool {
        self.try_open_modeling_panel(command_id) || self.try_open_sketch_or_shell_panel(command_id)
    }

    fn try_open_modeling_panel(&mut self, command_id: &str) -> bool {
        if let Some(kind) = oblikovati_gui::DrawingPanelKind::from_command_id(command_id) {
            self.open_drawing_panel(kind, ToolLaunchMode::Create);
            return true;
        }
        if let Some(kind) = oblikovati_gui::AssemblyPanelKind::from_command_id(command_id) {
            self.open_assembly_panel(kind, ToolLaunchMode::Create);
            return true;
        }
        if let Some(kind) = oblikovati_gui::PartPanelKind::from_command_id(command_id) {
            self.open_part_panel(kind, ToolLaunchMode::Create);
            return true;
        }
        if let Some(kind) = oblikovati_gui::SurfacingPanelKind::from_command_id(command_id) {
            self.open_surfacing_panel(kind, ToolLaunchMode::Create);
            return true;
        }
        false
    }

    fn try_open_sketch_or_shell_panel(&mut self, command_id: &str) -> bool {
        if let Some(kind) = oblikovati_gui::SketchPanelKind::from_command_id(command_id) {
            self.open_sketch_panel(kind, ToolLaunchMode::Create);
            return true;
        }
        if let Some(kind) = oblikovati_gui::Sketch3DPanelKind::from_command_id(command_id) {
            self.open_sketch3d_panel(kind, ToolLaunchMode::Create);
            return true;
        }
        if let Some(kind) = oblikovati_gui::ShellPanelKind::from_command_id(command_id) {
            self.open_shell_panel(kind);
            return true;
        }
        false
    }
}
