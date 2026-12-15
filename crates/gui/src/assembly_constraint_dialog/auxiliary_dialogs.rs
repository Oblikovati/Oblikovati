// SPDX-License-Identifier: GPL-2.0-only
//! Auxiliary dockable dialogs: compact Modify (Edit Dimension), Solver Conflict, and Recover wizard.
use crate::assembly_constraint_dialog::types::{
    GuiAssemblyConstraintAction, GuiConflictChoice, GuiConflictDialogSnapshot, GuiConflictKind,
    GuiModifyDialogSnapshot, GuiRecoverDialogSnapshot, GuiRecoverStage, GuiRecoverTreatment,
};
use crate::{
    GuiShellAction,
    application::document_creation::workspaces::WorkspaceArea,
    dockable_lifecycle::{DockRegistry, DockableState},
    dockable_window::DockableWindow,
};
use imgui::{Condition, StyleColor, Ui};

const MODIFY_TITLE: &str = "Edit Dimension";
const CONFLICT_TITLE: &str = "Assembly Solver Warning";
const RECOVER_TITLE: &str = "Recover";
const RED_TEXT: [f32; 4] = [0.95, 0.25, 0.25, 1.0];

#[derive(Default)]
pub(super) struct AssemblyModifyDialog {
    dock: DockableState,
}
impl DockableWindow for AssemblyModifyDialog {}

#[derive(Default)]
pub(super) struct AssemblyConflictDialog {
    dock: DockableState,
}
impl DockableWindow for AssemblyConflictDialog {}

#[derive(Default)]
pub(super) struct AssemblyRecoverDialog {
    dock: DockableState,
}
impl DockableWindow for AssemblyRecoverDialog {}

impl AssemblyModifyDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(MODIFY_TITLE, &self.dock)
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        snap: &GuiModifyDialogSnapshot,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut keep_open = true;
        let pos = [area.left + 90.0, area.top + 90.0];
        Self::dockable_window(ui, MODIFY_TITLE, &mut keep_open)
            .position(pos, Condition::FirstUseEver)
            .size([260.0, 120.0], Condition::FirstUseEver)
            .build(|| {
                crate::accessibility::record_dialog(ui, MODIFY_TITLE);
                let _red = snap
                    .invalid
                    .then(|| ui.push_style_color(StyleColor::Text, RED_TEXT));
                let mut text = snap.value_text.clone();
                ui.set_next_item_width(150.0);
                let edited = ui.input_text("##modify-dim", &mut text).build();
                crate::accessibility::record_input(ui, "Dimension", true);
                if edited {
                    push(actions, GuiAssemblyConstraintAction::ModifySetText(text));
                }
                drop(_red);
                ui.same_line();
                let ok = ui.button("OK##modify-check");
                crate::accessibility::record_button(ui, "OK", true);
                if ok {
                    push(actions, GuiAssemblyConstraintAction::ModifyAccept);
                }
                ui.same_line();
                let cancel = ui.button("Cancel##modify-cancel");
                crate::accessibility::record_button(ui, "Cancel", true);
                if cancel {
                    push(actions, GuiAssemblyConstraintAction::ModifyCancel);
                }
                if let Some(warning) = &snap.warning {
                    ui.separator();
                    ui.text_colored(RED_TEXT, warning);
                    crate::accessibility::record_last_item(
                        ui,
                        crate::GuiAccessibleRole::StatusBar,
                        warning,
                        true,
                    );
                    let warn_ok = ui.button("OK##modify-warn-ok");
                    crate::accessibility::record_button(ui, "OK", true);
                    if warn_ok {
                        push(
                            actions,
                            GuiAssemblyConstraintAction::ModifyAcknowledgeWarning,
                        );
                    }
                }
            });
        if !keep_open {
            push(actions, GuiAssemblyConstraintAction::ModifyCancel);
        }
    }
}

impl AssemblyConflictDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(CONFLICT_TITLE, &self.dock)
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        snap: &GuiConflictDialogSnapshot,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut keep_open = true;
        let pos = [area.left + 100.0, area.top + 100.0];
        Self::dockable_window(ui, CONFLICT_TITLE, &mut keep_open)
            .position(pos, Condition::FirstUseEver)
            .size([420.0, 200.0], Condition::FirstUseEver)
            .build(|| {
                crate::accessibility::record_dialog(ui, CONFLICT_TITLE);
                ui.text_wrapped(&snap.message);
                crate::accessibility::record_last_item(
                    ui,
                    crate::GuiAccessibleRole::StatusBar,
                    &snap.message,
                    true,
                );
                ui.separator();
                let choices: &[(&str, GuiConflictChoice)] = match snap.kind {
                    GuiConflictKind::SingleRelationship => &[
                        ("Edit the relationship", GuiConflictChoice::Edit),
                        ("Cancel the operation", GuiConflictChoice::Cancel),
                        ("Accept the relationship", GuiConflictChoice::Accept),
                        ("Diagnose the relationship", GuiConflictChoice::Diagnose),
                    ],
                    GuiConflictKind::MultiFaceRelationships => &[
                        ("Edit the relationships", GuiConflictChoice::Edit),
                        ("Cancel the operation", GuiConflictChoice::Cancel),
                        ("Accept the relationships", GuiConflictChoice::Accept),
                    ],
                    GuiConflictKind::UnsuppressInconsistent => &[
                        ("Edit the relationship", GuiConflictChoice::Edit),
                        (
                            "Undo this change to suppression status",
                            GuiConflictChoice::UndoSuppression,
                        ),
                        ("Continue", GuiConflictChoice::Continue),
                        ("Diagnose the relationship", GuiConflictChoice::Diagnose),
                    ],
                };
                for (label, choice) in choices {
                    let clicked = ui.button(label);
                    crate::accessibility::record_button(ui, label, true);
                    if clicked {
                        push(
                            actions,
                            GuiAssemblyConstraintAction::ConflictChoice(*choice),
                        );
                    }
                }
            });
        if !keep_open {
            push(
                actions,
                GuiAssemblyConstraintAction::ConflictChoice(GuiConflictChoice::Cancel),
            );
        }
    }
}

impl AssemblyRecoverDialog {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(RECOVER_TITLE, &self.dock)
    }

    pub(super) fn panel(
        &mut self,
        ui: &Ui,
        snap: &GuiRecoverDialogSnapshot,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut keep_open = true;
        let pos = [area.left + 80.0, area.top + 80.0];
        Self::dockable_window(ui, RECOVER_TITLE, &mut keep_open)
            .position(pos, Condition::FirstUseEver)
            .size([420.0, 260.0], Condition::FirstUseEver)
            .build(|| {
                crate::accessibility::record_dialog(ui, RECOVER_TITLE);
                draw_recover_body(ui, snap, actions);
            });
        if !keep_open {
            push(actions, GuiAssemblyConstraintAction::RecoverCancel);
        }
    }
}

fn draw_recover_body(ui: &Ui, snap: &GuiRecoverDialogSnapshot, actions: &mut Vec<GuiShellAction>) {
    match snap.stage {
        GuiRecoverStage::Identify => {
            ui.text("Identify");
            crate::accessibility::record_last_item(
                ui,
                crate::GuiAccessibleRole::StatusBar,
                "Identify",
                true,
            );
            let rel_label = format!("Inconsistent relationship: {}", snap.relationship_name);
            ui.text(&rel_label);
            crate::accessibility::record_last_item(
                ui,
                crate::GuiAccessibleRole::StatusBar,
                &rel_label,
                true,
            );
            for occ in &snap.occurrences {
                ui.text(format!("Occurrence: {occ}"));
            }
            ui.separator();
            let next = ui.button("Next");
            crate::accessibility::record_button(ui, "Next", true);
            if next {
                push(actions, GuiAssemblyConstraintAction::RecoverNext);
            }
            ui.same_line();
            let cancel = ui.button("Cancel");
            crate::accessibility::record_button(ui, "Cancel", true);
            if cancel {
                push(actions, GuiAssemblyConstraintAction::RecoverCancel);
            }
        }
        GuiRecoverStage::Examine => {
            ui.text("Examine");
            crate::accessibility::record_last_item(
                ui,
                crate::GuiAccessibleRole::StatusBar,
                "Examine",
                true,
            );
            let diag = "This relationship is inconsistent with another relationship. One of the relationships must be edited, deleted, or suppressed.";
            ui.text_wrapped(diag);
            crate::accessibility::record_last_item(
                ui,
                crate::GuiAccessibleRole::StatusBar,
                diag,
                true,
            );
            let highlight_label = if snap.problem_highlighted {
                "Unhighlight Problem"
            } else {
                "Highlight Problem"
            };
            let hl = ui.button(highlight_label);
            crate::accessibility::record_button(ui, highlight_label, true);
            if hl {
                push(actions, GuiAssemblyConstraintAction::RecoverToggleHighlight);
            }
            ui.separator();
            let next = ui.button("Next");
            crate::accessibility::record_button(ui, "Next", true);
            if next {
                push(actions, GuiAssemblyConstraintAction::RecoverNext);
            }
            ui.same_line();
            let cancel = ui.button("Cancel");
            crate::accessibility::record_button(ui, "Cancel", true);
            if cancel {
                push(actions, GuiAssemblyConstraintAction::RecoverCancel);
            }
        }
        GuiRecoverStage::Treat => {
            ui.text("Treat");
            crate::accessibility::record_last_item(
                ui,
                crate::GuiAccessibleRole::StatusBar,
                "Treat",
                true,
            );
            let treatments = [
                ("Edit", GuiRecoverTreatment::Edit),
                ("Delete", GuiRecoverTreatment::Delete),
                ("Suppress", GuiRecoverTreatment::Suppress),
                ("Isolate and Edit", GuiRecoverTreatment::IsolateAndEdit),
                ("Diagnose", GuiRecoverTreatment::Diagnose),
            ];
            for (label, treatment) in treatments {
                if crate::accessibility::radio_button_bool(
                    ui,
                    label,
                    snap.treatment == treatment,
                    true,
                ) {
                    push(
                        actions,
                        GuiAssemblyConstraintAction::RecoverSelectTreatment(treatment),
                    );
                }
            }
            ui.separator();
            let finish = ui.button("Finish");
            crate::accessibility::record_button(ui, "Finish", true);
            if finish {
                push(actions, GuiAssemblyConstraintAction::RecoverFinish);
            }
            ui.same_line();
            let cancel = ui.button("Cancel");
            crate::accessibility::record_button(ui, "Cancel", true);
            if cancel {
                push(actions, GuiAssemblyConstraintAction::RecoverCancel);
            }
        }
    }
}

fn push(actions: &mut Vec<GuiShellAction>, action: GuiAssemblyConstraintAction) {
    actions.push(GuiShellAction::AssemblyConstraint(action));
}
