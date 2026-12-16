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
            .build(|| {
                crate::accessibility::record_dialog(ui, &title);
                draw_drive_body(ui, snap, actions);
            });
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
    let pos_label = format!("Position: {}", snap.position_text);
    ui.text(&pos_label);
    crate::accessibility::record_last_item(
        ui,
        crate::GuiAccessibleRole::StatusBar,
        &pos_label,
        true,
    );
    let mut start = snap.start_text.clone();
    ui.set_next_item_width(120.0);
    let start_ed = ui.input_text("Start", &mut start).build();
    crate::accessibility::record_input(ui, "Start", true);
    if start_ed {
        push(actions, GuiAssemblyConstraintAction::DriveSetStart(start));
    }
    let mut end = snap.end_text.clone();
    ui.set_next_item_width(120.0);
    let end_ed = ui.input_text("End", &mut end).build();
    crate::accessibility::record_input(ui, "End", true);
    if end_ed {
        push(actions, GuiAssemblyConstraintAction::DriveSetEnd(end));
    }
    let mut pause = snap.pause_delay_text.clone();
    ui.set_next_item_width(120.0);
    let pause_ed = ui.input_text("Pause Delay", &mut pause).build();
    crate::accessibility::record_input(ui, "Pause Delay", true);
    if pause_ed {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetPauseDelay(pause),
        );
    }
    let mut minimize = snap.minimize_during_recording;
    if crate::accessibility::checkbox(ui, "Minimize dialog during recording", &mut minimize, true) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetMinimize(minimize),
        );
    }
    ui.separator();
    let go_start = ui.button("|<");
    crate::accessibility::record_button(ui, "|<", true);
    if go_start {
        push(actions, GuiAssemblyConstraintAction::DriveGoStart);
    }
    ui.same_line();
    let play_back = ui.button("<");
    crate::accessibility::record_button(ui, "<", true);
    if play_back {
        push(actions, GuiAssemblyConstraintAction::DrivePlayBackward);
    }
    ui.same_line();
    let play_fwd = ui.button(">");
    crate::accessibility::record_button(ui, ">", true);
    if play_fwd {
        push(actions, GuiAssemblyConstraintAction::DrivePlayForward);
    }
    ui.same_line();
    let go_end = ui.button(">|");
    crate::accessibility::record_button(ui, ">|", true);
    if go_end {
        push(actions, GuiAssemblyConstraintAction::DriveGoEnd);
    }
    ui.separator();
    let _dis_ok = ui.begin_disabled(!snap.ok_enabled);
    let ok = ui.button("OK##drive-ok");
    crate::accessibility::record_button(ui, "OK", snap.ok_enabled);
    if ok {
        push(actions, GuiAssemblyConstraintAction::DriveAccept);
    }
    drop(_dis_ok);
    ui.same_line();
    let cancel = ui.button("Cancel##drive-cancel");
    crate::accessibility::record_button(ui, "Cancel", true);
    if cancel {
        push(actions, GuiAssemblyConstraintAction::DriveCancel);
    }
    ui.same_line();
    let toggle = if snap.expanded {
        "<<##drive-exp"
    } else {
        ">>##drive-exp"
    };
    let toggled = ui.button(toggle);
    crate::accessibility::record_button(ui, toggle, true);
    if toggled {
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
        crate::accessibility::record_last_item(
            ui,
            crate::GuiAccessibleRole::StatusBar,
            warning,
            true,
        );
        let warn_ok = ui.button("OK##drive-warn-ok");
        crate::accessibility::record_button(ui, "OK", true);
        if warn_ok {
            push(
                actions,
                GuiAssemblyConstraintAction::DriveAcknowledgeWarning,
            );
        }
    }
}

fn draw_drive_expanded(ui: &Ui, snap: &GuiDriveDialogSnapshot, actions: &mut Vec<GuiShellAction>) {
    let mut adaptivity = snap.drive_adaptivity;
    if crate::accessibility::checkbox(ui, "Drive Adaptivity", &mut adaptivity, true) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetAdaptivity(adaptivity),
        );
    }
    let mut collision = snap.collision_detection;
    if crate::accessibility::checkbox(ui, "Collision Detection", &mut collision, true) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetCollision(collision),
        );
    }
    ui.text("Increment");
    crate::accessibility::record_last_item(
        ui,
        crate::GuiAccessibleRole::StatusBar,
        "Increment",
        true,
    );
    if crate::accessibility::radio_button_bool(
        ui,
        "Amount of value",
        snap.increment_mode == DriveIncrementMode::AmountOfValue,
        true,
    ) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetIncrementMode(DriveIncrementMode::AmountOfValue),
        );
    }
    ui.same_line();
    ui.text(&snap.increment_value_text);
    if crate::accessibility::radio_button_bool(
        ui,
        "Total number of steps",
        snap.increment_mode == DriveIncrementMode::TotalSteps,
        true,
    ) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetIncrementMode(DriveIncrementMode::TotalSteps),
        );
    }
    ui.same_line();
    ui.text(&snap.increment_steps_text);
    ui.text("Repetitions");
    crate::accessibility::record_last_item(
        ui,
        crate::GuiAccessibleRole::StatusBar,
        "Repetitions",
        true,
    );
    if crate::accessibility::radio_button_bool(
        ui,
        "Start/End",
        snap.repetition_mode == DriveRepetitionMode::StartEnd,
        true,
    ) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetRepetitionMode(DriveRepetitionMode::StartEnd),
        );
    }
    ui.same_line();
    if crate::accessibility::radio_button_bool(
        ui,
        "Start/End/Start",
        snap.repetition_mode == DriveRepetitionMode::StartEndStart,
        true,
    ) {
        push(
            actions,
            GuiAssemblyConstraintAction::DriveSetRepetitionMode(DriveRepetitionMode::StartEndStart),
        );
    }
    ui.text(format!("AVI rate: {}", snap.avi_rate_text));
}
