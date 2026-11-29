// SPDX-License-Identifier: GPL-2.0-only
//! The Move tool's current selection and canvas-pick stage.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::application_prompts::{ApplicationPrompt, PromptFrequency};

const REJECTION_POPUP: &str = "Move could not be completed";
const CONSTRAINT_REMOVAL_POPUP: &str = "Remove Constraints";

/// One stage of a canvas move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchMoveStage {
    Geometry,
    Base,
    ConfirmConstraintRemoval,
    Target,
    ZeroDisplacement,
    ConstrainedRejection,
}
/// Current move stage and selection settings.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchMoveStatus {
    pub stage: GuiSketchMoveStage,
    pub selection_count: usize,
    pub optimize_single: bool,
    pub copy: bool,
}

/// Control the current Move command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchMoveAction {
    Start,
    Done,
    SetOptimizeSingle(bool),
    SetCopy(bool),
    ChooseBase,
    RespondConstraintRemoval(bool),
    CancelRejection,
}

pub(crate) fn panel(
    ui: &Ui,
    state: &GuiCommandState,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    actions: &mut Vec<GuiShellAction>,
    dock: &crate::external_dock_window::ExternalDockWindow,
) {
    precise.sync_move_context(state.sketch_move.is_some());
    if !dock.is_open() {
        return;
    }
    let Some(status) = state.sketch_move else {
        rejected_move_dialog(ui, None, actions);
        constraint_removal_dialog(ui, state, None, actions);
        return;
    };
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        "Move",
        [1100., 250.],
        [330., 205.],
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(ui, "Move", &mut open).build(
        || {
            ui.text(match status.stage {
                GuiSketchMoveStage::Geometry => "Select geometry",
                GuiSketchMoveStage::Base => "Select base point",
                GuiSketchMoveStage::ConfirmConstraintRemoval => "Remove constraints?",
                GuiSketchMoveStage::Target => "Select end point",
                GuiSketchMoveStage::ZeroDisplacement | GuiSketchMoveStage::ConstrainedRejection => {
                    "Move could not be completed"
                }
            });
            let mut optimize = status.optimize_single;
            let disabled = ui.begin_disabled(status.stage != GuiSketchMoveStage::Geometry);
            if ui.checkbox("Optimize for Single Selection", &mut optimize) {
                actions.push(GuiShellAction::SketchMove(
                    GuiSketchMoveAction::SetOptimizeSingle(optimize),
                ));
            }
            let mut copy = status.copy;
            if ui.checkbox("Copy", &mut copy) {
                actions.push(GuiShellAction::SketchMove(GuiSketchMoveAction::SetCopy(
                    copy,
                )));
            }
            drop(disabled);
            let mut enabled = precise.move_option();
            if ui.checkbox("Precise Input", &mut enabled) {
                precise.set_move_option(enabled);
            }
            let base = GuiShellAction::SketchMove(GuiSketchMoveAction::ChooseBase);
            let disabled = ui.begin_disabled(!base.enabled(state));
            if ui.button("Base Point") {
                actions.push(base);
            }
            drop(disabled);
            ui.same_line();
            if ui.button("Done") {
                actions.push(GuiShellAction::SketchMove(GuiSketchMoveAction::Done));
            }
        },
    );
    rejected_move_dialog(ui, Some(status), actions);
    constraint_removal_dialog(ui, state, Some(status), actions);
    if !open {
        actions.push(GuiShellAction::SketchMove(GuiSketchMoveAction::Done));
    }
}

fn constraint_removal_dialog(
    ui: &Ui,
    state: &GuiCommandState,
    status: Option<GuiSketchMoveStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let asking =
        status.is_some_and(|value| value.stage == GuiSketchMoveStage::ConfirmConstraintRemoval);
    if asking {
        ui.open_popup(CONSTRAINT_REMOVAL_POPUP);
    }
    let Some(_popup) = ui.begin_modal_popup(CONSTRAINT_REMOVAL_POPUP) else {
        return;
    };
    if !asking {
        ui.close_current_popup();
        return;
    }
    ui.text("The geometry being moved is constrained. Remove constraints?");
    ui.spacing();
    let current = state
        .prompts
        .frequency(ApplicationPrompt::RemoveSketchConstraintsOnMove);
    if let Some(_combo) = ui.begin_combo("##move-constraint-frequency", frequency_label(current)) {
        for frequency in PromptFrequency::ALL {
            let selected = current == frequency;
            if ui
                .selectable_config(frequency_label(frequency))
                .selected(selected)
                .build()
                && !selected
            {
                actions.push(GuiShellAction::SetPromptFrequency {
                    prompt: ApplicationPrompt::RemoveSketchConstraintsOnMove,
                    frequency,
                });
            }
        }
    }
    ui.spacing();
    if ui.button("Yes") {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchMove(
            GuiSketchMoveAction::RespondConstraintRemoval(true),
        ));
    }
    ui.same_line();
    if ui.button("No") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchMove(
            GuiSketchMoveAction::RespondConstraintRemoval(false),
        ));
    }
}

fn frequency_label(frequency: PromptFrequency) -> &'static str {
    match frequency {
        PromptFrequency::AlwaysShow => "Always show this message",
        PromptFrequency::OncePerOperation => "Show once per operation",
        PromptFrequency::SuppressForSession => "Suppress for this session",
        PromptFrequency::SuppressPermanently => "Suppress permanently",
    }
}

fn rejected_move_dialog(
    ui: &Ui,
    status: Option<GuiSketchMoveStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let rejection = status.and_then(|value| match value.stage {
        GuiSketchMoveStage::ZeroDisplacement => {
            Some("The base point and end point must be different.")
        }
        GuiSketchMoveStage::ConstrainedRejection => {
            Some("The selected geometry could not be moved.")
        }
        _ => None,
    });
    if rejection.is_some() {
        ui.open_popup(REJECTION_POPUP);
    }
    let Some(_popup) = ui.begin_modal_popup(REJECTION_POPUP) else {
        return;
    };
    let Some(message) = rejection else {
        ui.close_current_popup();
        return;
    };
    draw_rejection_content(ui, message, actions);
}

fn draw_rejection_content(ui: &Ui, message: &str, actions: &mut Vec<GuiShellAction>) {
    ui.text(message);
    if ui.button("Cancel") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchMove(
            GuiSketchMoveAction::CancelRejection,
        ));
    }
}
