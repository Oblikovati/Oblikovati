// SPDX-License-Identifier: GPL-2.0-only
//! Auxiliary dockable dialogs for Assembly Joint Drive, Modify, Prompt, Conflict, and Diagnose.
use crate::GuiShellAction;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::assembly_joint_dialog::types::{
    GuiAssemblyJointAction, GuiJointConflictChoice, GuiJointConflictKind, GuiJointConflictSnapshot,
    GuiJointDiagnoseSnapshot, GuiJointDriveSnapshot, GuiJointModifySnapshot,
    GuiJointPromptSnapshot,
};
use crate::declarative::view_models::assembly_dialogs::{
    GuiDriveIncrementMode as DriveIncrementMode, GuiDriveRepetitionMode as DriveRepetitionMode,
};
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::{Condition, StyleColor, Ui};

const DRIVE_TITLE: &str = "Drive Joint";
const MODIFY_TITLE: &str = "Modify Joint";
const PROMPT_TITLE: &str = "Joint Confirmation";
const CONFLICT_TITLE: &str = "Joint Conflict";
const DIAGNOSE_TITLE: &str = "Relationship Conflict Analysis";
const ERR_COLOR: [f32; 4] = [0.95, 0.25, 0.25, 1.0];

#[derive(Default)]
pub(super) struct JointDriveDialog {
    dock: DockableState,
}
impl DockableWindow for JointDriveDialog {}

impl JointDriveDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(DRIVE_TITLE, &self.dock)
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        drive: &GuiJointDriveSnapshot,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut open = true;
        let size = if drive.expanded {
            [420.0, 440.0]
        } else {
            [420.0, 290.0]
        };
        Self::dockable_window(ui, DRIVE_TITLE, &mut open)
            .position([area.left + 80.0, area.top + 80.0], Condition::FirstUseEver)
            .size(size, Condition::Always)
            .build(|| draw_drive_body(ui, drive, actions));
        if !open {
            push(actions, GuiAssemblyJointAction::DriveCancel);
        }
    }
}

fn draw_drive_body(ui: &Ui, drive: &GuiJointDriveSnapshot, actions: &mut Vec<GuiShellAction>) {
    ui.text(&drive.relationship_name);
    if drive.available_parameters.len() > 1 {
        if let Some(_c) = ui.begin_combo("Parameter", drive.selected_parameter.label()) {
            for &param in &drive.available_parameters {
                let sel = param == drive.selected_parameter;
                if ui.selectable_config(param.label()).selected(sel).build() {
                    push(actions, GuiAssemblyJointAction::DriveSelectParameter(param));
                }
            }
        }
    } else {
        ui.text(format!("Parameter: {}", drive.selected_parameter.label()));
    }
    ui.text(format!("Position: {}", drive.position_text));
    let mut start = drive.start_text.clone();
    if ui.input_text("Start", &mut start).build() {
        push(actions, GuiAssemblyJointAction::DriveSetStart(start));
    }
    let mut end = drive.end_text.clone();
    if ui.input_text("End", &mut end).build() {
        push(actions, GuiAssemblyJointAction::DriveSetEnd(end));
    }
    ui.text(format!("Pause Delay: {}", drive.pause_delay_text));
    if ui.button("<<") || ui.button("Play Reverse") {
        push(actions, GuiAssemblyJointAction::DrivePlayBackward);
    }
    ui.same_line();
    if ui.button("Play Forward") {
        push(actions, GuiAssemblyJointAction::DrivePlayForward);
    }
    ui.same_line();
    let mut min_rec = drive.minimize_during_recording;
    let _ = ui.checkbox("Minimize dialog during recording", &mut min_rec);
    if ui.button(if drive.expanded { "Less <<" } else { "More >>" }) {
        push(
            actions,
            GuiAssemblyJointAction::DriveSetExpanded(!drive.expanded),
        );
    }
    if drive.expanded {
        ui.separator();
        let mut adapt = drive.drive_adaptivity;
        let _ = ui.checkbox("Drive Adaptivity", &mut adapt);
        let mut coll = drive.collision_detection;
        let _ = ui.checkbox("Collision Detection", &mut coll);
        if ui.radio_button_bool(
            "Amount of value",
            drive.increment_mode == DriveIncrementMode::AmountOfValue,
        ) {
            push(
                actions,
                GuiAssemblyJointAction::DriveSetIncrementMode(DriveIncrementMode::AmountOfValue),
            );
        }
        ui.same_line();
        if ui.radio_button_bool(
            "Total number of steps",
            drive.increment_mode == DriveIncrementMode::TotalSteps,
        ) {
            push(
                actions,
                GuiAssemblyJointAction::DriveSetIncrementMode(DriveIncrementMode::TotalSteps),
            );
        }
        if ui.radio_button_bool(
            "Start/End",
            drive.repetition_mode == DriveRepetitionMode::StartEnd,
        ) {
            push(
                actions,
                GuiAssemblyJointAction::DriveSetRepetitionMode(DriveRepetitionMode::StartEnd),
            );
        }
        ui.same_line();
        if ui.radio_button_bool(
            "Start/End/Start",
            drive.repetition_mode == DriveRepetitionMode::StartEndStart,
        ) {
            push(
                actions,
                GuiAssemblyJointAction::DriveSetRepetitionMode(DriveRepetitionMode::StartEndStart),
            );
        }
        ui.text(format!("AVI rate: {}", drive.avi_rate_text));
    }
    ui.separator();
    if ui.button("OK") {
        push(actions, GuiAssemblyJointAction::DriveAccept);
    }
    ui.same_line();
    if ui.button("Cancel") {
        push(actions, GuiAssemblyJointAction::DriveCancel);
    }
}

#[derive(Default)]
pub(super) struct JointModifyDialog {
    dock: DockableState,
}
impl DockableWindow for JointModifyDialog {}

impl JointModifyDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(MODIFY_TITLE, &self.dock)
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        modify: &GuiJointModifySnapshot,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut open = true;
        Self::dockable_window(ui, MODIFY_TITLE, &mut open)
            .position(
                [area.left + 140.0, area.top + 100.0],
                Condition::FirstUseEver,
            )
            .size([280.0, 140.0], Condition::FirstUseEver)
            .build(|| {
                if modify.show_gap {
                    let mut text = modify.gap_text.clone();
                    let _e = modify
                        .gap_invalid
                        .then(|| ui.push_style_color(StyleColor::Text, ERR_COLOR));
                    if ui.input_text("Gap", &mut text).build() {
                        push(actions, GuiAssemblyJointAction::ModifySetGap(text));
                    }
                }
                if modify.show_angular {
                    let mut text = modify.angular_text.clone();
                    let _e = modify
                        .angular_invalid
                        .then(|| ui.push_style_color(StyleColor::Text, ERR_COLOR));
                    if ui.input_text("Angular", &mut text).build() {
                        push(actions, GuiAssemblyJointAction::ModifySetAngular(text));
                    }
                }
                if modify.show_linear {
                    let mut text = modify.linear_text.clone();
                    let _e = modify
                        .linear_invalid
                        .then(|| ui.push_style_color(StyleColor::Text, ERR_COLOR));
                    if ui.input_text("Linear", &mut text).build() {
                        push(actions, GuiAssemblyJointAction::ModifySetLinear(text));
                    }
                }
                let ok_d = ui.begin_disabled(!modify.accept_enabled);
                if ui.button("Accept") {
                    push(actions, GuiAssemblyJointAction::ModifyAccept);
                }
                drop(ok_d);
                ui.same_line();
                if ui.button("Cancel") {
                    push(actions, GuiAssemblyJointAction::ModifyCancel);
                }
            });
        if !open {
            push(actions, GuiAssemblyJointAction::ModifyCancel);
        }
    }
}

#[derive(Default)]
pub(super) struct JointPromptDialog {
    dock: DockableState,
}
impl DockableWindow for JointPromptDialog {}

impl JointPromptDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(PROMPT_TITLE, &self.dock)
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        prompt: &GuiJointPromptSnapshot,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut open = true;
        Self::dockable_window(ui, PROMPT_TITLE, &mut open)
            .position(
                [area.left + 160.0, area.top + 140.0],
                Condition::FirstUseEver,
            )
            .size([380.0, 130.0], Condition::FirstUseEver)
            .build(|| {
                ui.text_wrapped(&prompt.message);
                if ui.button("Yes") {
                    push(actions, GuiAssemblyJointAction::PromptAnswer(true));
                }
                ui.same_line();
                if ui.button("No") {
                    push(actions, GuiAssemblyJointAction::PromptAnswer(false));
                }
            });
        if !open {
            push(actions, GuiAssemblyJointAction::PromptAnswer(false));
        }
    }
}

#[derive(Default)]
pub(super) struct JointConflictDialog {
    dock: DockableState,
}
impl DockableWindow for JointConflictDialog {}

impl JointConflictDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(CONFLICT_TITLE, &self.dock)
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        conflict: &GuiJointConflictSnapshot,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut open = true;
        Self::dockable_window(ui, CONFLICT_TITLE, &mut open)
            .position(
                [area.left + 160.0, area.top + 160.0],
                Condition::FirstUseEver,
            )
            .size([420.0, 190.0], Condition::FirstUseEver)
            .build(|| {
                ui.text_wrapped(&conflict.message);
                if ui.button("Edit the relationship") {
                    push(
                        actions,
                        GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::Edit),
                    );
                }
                match conflict.kind {
                    GuiJointConflictKind::PlaceOrEdit => {
                        if ui.button("Cancel the operation") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::Cancel,
                                ),
                            );
                        }
                        if ui.button("Accept the relationship") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::Accept,
                                ),
                            );
                        }
                    }
                    GuiJointConflictKind::ProtectLocked => {
                        if ui.button("Undo this operation") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::UndoOperation,
                                ),
                            );
                        }
                        if ui.button("Continue") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::Continue,
                                ),
                            );
                        }
                    }
                    GuiJointConflictKind::UnsuppressConflicting => {
                        if ui.button("Undo this change to suppression status") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::UndoSuppression,
                                ),
                            );
                        }
                        if ui.button("Continue") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::Continue,
                                ),
                            );
                        }
                    }
                }
                if ui.button("Diagnose the relationship") {
                    push(
                        actions,
                        GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::Diagnose),
                    );
                }
            });
        if !open {
            push(
                actions,
                GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::Cancel),
            );
        }
    }
}

#[derive(Default)]
pub(super) struct JointDiagnoseDialog {
    dock: DockableState,
}
impl DockableWindow for JointDiagnoseDialog {}

impl JointDiagnoseDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(DIAGNOSE_TITLE, &self.dock)
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        diag: &GuiJointDiagnoseSnapshot,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut open = true;
        Self::dockable_window(ui, DIAGNOSE_TITLE, &mut open)
            .position(
                [area.left + 120.0, area.top + 120.0],
                Condition::FirstUseEver,
            )
            .size([420.0, 260.0], Condition::FirstUseEver)
            .build(|| {
                if diag.solve_failed {
                    ui.text_colored(ERR_COLOR, "Solve Result: Failed");
                } else {
                    ui.text("Solve Result: Healthy");
                }
                let _ = ui.radio_button_bool(
                    "Suppress broken relationships",
                    diag.suppress_broken_selected,
                );
                let _ = ui.radio_button_bool(
                    "Delete broken relationships",
                    !diag.suppress_broken_selected,
                );
                {
                    let _check_disabled = ui.begin_disabled(true);
                    let _ = ui.button("Check");
                }
                let mut only = diag.display_only_conflicting;
                if ui.checkbox("Display only conflicting relationships", &mut only) {
                    push(
                        actions,
                        GuiAssemblyJointAction::DiagnoseSetDisplayOnlyConflicting(only),
                    );
                }
                for (occ, rel) in &diag.tree_entries {
                    ui.text(format!("{occ} -> {rel}"));
                }
                if ui.button("Cancel") {
                    push(actions, GuiAssemblyJointAction::DiagnoseCancel);
                }
            });
        if !open {
            push(actions, GuiAssemblyJointAction::DiagnoseCancel);
        }
    }
}

fn push(actions: &mut Vec<GuiShellAction>, action: GuiAssemblyJointAction) {
    actions.push(GuiShellAction::AssemblyJoint(Box::new(action)));
}
