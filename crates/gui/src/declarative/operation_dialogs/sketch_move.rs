// SPDX-License-Identifier: GPL-2.0-only
//! The Move tool's current selection, constraint policies, and canvas-pick stage.
use super::frequency_label;
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::{ApplicationPrompt, PromptFrequency};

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

const MOVE_WINDOW: &str = "Move";

/// Presentation-owned lifecycle of the Move window. The host owns the move itself.
#[derive(Default)]
pub(crate) struct SketchMoveUi {
    dock: DockableState,
}

impl DockableWindow for SketchMoveUi {}

impl SketchMoveUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(MOVE_WINDOW, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.sketch_move.is_some());
    }

    pub(crate) fn draw(&self, ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
        let status = state.sketch_move;
        if let Some(status) = status.filter(|_| self.dock.is_open()) {
            self.draw_window(ui, state, status, actions);
        }
        rejected_move_dialog(ui, status, actions);
        dim_relax_dialog(ui, status, actions);
        constraint_removal_dialog(ui, state, status, actions);
    }

    fn draw_window(
        &self,
        ui: &Ui,
        state: &GuiCommandState,
        status: GuiSketchMoveStatus,
        actions: &mut Vec<GuiShellAction>,
    ) {
        Self::fit_dockable(ui, MOVE_WINDOW, [1100., 250.], [340., 280.]);
        let mut open = true;
        Self::dockable_window(ui, MOVE_WINDOW, &mut open)
            .build(|| draw_body(ui, state, status, actions));
        if !open {
            actions.push(GuiShellAction::SketchMove(GuiSketchMoveAction::Done));
        }
    }
}

fn stage_prompt(stage: GuiSketchMoveStage) -> &'static str {
    match stage {
        GuiSketchMoveStage::Geometry => "Select geometry",
        GuiSketchMoveStage::Base => "Select base point",
        GuiSketchMoveStage::ConfirmDimRelax => "Relax dimensions?",
        GuiSketchMoveStage::ConfirmConstraintRemoval => "Remove constraints?",
        GuiSketchMoveStage::Target => "Select end point",
        GuiSketchMoveStage::ZeroDisplacement | GuiSketchMoveStage::ConstrainedRejection => {
            "Move could not be completed"
        }
    }
}

fn draw_body(
    ui: &Ui,
    state: &GuiCommandState,
    status: GuiSketchMoveStatus,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.plain_text(stage_prompt(status.stage));
    draw_selection_options(ui, status, actions);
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

fn draw_selection_options(ui: &Ui, status: GuiSketchMoveStatus, actions: &mut Vec<GuiShellAction>) {
    let _disabled = ui.begin_disabled(status.stage != GuiSketchMoveStage::Geometry);
    let mut optimize = status.optimize_single;
    if ui.check_row("Optimize for Single Selection", &mut optimize) {
        actions.push(GuiShellAction::SketchMove(
            GuiSketchMoveAction::SetOptimizeSingle(optimize),
        ));
    }
    let mut copy = status.copy;
    if ui.check_row("Copy", &mut copy) {
        actions.push(GuiShellAction::SketchMove(GuiSketchMoveAction::SetCopy(
            copy,
        )));
    }
}

fn draw_policies(ui: &Ui, status: GuiSketchMoveStatus, actions: &mut Vec<GuiShellAction>) {
    if !ui.collapsing_header("Constraint Policies", imgui::TreeNodeFlags::empty()) {
        return;
    }
    let dim = draw_policy_combo(
        ui,
        "Relax Dimensions",
        status.dim_policy,
        &GuiSketchMoveDimPolicy::ALL,
        GuiSketchMoveDimPolicy::label,
    );
    actions.extend(dim.map(|p| GuiShellAction::SketchMove(GuiSketchMoveAction::SetDimPolicy(p))));
    let geom = draw_policy_combo(
        ui,
        "Break Constraints",
        status.geom_policy,
        &GuiSketchMoveGeomPolicy::ALL,
        GuiSketchMoveGeomPolicy::label,
    );
    actions.extend(geom.map(|p| GuiShellAction::SketchMove(GuiSketchMoveAction::SetGeomPolicy(p))));
}

fn draw_policy_combo<P: Copy + PartialEq>(
    ui: &Ui,
    label: &str,
    current: P,
    all: &[P],
    name: fn(P) -> &'static str,
) -> Option<P> {
    let _combo = ui.begin_combo(label, name(current))?;
    all.iter().copied().fold(None, |chosen, policy| {
        let clicked = ui
            .choice_row_config(name(policy))
            .selected(policy == current)
            .build();
        (clicked && policy != current).then_some(policy).or(chosen)
    })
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
    ui.plain_text("Existing dimensions on the selected geometry may need to be relaxed. Relax dimensions if necessary?");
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
    ui.plain_text("The geometry being moved is constrained. Remove constraints?");
    ui.spacing();
    let current = state
        .prompts
        .frequency(ApplicationPrompt::RemoveSketchConstraintsOnMove);
    if let Some(_combo) = ui.begin_combo("##move-constraint-frequency", frequency_label(current)) {
        for frequency in PromptFrequency::ALL {
            let selected = current == frequency;
            if ui
                .choice_row_config(frequency_label(frequency))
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
        ui.plain_text(line);
    }
    ui.plain_text(message);
    if ui.button("Cancel") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchMove(
            GuiSketchMoveAction::CancelRejection,
        ));
    }
}

/// Whether `action` applies at the current Move stage.
pub(crate) fn sketch_move_enabled(
    state: &GuiCommandState,
    action: crate::GuiSketchMoveAction,
) -> bool {
    use crate::{GuiSketchMoveAction as A, GuiSketchMoveStage as S};
    let st = state.sketch_move;
    match action {
        A::Start => state.sketch_at_ready && !state.transaction_open,
        A::Done | A::SetDimPolicy(_) | A::SetGeomPolicy(_) => st.is_some(),
        A::SetOptimizeSingle(_) | A::SetCopy(_) => st.is_some_and(|s| s.stage == S::Geometry),
        A::CancelRejection => {
            st.is_some_and(|s| matches!(s.stage, S::ZeroDisplacement | S::ConstrainedRejection))
        }
        A::RespondDimRelax(_) => st.is_some_and(|s| s.stage == S::ConfirmDimRelax),
        A::RespondConstraintRemoval(_) => {
            st.is_some_and(|s| s.stage == S::ConfirmConstraintRemoval)
        }
        A::ChooseBase => {
            st.is_some_and(|s| s.stage == S::Geometry && s.selection_count > 0)
                && !state.transaction_open
        }
    }
}
