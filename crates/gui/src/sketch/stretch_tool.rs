// SPDX-License-Identifier: GPL-2.0-only
//! The 2D Sketch Stretch dockable tool window, constraint policies, and prompt modals.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const DIM_RELAX_POPUP: &str = "Relax Dimensions";
const GEOM_REMOVE_POPUP: &str = "Remove Constraints";
const REJECTION_POPUP: &str = "Stretch could not be completed";
const STRETCH_CANVAS_MENU: &str = "##stretch-canvas-menu";
const DEFAULT_NO_HIGHLIGHT: [f32; 4] = [0.22, 0.48, 0.85, 1.0];

/// One stage of a 2D sketch Stretch command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchStretchStage {
    Geometry,
    BasePoint,
    ConfirmDimRelax,
    ConfirmGeomRemove,
    Target,
    ConstrainedRejection,
}

/// Dimensional constraint relaxation policy for Stretch.
pub type GuiSketchStretchDimPolicy = super::scale_tool::GuiSketchScaleDimPolicy;
/// Geometric constraint breaking policy for Stretch.
pub type GuiSketchStretchGeomPolicy = super::scale_tool::GuiSketchScaleGeomPolicy;
/// Message frequency choice inside Stretch's constraint prompt dialogs.
pub type GuiStretchPromptFrequency = super::scale_tool::GuiScalePromptFrequency;

/// Current Stretch stage, selection count, and constraint policies.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchStretchStatus {
    pub stage: GuiSketchStretchStage,
    pub selection_count: usize,
    pub optimize_single: bool,
    pub dim_policy: GuiSketchStretchDimPolicy,
    pub geom_policy: GuiSketchStretchGeomPolicy,
    pub prompt_frequency: GuiStretchPromptFrequency,
    pub base_generation: u64,
}

/// Control the current 2D Sketch Stretch command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchStretchAction {
    Start,
    Done,
    Select,
    SelectAll,
    ChooseBasePoint,
    SetOptimizeSingle(bool),
    SetDimPolicy(GuiSketchStretchDimPolicy),
    SetGeomPolicy(GuiSketchStretchGeomPolicy),
    SetPromptFrequency(GuiStretchPromptFrequency),
    RespondDimRelax(bool),
    RespondGeomRemove(bool),
    CancelRejection,
}

pub(crate) fn panel(
    ui: &Ui,
    state: &GuiCommandState,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    actions: &mut Vec<GuiShellAction>,
    dock: &crate::external_dock_window::ExternalDockWindow,
) {
    precise.sync_stretch_context(state.sketch_stretch);
    if !dock.is_open() {
        return;
    }
    let Some(status) = state.sketch_stretch else {
        dim_relax_dialog(ui, None, actions);
        geom_remove_dialog(ui, None, actions);
        rejected_stretch_dialog(ui, None, actions);
        return;
    };
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        "Stretch",
        [1100., 250.],
        [340., 270.],
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(ui, "Stretch", &mut open)
        .build(|| {
            draw_body(ui, state, status, precise, actions);
        });
    dim_relax_dialog(ui, Some(status), actions);
    geom_remove_dialog(ui, Some(status), actions);
    rejected_stretch_dialog(ui, Some(status), actions);
    draw_canvas_menu(ui, status, actions);
    if !open {
        actions.push(GuiShellAction::SketchStretch(GuiSketchStretchAction::Done));
    }
}

fn draw_canvas_menu(ui: &Ui, status: GuiSketchStretchStatus, actions: &mut Vec<GuiShellAction>) {
    if status.stage != GuiSketchStretchStage::Geometry {
        return;
    }
    let over_panel = ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel());
    if !over_panel && ui.is_mouse_released(imgui::MouseButton::Right) {
        ui.open_popup(STRETCH_CANVAS_MENU);
    }
    let Some(_popup) = ui.begin_popup(STRETCH_CANVAS_MENU) else {
        return;
    };
    if ui.menu_item("Select All") {
        actions.push(GuiShellAction::SketchStretch(
            GuiSketchStretchAction::SelectAll,
        ));
        ui.close_current_popup();
    }
    if ui.menu_item("Done") {
        actions.push(GuiShellAction::SketchStretch(GuiSketchStretchAction::Done));
        ui.close_current_popup();
    }
}

fn draw_body(
    ui: &Ui,
    state: &GuiCommandState,
    status: GuiSketchStretchStatus,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text(stage_caption(status.stage));
    if ui.button("Select") {
        actions.push(GuiShellAction::SketchStretch(
            GuiSketchStretchAction::Select,
        ));
    }
    ui.same_line();
    let base = GuiShellAction::SketchStretch(GuiSketchStretchAction::ChooseBasePoint);
    let disabled = ui.begin_disabled(!base.enabled(state));
    if ui.button("Base Point") {
        actions.push(base);
    }
    drop(disabled);
    draw_options(ui, status, precise, actions);
    draw_policies(ui, status, actions);
    if ui.button("Done") {
        actions.push(GuiShellAction::SketchStretch(GuiSketchStretchAction::Done));
    }
}

fn stage_caption(stage: GuiSketchStretchStage) -> &'static str {
    match stage {
        GuiSketchStretchStage::Geometry => "Select geometry",
        GuiSketchStretchStage::BasePoint => "Select base point",
        GuiSketchStretchStage::ConfirmDimRelax => "Relax dimensions?",
        GuiSketchStretchStage::ConfirmGeomRemove => "Remove constraints?",
        GuiSketchStretchStage::Target => "Select end point",
        GuiSketchStretchStage::ConstrainedRejection => "Stretch could not be completed",
    }
}

fn draw_options(
    ui: &Ui,
    status: GuiSketchStretchStatus,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut enabled = precise.stretch_option();
    if ui.checkbox("Precise Input", &mut enabled) {
        precise.set_stretch_option(enabled);
    }
    let mut optimize = status.optimize_single;
    if ui.checkbox("Optimize for Single Selection", &mut optimize) {
        actions.push(GuiShellAction::SketchStretch(
            GuiSketchStretchAction::SetOptimizeSingle(optimize),
        ));
    }
}

fn draw_policies(ui: &Ui, status: GuiSketchStretchStatus, actions: &mut Vec<GuiShellAction>) {
    super::constraint_prompts::draw_constraint_policies(
        ui,
        status.dim_policy,
        status.geom_policy,
        actions,
        |policy| GuiShellAction::SketchStretch(GuiSketchStretchAction::SetDimPolicy(policy)),
        |policy| GuiShellAction::SketchStretch(GuiSketchStretchAction::SetGeomPolicy(policy)),
    );
}

fn dim_relax_dialog(
    ui: &Ui,
    status: Option<GuiSketchStretchStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    super::constraint_prompts::draw_confirm_prompt_dialog(
        ui,
        DIM_RELAX_POPUP,
        status.is_some_and(|v| v.stage == GuiSketchStretchStage::ConfirmDimRelax),
        "Existing dimensions on the selected geometry may need to be relaxed. Relax dimensions if necessary?",
        status.map_or(GuiStretchPromptFrequency::Always, |s| s.prompt_frequency),
        true,
        Some(DEFAULT_NO_HIGHLIGHT),
        actions,
        |f| GuiShellAction::SketchStretch(GuiSketchStretchAction::SetPromptFrequency(f)),
        |ok| GuiShellAction::SketchStretch(GuiSketchStretchAction::RespondDimRelax(ok)),
    );
}

fn geom_remove_dialog(
    ui: &Ui,
    status: Option<GuiSketchStretchStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    super::constraint_prompts::draw_confirm_prompt_dialog(
        ui,
        GEOM_REMOVE_POPUP,
        status.is_some_and(|v| v.stage == GuiSketchStretchStage::ConfirmGeomRemove),
        "The geometry being stretched is constrained to other geometry. Remove constraints?",
        status.map_or(GuiStretchPromptFrequency::Always, |s| s.prompt_frequency),
        true,
        Some(DEFAULT_NO_HIGHLIGHT),
        actions,
        |f| GuiShellAction::SketchStretch(GuiSketchStretchAction::SetPromptFrequency(f)),
        |ok| GuiShellAction::SketchStretch(GuiSketchStretchAction::RespondGeomRemove(ok)),
    );
}

fn rejected_stretch_dialog(
    ui: &Ui,
    status: Option<GuiSketchStretchStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    super::constraint_prompts::draw_rejection_dialog(
        ui,
        REJECTION_POPUP,
        status.is_some_and(|v| v.stage == GuiSketchStretchStage::ConstrainedRejection),
        "The selected geometry could not be stretched. Check Constraint Settings for Sketch Edit Tools.",
        || {
            actions.push(GuiShellAction::SketchStretch(
                GuiSketchStretchAction::CancelRejection,
            ))
        },
    );
}
