// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Copy Components dialog hosting Status and File Names stages.
mod file_names_stage;
mod status_stage;
mod types;

pub use types::{
    GuiCopyComponentsAction, GuiCopyComponentsRow, GuiCopyComponentsStage, GuiCopyComponentsState,
};

use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{Key, Ui};

const WINDOW_TITLE: &str = "Copy Components";

#[derive(Default)]
pub(crate) struct CopyComponentsDialog {
    dock_state: crate::dockable_lifecycle::DockableState,
    file_buffers: file_names_stage::FileNameBuffers,
}

impl DockableWindow for CopyComponentsDialog {}

impl CopyComponentsDialog {
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(WINDOW_TITLE, &self.dock_state)
    }

    pub(crate) fn synchronize(&mut self, state: &GuiCommandState) {
        let dialog_open = state.copy_components.as_ref().is_some_and(|copy| {
            matches!(
                copy.stage,
                GuiCopyComponentsStage::Status | GuiCopyComponentsStage::FileNames
            )
        });
        self.dock_state.set_open(dialog_open);
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.dock_state.is_open() {
            self.dock_state.set_open(false);
            actions.push(GuiShellAction::CopyComponents(
                GuiCopyComponentsAction::Cancel,
            ));
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(copy_state) = state.copy_components.as_ref() else {
            self.dock_state.set_open(false);
            return;
        };
        if !matches!(
            copy_state.stage,
            GuiCopyComponentsStage::Status | GuiCopyComponentsStage::FileNames
        ) {
            self.dock_state.set_open(false);
            return;
        }
        Self::fit_dockable(ui, WINDOW_TITLE, [460., 340.], [560., 400.]);
        let mut open = true;
        Self::dockable_window(ui, WINDOW_TITLE, &mut open).build(|| {
            crate::accessibility::record_dialog(ui, WINDOW_TITLE);
            match copy_state.stage {
                GuiCopyComponentsStage::Status => status_stage::draw(ui, copy_state, actions),
                GuiCopyComponentsStage::FileNames => {
                    file_names_stage::draw(ui, copy_state, &mut self.file_buffers, actions)
                }
                GuiCopyComponentsStage::Placing => {}
            }
            if ui.is_window_focused() && ui.is_key_pressed(Key::Escape) {
                actions.push(GuiShellAction::CopyComponents(
                    GuiCopyComponentsAction::Cancel,
                ));
            }
        });
        if !open {
            self.dock_state.set_open(false);
            actions.push(GuiShellAction::CopyComponents(
                GuiCopyComponentsAction::Cancel,
            ));
        }
    }
}
