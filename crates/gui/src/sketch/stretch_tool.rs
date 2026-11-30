// SPDX-License-Identifier: GPL-2.0-only
//! The 2D Sketch Stretch dockable tool window, constraint policies, and prompt modals.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};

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
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchStretchDimPolicy {
    #[default]
    Prompt,
    Always,
    Never,
    IfNoEquation,
}

impl GuiSketchStretchDimPolicy {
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

/// Geometric constraint breaking policy for Stretch.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchStretchGeomPolicy {
    #[default]
    Prompt,
    Always,
    Never,
}

impl GuiSketchStretchGeomPolicy {
    pub const ALL: [Self; 3] = [Self::Prompt, Self::Always, Self::Never];
    pub fn label(self) -> &'static str {
        match self {
            Self::Prompt => "Prompt",
            Self::Always => "Always",
            Self::Never => "Never",
        }
    }
}

/// Message frequency choice inside Stretch's constraint prompt dialogs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiStretchPromptFrequency {
    #[default]
    Always,
    OncePerOperation,
    ThisSession,
    Never,
}

impl GuiStretchPromptFrequency {
    pub const ALL: [Self; 4] = [
        Self::Always,
        Self::OncePerOperation,
        Self::ThisSession,
        Self::Never,
    ];
    pub fn label(self) -> &'static str {
        match self {
            Self::Always => "Always show this message",
            Self::OncePerOperation => "Prompt only once per operation",
            Self::ThisSession => "Do not show this message again this session",
            Self::Never => "Never show this message again",
        }
    }
}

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
    if !ui.collapsing_header("Constraint Policies", imgui::TreeNodeFlags::empty()) {
        return;
    }
    if let Some(_combo) = ui.begin_combo("Relax Dimensions", status.dim_policy.label()) {
        for policy in GuiSketchStretchDimPolicy::ALL {
            if ui
                .selectable_config(policy.label())
                .selected(policy == status.dim_policy)
                .build()
                && policy != status.dim_policy
            {
                actions.push(GuiShellAction::SketchStretch(
                    GuiSketchStretchAction::SetDimPolicy(policy),
                ));
            }
        }
    }
    if let Some(_combo) = ui.begin_combo("Break Constraints", status.geom_policy.label()) {
        for policy in GuiSketchStretchGeomPolicy::ALL {
            if ui
                .selectable_config(policy.label())
                .selected(policy == status.geom_policy)
                .build()
                && policy != status.geom_policy
            {
                actions.push(GuiShellAction::SketchStretch(
                    GuiSketchStretchAction::SetGeomPolicy(policy),
                ));
            }
        }
    }
}

fn draw_frequency_combo(
    ui: &Ui,
    current: GuiStretchPromptFrequency,
    actions: &mut Vec<GuiShellAction>,
) {
    if let Some(_combo) = ui.begin_combo("Prompts", current.label()) {
        for freq in GuiStretchPromptFrequency::ALL {
            let disabled = matches!(
                freq,
                GuiStretchPromptFrequency::OncePerOperation | GuiStretchPromptFrequency::Never
            );
            let _dis = disabled.then(|| ui.begin_disabled(true));
            if ui
                .selectable_config(freq.label())
                .selected(freq == current)
                .build()
                && !disabled
                && freq != current
            {
                actions.push(GuiShellAction::SketchStretch(
                    GuiSketchStretchAction::SetPromptFrequency(freq),
                ));
            }
        }
    }
}

fn dim_relax_dialog(
    ui: &Ui,
    status: Option<GuiSketchStretchStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let asking = status.is_some_and(|value| value.stage == GuiSketchStretchStage::ConfirmDimRelax);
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
    let freq = status.map_or(GuiStretchPromptFrequency::Always, |s| s.prompt_frequency);
    ui.text("Existing dimensions on the selected geometry may need to be relaxed. Relax dimensions if necessary?");
    draw_frequency_combo(ui, freq, actions);
    ui.spacing();
    if ui.button("Yes") {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchStretch(
            GuiSketchStretchAction::RespondDimRelax(true),
        ));
    }
    ui.same_line();
    let _no_hl = ui.push_style_color(StyleColor::Button, DEFAULT_NO_HIGHLIGHT);
    if ui.button("No") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchStretch(
            GuiSketchStretchAction::RespondDimRelax(false),
        ));
    }
}

fn geom_remove_dialog(
    ui: &Ui,
    status: Option<GuiSketchStretchStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let asking =
        status.is_some_and(|value| value.stage == GuiSketchStretchStage::ConfirmGeomRemove);
    if asking {
        ui.open_popup(GEOM_REMOVE_POPUP);
    }
    let Some(_popup) = ui.begin_modal_popup(GEOM_REMOVE_POPUP) else {
        return;
    };
    if !asking {
        ui.close_current_popup();
        return;
    }
    let freq = status.map_or(GuiStretchPromptFrequency::Always, |s| s.prompt_frequency);
    ui.text("The geometry being stretched is constrained to other geometry. Remove constraints?");
    draw_frequency_combo(ui, freq, actions);
    ui.spacing();
    if ui.button("Yes") {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchStretch(
            GuiSketchStretchAction::RespondGeomRemove(true),
        ));
    }
    ui.same_line();
    let _no_hl = ui.push_style_color(StyleColor::Button, DEFAULT_NO_HIGHLIGHT);
    if ui.button("No") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchStretch(
            GuiSketchStretchAction::RespondGeomRemove(false),
        ));
    }
}

fn rejected_stretch_dialog(
    ui: &Ui,
    status: Option<GuiSketchStretchStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let rejected =
        status.is_some_and(|value| value.stage == GuiSketchStretchStage::ConstrainedRejection);
    if rejected {
        ui.open_popup(REJECTION_POPUP);
    }
    let Some(_popup) = ui.begin_modal_popup(REJECTION_POPUP) else {
        return;
    };
    if !rejected {
        ui.close_current_popup();
        return;
    }
    ui.text(
        "The selected geometry could not be stretched. Check Constraint Settings for Sketch Edit Tools.",
    );
    if ui.button("Cancel") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchStretch(
            GuiSketchStretchAction::CancelRejection,
        ));
    }
}
