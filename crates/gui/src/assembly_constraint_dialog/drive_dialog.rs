// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Drive Constraint dialog for stepping and playing assembly relationships.
use crate::assembly_constraint_dialog::types::{
    GuiAssemblyConstraintAction, GuiDriveDialogSnapshot,
};
use crate::declarative::view_models::assembly_dialogs::{
    GuiDriveIncrementMode as DriveIncrementMode, GuiDriveRepetitionMode as DriveRepetitionMode,
};
use crate::{
    GuiShellAction,
    application::document_creation::workspaces::WorkspaceArea,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
};
use imgui::{Condition, Ui};

const DIALOG_TITLE: &str = "Drive";

#[derive(Default)]
pub(super) struct AssemblyDriveDialog {
    dock: DockableState,
}

impl DockableWindow for AssemblyDriveDialog {}

impl AssemblyDriveDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(DIALOG_TITLE, &self.dock)
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        snap: &GuiDriveDialogSnapshot,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut keep_open = true;
        let title = format!("Drive ({})###{DIALOG_TITLE}", snap.relationship_name);
        let pos = [area.left + 60.0, area.top + 60.0];
        let size = if snap.expanded {
            [400.0, 520.0]
        } else {
            [380.0, 300.0]
        };
        Self::dockable_window(ui, &title, &mut keep_open)
            .position(pos, Condition::FirstUseEver)
            .size(size, Condition::Always)
            .build(|| draw_drive_body(ui, snap, actions));
        if !keep_open {
            push(actions, GuiAssemblyConstraintAction::DriveCancel);
        }
    }
}

fn push(actions: &mut Vec<GuiShellAction>, action: GuiAssemblyConstraintAction) {
    actions.push(GuiShellAction::AssemblyConstraint(action));
}

fn draw_drive_body(ui: &Ui, snap: &GuiDriveDialogSnapshot, actions: &mut Vec<GuiShellAction>) {
    ui.text(format!(
        "{} — {}",
        snap.relationship_name, snap.parameter_name
    ));
    ui.text(format!("Position: {}", snap.position_text));
    let mut start = snap.start_text.clone();
    ui.set_next_item_width(120.0);
    if ui.input_text("Start", &mut start).build() {
        push(actions, GuiAssemblyConstraintAction::DriveSetStart(start));
    }
    let mut end = snap.end_text.clone();
    ui.set_next_item_width(120.0);
    if ui.input_text("End", &mut end).build() {
        push(actions, GuiAssemblyConstraintAction::DriveSetEnd(end));
    }
    let mut pause = snap.pause_delay_text.clone();
    ui.set_next_item_width(120.0);
    if ui.input_text("Pause Delay", &mut pause).build() {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetPauseDelay(pause),
        );
    }
    let mut minimize = snap.minimize_during_recording;
    if ui.checkbox("Minimize dialog during recording", &mut minimize) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetMinimize(minimize),
        );
    }
    ui.separator();
    if ui.button("|<") {
        push(actions, GuiAssemblyConstraintAction::DriveGoStart);
    }
    ui.same_line();
    if ui.button("<") {
        push(actions, GuiAssemblyConstraintAction::DrivePlayBackward);
    }
    ui.same_line();
    if ui.button(">") {
        push(actions, GuiAssemblyConstraintAction::DrivePlayForward);
    }
    ui.same_line();
    if ui.button(">|") {
        push(actions, GuiAssemblyConstraintAction::DriveGoEnd);
    }
    ui.separator();
    let _dis_ok = ui.begin_disabled(!snap.ok_enabled);
    if ui.button("OK##drive-ok") {
        push(actions, GuiAssemblyConstraintAction::DriveAccept);
    }
    drop(_dis_ok);
    ui.same_line();
    if ui.button("Cancel##drive-cancel") {
        push(actions, GuiAssemblyConstraintAction::DriveCancel);
    }
    ui.same_line();
    let toggle = if snap.expanded {
        "<<##drive-exp"
    } else {
        ">>##drive-exp"
    };
    if ui.button(toggle) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetExpanded(!snap.expanded),
        );
    }
    if snap.expanded {
        ui.separator();
        draw_drive_expanded(ui, snap, actions);
    }
    if let Some(warning) = &snap.warning {
        ui.separator();
        ui.text_wrapped(warning);
        if ui.button("OK##drive-warn-ok") {
            push(
                actions,
                GuiAssemblyConstraintAction::DriveAcknowledgeWarning,
            );
        }
    }
}

fn draw_drive_expanded(ui: &Ui, snap: &GuiDriveDialogSnapshot, actions: &mut Vec<GuiShellAction>) {
    let mut adaptivity = snap.drive_adaptivity;
    if ui.checkbox("Drive Adaptivity", &mut adaptivity) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetAdaptivity(adaptivity),
        );
    }
    let mut collision = snap.collision_detection;
    if ui.checkbox("Collision Detection", &mut collision) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetCollision(collision),
        );
    }
    ui.text("Increment");
    if ui.radio_button_bool(
        "Amount of value",
        snap.increment_mode == DriveIncrementMode::AmountOfValue,
    ) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetIncrementMode(DriveIncrementMode::AmountOfValue),
        );
    }
    ui.same_line();
    ui.text(&snap.increment_value_text);
    if ui.radio_button_bool(
        "Total number of steps",
        snap.increment_mode == DriveIncrementMode::TotalSteps,
    ) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetIncrementMode(DriveIncrementMode::TotalSteps),
        );
    }
    ui.same_line();
    ui.text(&snap.increment_steps_text);
    ui.text("Repetitions");
    if ui.radio_button_bool(
        "Start/End",
        snap.repetition_mode == DriveRepetitionMode::StartEnd,
    ) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetRepetitionMode(DriveRepetitionMode::StartEnd),
        );
    }
    ui.same_line();
    if ui.radio_button_bool(
        "Start/End/Start",
        snap.repetition_mode == DriveRepetitionMode::StartEndStart,
    ) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetRepetitionMode(DriveRepetitionMode::StartEndStart),
        );
    }
    ui.text(format!("AVI rate: {}", snap.avi_rate_text));
}
