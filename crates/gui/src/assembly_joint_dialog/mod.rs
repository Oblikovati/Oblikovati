// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Place/Edit Joint dialog suite for the Assembly environment.
mod auxiliary_dialogs;
mod controls;
mod types;

pub use types::{
    GuiAssemblyJointAction, GuiAssemblyJointState, GuiJointConflictChoice, GuiJointConflictKind,
    GuiJointConflictSnapshot, GuiJointDiagnoseSnapshot, GuiJointDialogSnapshot,
    GuiJointDriveSnapshot, GuiJointMode, GuiJointModifySnapshot, GuiJointPromptKind,
    GuiJointPromptSnapshot, JOINT_TOOLTIP_BODY_1, JOINT_TOOLTIP_BODY_2, JOINT_TOOLTIP_BODY_3,
    JOINT_TOOLTIP_FOOTER, JOINT_TOOLTIP_ILLUSTRATION, JOINT_TOOLTIP_TITLE,
};

use crate::{
    GuiCommandState, GuiShellAction,
    application::document_creation::workspaces::WorkspaceArea,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
};
use auxiliary_dialogs::{
    JointConflictDialog, JointDiagnoseDialog, JointDriveDialog, JointModifyDialog,
    JointPromptDialog,
};
use imgui::{Condition, Ui};

const PLACE_TITLE: &str = "Place Joint";
const EDIT_TITLE: &str = "Edit Joint";

#[derive(Default)]
pub(crate) struct AssemblyJointDialog {
    dock: DockableState,
    drive: JointDriveDialog,
    modify: JointModifyDialog,
    prompt: JointPromptDialog,
    conflict: JointConflictDialog,
    diagnose: JointDiagnoseDialog,
}

impl DockableWindow for AssemblyJointDialog {}

impl AssemblyJointDialog {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(PLACE_TITLE, &self.dock)?;
        self.drive.register_dockable(registry)?;
        self.modify.register_dockable(registry)?;
        self.prompt.register_dockable(registry)?;
        self.conflict.register_dockable(registry)?;
        self.diagnose.register_dockable(registry)?;
        Ok(())
    }

    pub(crate) fn status_prompt<'a>(&self, state: &'a GuiCommandState) -> Option<&'a str> {
        state
            .assembly_joint
            .as_ref()
            .and_then(|aj| aj.dialog.as_ref())
            .map(|d| d.status_prompt.as_str())
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(aj) = state.assembly_joint.as_ref() else {
            return;
        };
        if let Some(dialog) = aj.dialog.as_ref() {
            let mut keep_open = true;
            let title = match dialog.mode {
                GuiJointMode::Place => PLACE_TITLE,
                GuiJointMode::Edit(_) => EDIT_TITLE,
            };
            Self::dockable_window(ui, title, &mut keep_open)
                .position([area.left + 24.0, area.top + 24.0], Condition::FirstUseEver)
                .size([420.0, 340.0], Condition::FirstUseEver)
                .build(|| {
                    crate::accessibility::record_dialog(ui, title);
                    controls::draw_dialog_body(ui, dialog, actions);
                });
            if !keep_open {
                actions.push(GuiShellAction::AssemblyJoint(Box::new(
                    GuiAssemblyJointAction::Close,
                )));
            }
        }
        if let Some(drive) = aj.drive.as_ref() {
            self.drive.panel(ui, drive, area, actions);
        }
        if let Some(modify) = aj.modify.as_ref() {
            self.modify.panel(ui, modify, area, actions);
        }
        if let Some(prompt) = aj.prompt.as_ref() {
            self.prompt.panel(ui, prompt, area, actions);
        }
        if let Some(conflict) = aj.conflict.as_ref() {
            self.conflict.panel(ui, conflict, area, actions);
        }
        if let Some(diag) = aj.diagnose.as_ref() {
            self.diagnose.panel(ui, diag, area, actions);
        }
    }
}
