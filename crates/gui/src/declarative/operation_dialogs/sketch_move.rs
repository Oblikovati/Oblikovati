// SPDX-License-Identifier: GPL-2.0-only
//! The Move tool's current selection, constraint policies, and canvas-pick stage.
use crate::accessible_controls::AccessibleControls;
use crate::declarative::prompt_frequency::frequency_list;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::ApplicationPrompt;
use std::cell::Cell;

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
    /// Returns the display label for this dimension-breaking policy.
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
    /// Returns the display label for this geometric-constraint-breaking policy.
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
    precise_input: Cell<bool>,
}

impl DockableWindow for SketchMoveUi {}

impl SketchMoveUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(MOVE_WINDOW, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.sketch_move.is_some());
        // The Precise Input window closes with the sketch, thus its check box also clears.
        if state.active_sketch.is_none() {
            self.precise_input.set(false);
        }
    }

    pub(crate) fn set_precise_input(&self, enabled: bool) {
        self.precise_input.set(enabled);
    }

    #[cfg(test)]
    pub(super) fn precise_input_checked(&self) -> bool {
        self.precise_input.get()
    }

    pub(crate) fn draw(
        &self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<bool> {
        let status = state.sketch_move;
        let toggled = if let Some(status) = status.filter(|_| self.dock.is_open()) {
            self.draw_window(ui, state, status, actions)
        } else {
            None
        };
        rejected_move_dialog(ui, status, actions);
        dim_relax_dialog(ui, status, actions);
        constraint_removal_dialog(ui, state, status, actions);
        toggled
    }

    fn draw_window(
        &self,
        ui: &Ui,
        state: &GuiCommandState,
        status: GuiSketchMoveStatus,
        actions: &mut Vec<GuiShellAction>,
    ) -> Option<bool> {
        Self::fit_dockable(ui, MOVE_WINDOW, [1100., 250.], [340., 300.]);
        let mut open = true;
        let mut toggled = None;
        Self::dockable_window(ui, MOVE_WINDOW, &mut open).build(|| {
            toggled = draw_body(ui, state, status, &self.precise_input, actions);
        });
        if !open {
            actions.push(GuiShellAction::SketchMove(GuiSketchMoveAction::Done));
        }
        toggled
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
    precise_input: &Cell<bool>,
    actions: &mut Vec<GuiShellAction>,
) -> Option<bool> {
    ui.plain_text(stage_prompt(status.stage));
    draw_selection_options(ui, status, actions);
    let toggled = draw_precise_input_row(ui, precise_input);
    draw_action_buttons(ui, state, actions);
    draw_policies(ui, status, actions);
    toggled
}

fn draw_precise_input_row(ui: &Ui, precise_input: &Cell<bool>) -> Option<bool> {
    let mut precise = precise_input.get();
    ui.check_row("Precise Input", &mut precise).then(|| {
        precise_input.set(precise);
        precise
    })
}

fn draw_action_buttons(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let base = GuiShellAction::SketchMove(GuiSketchMoveAction::ChooseBase);
    let disabled = ui.begin_disabled(!base.enabled(state));
    if ui.push_button("Base Point") {
        actions.push(base);
    }
    drop(disabled);
    ui.same_line();
    if ui.push_button("Done") {
        actions.push(GuiShellAction::SketchMove(GuiSketchMoveAction::Done));
    }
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
    if !ui.section_header("Constraint Policies", imgui::TreeNodeFlags::empty()) {
        return;
    }
    let dim = draw_policy_combo(
        ui,
        "Relax Dimensions",
        status.dim_policy,
        &GuiSketchMoveDimPolicy::ALL,
        GuiSketchMoveDimPolicy::label,
    );
    let geom = draw_policy_combo(
        ui,
        "Break Constraints",
        status.geom_policy,
        &GuiSketchMoveGeomPolicy::ALL,
        GuiSketchMoveGeomPolicy::label,
    );
    push_policy_changes(dim, geom, actions);
}

fn push_policy_changes(
    dim: Option<GuiSketchMoveDimPolicy>,
    geom: Option<GuiSketchMoveGeomPolicy>,
    actions: &mut Vec<GuiShellAction>,
) {
    actions.extend(dim.map(|p| GuiShellAction::SketchMove(GuiSketchMoveAction::SetDimPolicy(p))));
    actions.extend(geom.map(|p| GuiShellAction::SketchMove(GuiSketchMoveAction::SetGeomPolicy(p))));
}

fn draw_policy_combo<P: Copy + PartialEq>(
    ui: &Ui,
    label: &str,
    current: P,
    all: &[P],
    name: fn(P) -> &'static str,
) -> Option<P> {
    let _combo = ui.drop_list(label, name(current)).open()?;
    all.iter().copied().fold(None, |chosen, policy| {
        let clicked = ui
            .choice_row_config(name(policy))
            .selected(policy == current)
            .build();
        (clicked && policy != current).then_some(policy).or(chosen)
    })
}

fn draw_yes_no_buttons(
    ui: &Ui,
    yes: GuiSketchMoveAction,
    no: GuiSketchMoveAction,
    actions: &mut Vec<GuiShellAction>,
) {
    if ui.push_button("Yes") {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchMove(yes));
    }
    ui.same_line();
    if ui.push_button("No") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchMove(no));
    }
}

fn dim_relax_dialog(
    ui: &Ui,
    status: Option<GuiSketchMoveStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let asking = status.is_some_and(|v| v.stage == GuiSketchMoveStage::ConfirmDimRelax);
    if asking {
        ui.open_popup(DIM_RELAX_POPUP);
    }
    let Some(_popup) = ui.modal_dialog(DIM_RELAX_POPUP) else {
        return;
    };
    if !asking {
        return ui.close_current_popup();
    }
    ui.plain_text("Existing dimensions on the selected geometry may need to be relaxed. Relax dimensions if necessary?");
    ui.spacing();
    use GuiSketchMoveAction::RespondDimRelax as R;
    draw_yes_no_buttons(ui, R(true), R(false), actions);
}

fn constraint_removal_dialog(
    ui: &Ui,
    state: &GuiCommandState,
    status: Option<GuiSketchMoveStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let asking = status.is_some_and(|v| v.stage == GuiSketchMoveStage::ConfirmConstraintRemoval);
    if asking {
        ui.open_popup(CONSTRAINT_REMOVAL_POPUP);
    }
    let Some(_popup) = ui.modal_dialog(CONSTRAINT_REMOVAL_POPUP) else {
        return;
    };
    if !asking {
        return ui.close_current_popup();
    }
    draw_constraint_removal_body(ui, state, actions);
}

fn draw_constraint_removal_body(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.plain_text("The geometry being moved is constrained. Remove constraints?");
    ui.spacing();
    let prompt = ApplicationPrompt::RemoveSketchConstraintsOnMove;
    actions.extend(frequency_list(ui, state, prompt));
    ui.spacing();
    use GuiSketchMoveAction::RespondConstraintRemoval as R;
    draw_yes_no_buttons(ui, R(true), R(false), actions);
}

fn rejection_copy(stage: GuiSketchMoveStage) -> Option<(Option<&'static str>, &'static str)> {
    const MSG: &str = "The selected geometry could not be moved. Check Constraint Settings for Sketch Edit Tools.";
    match stage {
        GuiSketchMoveStage::ZeroDisplacement => {
            Some((Some("The base point and end point must be different."), MSG))
        }
        GuiSketchMoveStage::ConstrainedRejection => Some((None, MSG)),
        _ => None,
    }
}

fn rejected_move_dialog(
    ui: &Ui,
    status: Option<GuiSketchMoveStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let rejection = status.and_then(|value| rejection_copy(value.stage));
    if rejection.is_some() {
        ui.open_popup(REJECTION_POPUP);
    }
    let Some(_popup) = ui.modal_dialog(REJECTION_POPUP) else {
        return;
    };
    let Some((detail, message)) = rejection else {
        return ui.close_current_popup();
    };
    draw_rejection_body(ui, detail, message, actions);
}

fn draw_rejection_body(
    ui: &Ui,
    detail: Option<&str>,
    message: &str,
    actions: &mut Vec<GuiShellAction>,
) {
    if let Some(line) = detail {
        ui.plain_text(line);
    }
    ui.plain_text(message);
    if ui.push_button("Cancel") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchMove(
            GuiSketchMoveAction::CancelRejection,
        ));
    }
}

/// Whether `action` applies at the current Move stage.
pub(crate) fn sketch_move_enabled(state: &GuiCommandState, action: GuiSketchMoveAction) -> bool {
    use crate::{GuiSketchMoveAction as A, GuiSketchMoveStage as S};
    let st = state.sketch_move;
    let at = |stage| st.is_some_and(|s| s.stage == stage);
    match action {
        A::Start => state.sketch_at_ready && !state.transaction_open,
        A::Done | A::SetDimPolicy(_) | A::SetGeomPolicy(_) => st.is_some(),
        A::SetOptimizeSingle(_) | A::SetCopy(_) => at(S::Geometry),
        A::CancelRejection => at(S::ZeroDisplacement) || at(S::ConstrainedRejection),
        A::RespondDimRelax(_) => at(S::ConfirmDimRelax),
        A::RespondConstraintRemoval(_) => at(S::ConfirmConstraintRemoval),
        A::ChooseBase => {
            at(S::Geometry) && st.is_some_and(|s| s.selection_count > 0) && !state.transaction_open
        }
    }
}
