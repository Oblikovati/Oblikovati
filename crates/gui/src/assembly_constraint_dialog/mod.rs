// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Place/Edit Constraint dialog suite for the Assembly environment.
mod auxiliary_dialogs;
mod controls;
mod drive_dialog;
mod types;

pub use crate::assembly_joint_dialog::*;
pub use types::{
    GuiAssemblyConstraintAction, GuiAssemblyConstraintMode, GuiAssemblyConstraintState,
    GuiConflictChoice, GuiConflictDialogSnapshot, GuiConflictKind, GuiConstraintDialogSnapshot,
    GuiConstraintUcsEntry, GuiDriveDialogSnapshot, GuiModifyDialogSnapshot,
    GuiRecoverDialogSnapshot, GuiRecoverStage, GuiRecoverTreatment, GuiRelationshipEntry,
};

use crate::{
    GuiCommandState, GuiShellAction,
    application::document_creation::workspaces::WorkspaceArea,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
};
use auxiliary_dialogs::{AssemblyConflictDialog, AssemblyModifyDialog, AssemblyRecoverDialog};
use drive_dialog::AssemblyDriveDialog;
use imgui::{Condition, Ui};

const PLACE_TITLE: &str = "Place Constraint";
const EDIT_TITLE: &str = "Edit Constraint";

#[derive(Default)]
pub(crate) struct AssemblyConstraintDialog {
    dock: DockableState,
    drive: AssemblyDriveDialog,
    modify: AssemblyModifyDialog,
    conflict: AssemblyConflictDialog,
    recover: AssemblyRecoverDialog,
}

impl DockableWindow for AssemblyConstraintDialog {}

impl AssemblyConstraintDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(PLACE_TITLE, &self.dock)?;
        self.drive.register_dockable(registry)?;
        self.modify.register_dockable(registry)?;
        self.conflict.register_dockable(registry)?;
        self.recover.register_dockable(registry)?;
        Ok(())
    }

    pub(crate) fn status_prompt<'a>(&self, state: &'a GuiCommandState) -> Option<&'a str> {
        state
            .assembly_constraint
            .as_ref()
            .and_then(|ac| ac.dialog.as_ref())
            .map(|d| d.status_prompt.as_str())
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(ac) = state.assembly_constraint.as_ref() else {
            return;
        };
        if let Some(dialog) = ac.dialog.as_ref() {
            let mut keep_open = true;
            let title = match dialog.mode {
                GuiAssemblyConstraintMode::Place => PLACE_TITLE,
                GuiAssemblyConstraintMode::Edit(_) => EDIT_TITLE,
            };
            let pos = [area.left + 24.0, area.top + 24.0];
            let size = if dialog.expanded {
                [460.0, 470.0]
            } else {
                [460.0, 320.0]
            };
            Self::dockable_window(ui, title, &mut keep_open)
                .position(pos, Condition::FirstUseEver)
                .size(size, Condition::FirstUseEver)
                .build(|| {
                    crate::accessibility::record_dialog(ui, title);
                    controls::draw_dialog_body(ui, dialog, actions);
                });
            if !keep_open {
                actions.push(GuiShellAction::AssemblyConstraint(
                    GuiAssemblyConstraintAction::Close,
                ));
            }
        }
        if let Some(drive) = ac.drive.as_ref() {
            self.drive.panel(ui, drive, area, actions);
        }
        if let Some(modify) = ac.modify.as_ref() {
            self.modify.panel(ui, modify, area, actions);
        }
        if let Some(conflict) = ac.conflict.as_ref() {
            self.conflict.panel(ui, conflict, area, actions);
        }
        if let Some(recover) = ac.recover.as_ref() {
            self.recover.panel(ui, recover, area, actions);
        }
    }
}
