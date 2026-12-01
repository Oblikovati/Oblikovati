// SPDX-License-Identifier: GPL-2.0-only
//! The Move tool's current selection, constraint policies, and canvas-pick stage.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_model::application_prompts::{ApplicationPrompt, PromptFrequency};

const REJECTION_POPUP: &str = "Move could not be completed";
const DIM_RELAX_POPUP: &str = "Relax Dimensions";
const CONSTRAINT_REMOVAL_POPUP: &str = "Remove Constraints";

/// One stage of a canvas move.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchMoveStage {
    Geometry,
    Base,
    ConfirmDimRelax,
    ConfirmConstraintRemoval,
    Target,
    ZeroDisplacement,
    ConstrainedRejection,
}

/// Dimensional constraint relaxation policy for Move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchMoveDimPolicy {
    #[default]
    Prompt,
    Always,
    Never,
    IfNoEquation,
}

impl GuiSketchMoveDimPolicy {
    pub const ALL: [Self; 4] = [Self::Prompt, Self::Always, Self::Never, Self::IfNoEquation];
    pub fn label(self) -> &'static str {
        match self {
            Self::Prompt => "Prompt",
            Self::Always => "Always",
            Self::Never => "Never",
            Self::IfNoEquation => "If No Equation",
        }
    }
}

/// Geometric constraint breaking policy for Move.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchMoveGeomPolicy {
    #[default]
    Prompt,
    Always,
    Never,
}

impl GuiSketchMoveGeomPolicy {
    pub const ALL: [Self; 3] = [Self::Prompt, Self::Always, Self::Never];
    pub fn label(self) -> &'static str {
        match self {
            Self::Prompt => "Prompt",
            Self::Always => "Always",
            Self::Never => "Never",
        }
    }
}

/// Current move stage, selection settings, and constraint policies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchMoveStatus {
    pub stage: GuiSketchMoveStage,
    pub selection_count: usize,
    pub optimize_single: bool,
    pub copy: bool,
    pub dim_policy: GuiSketchMoveDimPolicy,
    pub geom_policy: GuiSketchMoveGeomPolicy,
}

/// Control the current Move command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchMoveAction {
    Start,
    Done,
    SetOptimizeSingle(bool),
    SetCopy(bool),
    SetDimPolicy(GuiSketchMoveDimPolicy),
    SetGeomPolicy(GuiSketchMoveGeomPolicy),
    ChooseBase,
    RespondDimRelax(bool),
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
        dim_relax_dialog(ui, None, actions);
        constraint_removal_dialog(ui, state, None, actions);
        return;
    };
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        "Move",
        [1100., 250.],
        [340., 280.],
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(ui, "Move", &mut open)
        .build(|| draw_body(ui, state, status, precise, actions));
    rejected_move_dialog(ui, Some(status), actions);
    dim_relax_dialog(ui, Some(status), actions);
    constraint_removal_dialog(ui, state, Some(status), actions);
    if !open {
        actions.push(GuiShellAction::SketchMove(GuiSketchMoveAction::Done));
    }
}

fn draw_body(
    ui: &Ui,
    state: &GuiCommandState,
    status: GuiSketchMoveStatus,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text(match status.stage {
        GuiSketchMoveStage::Geometry => "Select geometry",
        GuiSketchMoveStage::Base => "Select base point",
        GuiSketchMoveStage::ConfirmDimRelax => "Relax dimensions?",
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
    draw_policies(ui, status, actions);
}

fn draw_policies(ui: &Ui, status: GuiSketchMoveStatus, actions: &mut Vec<GuiShellAction>) {
    if !ui.collapsing_header("Constraint Policies", imgui::TreeNodeFlags::empty()) {
        return;
    }
    if let Some(_combo) = ui.begin_combo("Relax Dimensions", status.dim_policy.label()) {
        for policy in GuiSketchMoveDimPolicy::ALL {
            if ui
                .selectable_config(policy.label())
                .selected(policy == status.dim_policy)
                .build()
                && policy != status.dim_policy
            {
                actions.push(GuiShellAction::SketchMove(
                    GuiSketchMoveAction::SetDimPolicy(policy),
                ));
            }
        }
    }
    if let Some(_combo) = ui.begin_combo("Break Constraints", status.geom_policy.label()) {
        for policy in GuiSketchMoveGeomPolicy::ALL {
            if ui
                .selectable_config(policy.label())
                .selected(policy == status.geom_policy)
                .build()
                && policy != status.geom_policy
            {
                actions.push(GuiShellAction::SketchMove(
                    GuiSketchMoveAction::SetGeomPolicy(policy),
                ));
            }
        }
    }
}

fn dim_relax_dialog(
    ui: &Ui,
    status: Option<GuiSketchMoveStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let asking = status.is_some_and(|value| value.stage == GuiSketchMoveStage::ConfirmDimRelax);
    if asking {
        ui.open_popup(DIM_RELAX_POPUP);
    }
    let Some(_popup) = ui.begin_modal_popup(DIM_RELAX_POPUP) else {
        return;
    };
    if !asking {
        ui.close_current_popup();
        return;
    }
    ui.text("Existing dimensions on the selected geometry may need to be relaxed. Relax dimensions if necessary?");
    ui.spacing();
    if ui.button("Yes") {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchMove(
            GuiSketchMoveAction::RespondDimRelax(true),
        ));
    }
    ui.same_line();
    if ui.button("No") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchMove(
            GuiSketchMoveAction::RespondDimRelax(false),
        ));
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
        GuiSketchMoveStage::ZeroDisplacement => Some((
            Some("The base point and end point must be different."),
            "The selected geometry could not be moved. Check Constraint Settings for Sketch Edit Tools.",
        )),
        GuiSketchMoveStage::ConstrainedRejection => Some((
            None,
            "The selected geometry could not be moved. Check Constraint Settings for Sketch Edit Tools.",
        )),
        _ => None,
    });
    if rejection.is_some() {
        ui.open_popup(REJECTION_POPUP);
    }
    let Some(_popup) = ui.begin_modal_popup(REJECTION_POPUP) else {
        return;
    };
    let Some((detail, message)) = rejection else {
        ui.close_current_popup();
        return;
    };
    if let Some(line) = detail {
        ui.text(line);
    }
    ui.text(message);
    if ui.button("Cancel") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchMove(
            GuiSketchMoveAction::CancelRejection,
        ));
    }
}
