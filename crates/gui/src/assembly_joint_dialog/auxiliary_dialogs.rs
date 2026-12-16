// SPDX-License-Identifier: GPL-2.0-only
//! Auxiliary dockable dialogs for Assembly Joint Drive, Modify, Prompt, Conflict, and Diagnose.
use crate::GuiShellAction;
use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::assembly_joint_dialog::types::*;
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
            [420.0, 490.0]
        } else {
            [420.0, 340.0]
        };
        Self::dockable_window(ui, DRIVE_TITLE, &mut open)
            .position([area.left + 80.0, area.top + 80.0], Condition::FirstUseEver)
            .size(size, Condition::Always)
            .build(|| {
                crate::accessibility::record_dialog(ui, DRIVE_TITLE);
                draw_drive_body(ui, drive, actions);
            });
        if !open {
            push(actions, GuiAssemblyJointAction::DriveCancel);
        }
    }
}

fn draw_drive_body(ui: &Ui, drive: &GuiJointDriveSnapshot, actions: &mut Vec<GuiShellAction>) {
    text_a11y(ui, &drive.relationship_name);
    if drive.available_parameters.len() > 1 {
        if let Some(_c) = ui.begin_combo("Parameter", drive.selected_parameter.label()) {
            for &param in &drive.available_parameters {
                let sel = param == drive.selected_parameter;
                let chosen = ui.selectable_config(param.label()).selected(sel).build();
                crate::accessibility::record_list_item(ui, param.label(), true);
                if chosen {
                    push(actions, GuiAssemblyJointAction::DriveSelectParameter(param));
                }
            }
        }
        crate::accessibility::record_list_item(ui, "Parameter", true);
    } else {
        text_a11y(
            ui,
            &format!("Parameter: {}", drive.selected_parameter.label()),
        );
    }
    text_a11y(ui, &format!("Position: {}", drive.position_text));
    let mut start = drive.start_text.clone();
    if input_text(ui, "Start", &mut start) {
        push(actions, GuiAssemblyJointAction::DriveSetStart(start));
    }
    let mut end = drive.end_text.clone();
    if input_text(ui, "End", &mut end) {
        push(actions, GuiAssemblyJointAction::DriveSetEnd(end));
    }
    let mut pause = drive.pause_delay_text.clone();
    let _ = input_text(ui, "Pause Delay", &mut pause);
    let play_rev = btn(ui, "<<");
    ui.same_line();
    if play_rev || btn(ui, "Play Reverse") {
        push(actions, GuiAssemblyJointAction::DrivePlayBackward);
    }
    ui.same_line();
    if btn(ui, "Play Forward") {
        push(actions, GuiAssemblyJointAction::DrivePlayForward);
    }
    ui.same_line();
    let mut min_rec = drive.minimize_during_recording;
    let _ =
        crate::accessibility::checkbox(ui, "Minimize dialog during recording", &mut min_rec, true);
    if btn(ui, if drive.expanded { "Less <<" } else { "More >>" }) {
        push(
            actions,
            GuiAssemblyJointAction::DriveSetExpanded(!drive.expanded),
        );
    }
    if drive.expanded {
        ui.separator();
        let mut adapt = drive.drive_adaptivity;
        let _ = crate::accessibility::checkbox(ui, "Drive Adaptivity", &mut adapt, true);
        let mut coll = drive.collision_detection;
        let _ = crate::accessibility::checkbox(ui, "Collision Detection", &mut coll, true);
        if crate::accessibility::radio_button_bool(
            ui,
            "Amount of value",
            drive.increment_mode == DriveIncrementMode::AmountOfValue,
            true,
        ) {
            push(
                actions,
                GuiAssemblyJointAction::DriveSetIncrementMode(DriveIncrementMode::AmountOfValue),
            );
        }
        ui.same_line();
        if crate::accessibility::radio_button_bool(
            ui,
            "Total number of steps",
            drive.increment_mode == DriveIncrementMode::TotalSteps,
            true,
        ) {
            push(
                actions,
                GuiAssemblyJointAction::DriveSetIncrementMode(DriveIncrementMode::TotalSteps),
            );
        }
        if crate::accessibility::radio_button_bool(
            ui,
            "Start/End",
            drive.repetition_mode == DriveRepetitionMode::StartEnd,
            true,
        ) {
            push(
                actions,
                GuiAssemblyJointAction::DriveSetRepetitionMode(DriveRepetitionMode::StartEnd),
            );
        }
        ui.same_line();
        if crate::accessibility::radio_button_bool(
            ui,
            "Start/End/Start",
            drive.repetition_mode == DriveRepetitionMode::StartEndStart,
            true,
        ) {
            push(
                actions,
                GuiAssemblyJointAction::DriveSetRepetitionMode(DriveRepetitionMode::StartEndStart),
            );
        }
        ui.text(format!("AVI rate: {}", drive.avi_rate_text));
    }
    ui.separator();
    if btn(ui, "OK") {
        push(actions, GuiAssemblyJointAction::DriveAccept);
    }
    ui.same_line();
    if btn(ui, "Cancel") {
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
                crate::accessibility::record_dialog(ui, MODIFY_TITLE);
                if modify.show_gap {
                    let mut text = modify.gap_text.clone();
                    let _e = modify
                        .gap_invalid
                        .then(|| ui.push_style_color(StyleColor::Text, ERR_COLOR));
                    if input_text(ui, "Gap", &mut text) {
                        push(actions, GuiAssemblyJointAction::ModifySetGap(text));
                    }
                }
                if modify.show_angular {
                    let mut text = modify.angular_text.clone();
                    let _e = modify
                        .angular_invalid
                        .then(|| ui.push_style_color(StyleColor::Text, ERR_COLOR));
                    if input_text(ui, "Angular", &mut text) {
                        push(actions, GuiAssemblyJointAction::ModifySetAngular(text));
                    }
                }
                if modify.show_linear {
                    let mut text = modify.linear_text.clone();
                    let _e = modify
                        .linear_invalid
                        .then(|| ui.push_style_color(StyleColor::Text, ERR_COLOR));
                    if input_text(ui, "Linear", &mut text) {
                        push(actions, GuiAssemblyJointAction::ModifySetLinear(text));
                    }
                }
                let ok_d = ui.begin_disabled(!modify.accept_enabled);
                let ok = ui.button("Accept");
                crate::accessibility::record_button(ui, "Accept", modify.accept_enabled);
                if ok {
                    push(actions, GuiAssemblyJointAction::ModifyAccept);
                }
                drop(ok_d);
                ui.same_line();
                if btn(ui, "Cancel") {
                    push(actions, GuiAssemblyJointAction::ModifyCancel);
                }
                ui.same_line();
                if btn(ui, "Options") {
                    ui.open_popup("modify-joint-options");
                }
                ui.popup("modify-joint-options", || {
                    let _ = crate::accessibility::menu_item(ui, "Pin Mini-Toolbar Position");
                    let _ = crate::accessibility::menu_item(ui, "Auto Fade");
                });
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
                crate::accessibility::record_dialog(ui, PROMPT_TITLE);
                text_wrapped_a11y(ui, &prompt.message);
                if btn(ui, "Yes") {
                    push(actions, GuiAssemblyJointAction::PromptAnswer(true));
                }
                ui.same_line();
                if btn(ui, "No") {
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
                crate::accessibility::record_dialog(ui, CONFLICT_TITLE);
                text_wrapped_a11y(ui, &conflict.message);
                if btn(ui, "Edit the relationship") {
                    push(
                        actions,
                        GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::Edit),
                    );
                }
                match conflict.kind {
                    GuiJointConflictKind::PlaceOrEdit => {
                        if btn(ui, "Cancel the operation") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::Cancel,
                                ),
                            );
                        }
                        if btn(ui, "Accept the relationship") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::Accept,
                                ),
                            );
                        }
                    }
                    GuiJointConflictKind::ProtectLocked => {
                        if btn(ui, "Undo this operation") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::UndoOperation,
                                ),
                            );
                        }
                        if btn(ui, "Continue") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::Continue,
                                ),
                            );
                        }
                    }
                    GuiJointConflictKind::UnsuppressConflicting => {
                        if btn(ui, "Undo this change to suppression status") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::UndoSuppression,
                                ),
                            );
                        }
                        if btn(ui, "Continue") {
                            push(
                                actions,
                                GuiAssemblyJointAction::ConflictChoice(
                                    GuiJointConflictChoice::Continue,
                                ),
                            );
                        }
                    }
                }
                if btn(ui, "Diagnose the relationship") {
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
                [area.left + 460.0, area.top + 80.0],
                Condition::FirstUseEver,
            )
            .size([420.0, 360.0], Condition::FirstUseEver)
            .build(|| {
                crate::accessibility::record_dialog(ui, DIAGNOSE_TITLE);
                if diag.solve_failed {
                    ui.text_colored(ERR_COLOR, "Solve Result: Failed");
                    crate::accessibility::record_list_item(ui, "Solve Result: Failed", true);
                } else {
                    text_a11y(ui, "Solve Result: Healthy");
                }
                let _ = crate::accessibility::radio_button_bool(
                    ui,
                    "Suppress broken relationships",
                    diag.suppress_broken_selected,
                    true,
                );
                let _ = crate::accessibility::radio_button_bool(
                    ui,
                    "Delete broken relationships",
                    !diag.suppress_broken_selected,
                    true,
                );
                {
                    let _check_disabled = ui.begin_disabled(true);
                    let _ = ui.button("Check");
                    crate::accessibility::record_button(ui, "Check", false);
                }
                let mut only = diag.display_only_conflicting;
                if crate::accessibility::checkbox(
                    ui,
                    "Display only conflicting relationships",
                    &mut only,
                    true,
                ) {
                    push(
                        actions,
                        GuiAssemblyJointAction::DiagnoseSetDisplayOnlyConflicting(only),
                    );
                }
                for (occ, rel) in &diag.tree_entries {
                    text_a11y(ui, &format!("{occ} -> {rel}"));
                }
                if btn(ui, "Cancel") {
                    push(actions, GuiAssemblyJointAction::DiagnoseCancel);
                }
            });
        if !open {
            push(actions, GuiAssemblyJointAction::DiagnoseCancel);
        }
    }
}

fn text_a11y(ui: &Ui, text: &str) {
    ui.text(text);
    crate::accessibility::record_list_item(ui, text, true);
}

fn text_wrapped_a11y(ui: &Ui, text: &str) {
    ui.text_wrapped(text);
    crate::accessibility::record_list_item(ui, text, true);
}

fn btn(ui: &Ui, label: &str) -> bool {
    let clicked = ui.button(label);
    crate::accessibility::record_button(ui, label, true);
    clicked
}
fn input_text(ui: &Ui, label: &str, value: &mut String) -> bool {
    let edited = ui.input_text(label, value).build();
    crate::accessibility::record_input(ui, label, true);
    edited
}
fn push(actions: &mut Vec<GuiShellAction>, action: GuiAssemblyJointAction) {
    actions.push(GuiShellAction::AssemblyJoint(Box::new(action)));
}
