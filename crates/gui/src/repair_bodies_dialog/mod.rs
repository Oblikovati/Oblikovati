// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Repair Bodies entry dialog and Repair Environment tool host (#3918).
pub(crate) mod overlay;
mod tools;
mod tools_modify;
pub mod types;

use crate::dockable_window::DockableWindow;
use crate::widget_abi;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use imgui::{Condition, Ui, WindowFlags};
pub use types::{
    GuiRepairBodiesAction, GuiRepairBodiesEntrySeed, GuiRepairBodiesPick,
    GuiRepairEnvironmentState, GuiRepairIntersectMethod, GuiRepairIntersectTarget,
    GuiRepairNormalArrow, GuiRepairReverseMode, GuiRepairStitchMode, GuiRepairToolKind,
};

pub(super) const PANEL_WINDOW_TITLE: &str = "Repair Bodies";

#[derive(Default)]
pub(crate) struct RepairBodiesDialog {
    dock: crate::dockable_lifecycle::DockableState,
    document: Option<u64>,
    selected_body: Option<(Vec<u8>, String)>,
    consumed_pick: Option<u64>,
    tools: tools::RepairToolLocalState,
}

impl DockableWindow for RepairBodiesDialog {}

impl RepairBodiesDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(PANEL_WINDOW_TITLE, &self.dock)
    }

    pub(crate) fn open(&mut self, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        self.document = state.document;
        self.selected_body = None;
        self.consumed_pick = state.repair_bodies_pick.as_ref().map(|pick| pick.sequence);
        self.dock.set_open(true);
        actions.push(GuiShellAction::RepairBodies(GuiRepairBodiesAction::Open));
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.dock.is_open() {
            self.dock.set_open(false);
            self.document = None;
            self.selected_body = None;
            actions.push(GuiShellAction::RepairBodies(GuiRepairBodiesAction::Clear));
        }
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if self.dock.is_open()
            && (self.document != state.document
                || state.authoring != GuiAuthoringContext::Part
                || state.repair_environment.is_some())
        {
            self.close(actions);
            return;
        }
        if !self.dock.is_open() {
            return;
        }
        if let Some(pick) = &state.repair_bodies_pick
            && Some(pick.sequence) != self.consumed_pick
            && pick.document == state.document.unwrap_or(0)
        {
            self.consumed_pick = Some(pick.sequence);
            if let Some((key, name)) = &pick.qualifying_body {
                self.selected_body = Some((key.clone(), name.clone()));
            }
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: crate::application::document_creation::workspaces::WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if let Some(env) = &state.repair_environment {
            tools::draw_active_tool_dialog(ui, env, area, &mut self.tools, actions);
            return;
        }
        if !self.dock.is_open() {
            return;
        }
        let pos = [area.left + 16.0, area.top + 16.0];
        widget_abi::window_geometry(ui, pos, [276.0, 0.0], Condition::Appearing);
        let mut open = true;
        let mut commit = false;
        let mut cancel = false;
        ui.window(PANEL_WINDOW_TITLE)
            .opened(&mut open)
            .always_auto_resize(true)
            .flags(WindowFlags::NO_COLLAPSE | WindowFlags::NO_DOCKING)
            .build(|| {
                ui.text("Bodies");
                match &self.selected_body {
                    Some((_, name)) => ui.text(format!("Selected: {name}")),
                    None => ui.text_disabled("Select qualifying base solid body"),
                }
                ui.separator();
                let ok_enabled = self.selected_body.is_some();
                {
                    let _d = ui.begin_disabled(!ok_enabled);
                    if widget_abi::button(ui, "OK", [80.0, 0.0]) && ok_enabled {
                        commit = true;
                    }
                }
                ui.same_line();
                if widget_abi::button(ui, "Cancel", [80.0, 0.0]) {
                    cancel = true;
                }
            });
        if commit
            && let (Some(document), Some(generation), Some((source_body, source_name))) = (
                state.document,
                state.document_generation,
                self.selected_body.take(),
            )
        {
            self.dock.set_open(false);
            self.document = None;
            actions.push(GuiShellAction::RepairBodies(
                GuiRepairBodiesAction::Commit {
                    document,
                    generation,
                    source_body,
                    source_name,
                },
            ));
        } else if cancel || !open {
            self.close(actions);
        }
    }
}
