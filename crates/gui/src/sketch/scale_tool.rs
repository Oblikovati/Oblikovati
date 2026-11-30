// SPDX-License-Identifier: GPL-2.0-only
//! The 2D Sketch Scale dockable tool window, factor expression menu, and constraint modals.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};

const FACTOR_MENU: &str = "##scale-factor-menu";
const DIM_RELAX_POPUP: &str = "Relax Dimensions";
const GEOM_REMOVE_POPUP: &str = "Remove Constraints";
const REJECTION_POPUP: &str = "Scale could not be completed";
const INVALID_TEXT: [f32; 4] = [0.95, 0.2, 0.2, 1.0];

/// One stage of a 2D sketch Scale command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchScaleStage {
    Geometry,
    BasePoint,
    ConfirmDimRelax,
    ConfirmGeomRemove,
    Factor,
    ConstrainedRejection,
}

/// Dimensional constraint relaxation policy for Scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchScaleDimPolicy {
    #[default]
    Prompt,
    Always,
    Never,
    IfNoEquation,
}

impl GuiSketchScaleDimPolicy {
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

/// Geometric constraint breaking policy for Scale.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchScaleGeomPolicy {
    #[default]
    Prompt,
    Always,
    Never,
}

impl GuiSketchScaleGeomPolicy {
    pub const ALL: [Self; 3] = [Self::Prompt, Self::Always, Self::Never];
    pub fn label(self) -> &'static str {
        match self {
            Self::Prompt => "Prompt",
            Self::Always => "Always",
            Self::Never => "Never",
        }
    }
}

/// Message frequency choice inside Scale's constraint prompt dialogs.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiScalePromptFrequency {
    #[default]
    Always,
    OncePerOperation,
    ThisSession,
    Never,
}

impl GuiScalePromptFrequency {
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

/// Current Scale stage, factor input state, and constraint policies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchScaleStatus {
    pub stage: GuiSketchScaleStage,
    pub selection_count: usize,
    pub optimize_single: bool,
    pub factor: String,
    pub factor_invalid: bool,
    pub factor_selected_all: bool,
    pub factor_revision: u64,
    pub factor_tooltip: Option<String>,
    pub apply_enabled: bool,
    pub dim_policy: GuiSketchScaleDimPolicy,
    pub geom_policy: GuiSketchScaleGeomPolicy,
    pub recent_factors: Vec<String>,
    pub picking_dimension: bool,
    pub measuring_factor: bool,
    pub prompt_frequency: GuiScalePromptFrequency,
}

/// Control the current 2D Sketch Scale command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchScaleAction {
    Start,
    Done,
    Select,
    ChooseBasePoint,
    SetOptimizeSingle(bool),
    SetFactor(String),
    SetFactorSelectedAll(bool),
    SetDimPolicy(GuiSketchScaleDimPolicy),
    SetGeomPolicy(GuiSketchScaleGeomPolicy),
    StartMeasure,
    SelectFeatureDimension,
    OpenParameters,
    DismissFactorMenu,
    SelectRecentFactor(String),
    SetPromptFrequency(GuiScalePromptFrequency),
    RespondDimRelax(bool),
    RespondGeomRemove(bool),
    Apply,
    CancelRejection,
}

pub(crate) fn panel(
    ui: &Ui,
    state: &GuiCommandState,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
    dock: &crate::external_dock_window::ExternalDockWindow,
) {
    precise.sync_scale_context(state.sketch_scale.as_ref());
    if !dock.is_open() {
        return;
    }
    let Some(status) = state.sketch_scale.as_ref() else {
        dim_relax_dialog(ui, None, actions);
        geom_remove_dialog(ui, None, actions);
        rejected_scale_dialog(ui, None, actions);
        return;
    };
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        "Scale",
        [1100., 250.],
        [340., 310.],
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(ui, "Scale", &mut open).build(
        || {
            draw_body(ui, state, status, precise, parameters, actions);
        },
    );
    dim_relax_dialog(ui, Some(status), actions);
    geom_remove_dialog(ui, Some(status), actions);
    rejected_scale_dialog(ui, Some(status), actions);
    if !open {
        actions.push(GuiShellAction::SketchScale(GuiSketchScaleAction::Done));
    }
}

fn draw_body(
    ui: &Ui,
    state: &GuiCommandState,
    status: &GuiSketchScaleStatus,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text(stage_caption(status.stage));
    if ui.button("Select") {
        actions.push(GuiShellAction::SketchScale(GuiSketchScaleAction::Select));
    }
    ui.same_line();
    let base = GuiShellAction::SketchScale(GuiSketchScaleAction::ChooseBasePoint);
    let disabled = ui.begin_disabled(!base.enabled(state));
    if ui.button("Base Point") {
        actions.push(base);
    }
    drop(disabled);
    draw_factor_row(ui, status, parameters, actions);
    draw_options(ui, status, precise, actions);
    draw_policies(ui, status, actions);
    let apply = GuiShellAction::SketchScale(GuiSketchScaleAction::Apply);
    let disabled = ui.begin_disabled(!apply.enabled(state));
    if ui.button("Apply") {
        actions.push(apply);
    }
    drop(disabled);
    ui.same_line();
    if ui.button("Done") {
        actions.push(GuiShellAction::SketchScale(GuiSketchScaleAction::Done));
    }
}

fn stage_caption(stage: GuiSketchScaleStage) -> &'static str {
    match stage {
        GuiSketchScaleStage::Geometry => "Select geometry",
        GuiSketchScaleStage::BasePoint => "Select base point",
        GuiSketchScaleStage::ConfirmDimRelax => "Relax dimensions?",
        GuiSketchScaleStage::ConfirmGeomRemove => "Remove constraints?",
        GuiSketchScaleStage::Factor => "Enter scale factor",
        GuiSketchScaleStage::ConstrainedRejection => "Scale could not be completed",
    }
}

fn draw_factor_row(
    ui: &Ui,
    status: &GuiSketchScaleStatus,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Scale Factor");
    ui.same_line();
    let editable = matches!(
        status.stage,
        GuiSketchScaleStage::Factor
            | GuiSketchScaleStage::Geometry
            | GuiSketchScaleStage::BasePoint
    );
    let disabled = ui.begin_disabled(!editable);
    let _red = status
        .factor_invalid
        .then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT));
    let mut text = status.factor.clone();
    ui.set_next_item_width(140.0);
    if status.factor_selected_all && status.stage == GuiSketchScaleStage::Factor {
        ui.set_keyboard_focus_here();
    }
    let input_id = format!("##scale-factor-{}", status.factor_revision);
    let changed = ui
        .input_text(&input_id, &mut text)
        .auto_select_all(status.factor_selected_all)
        .build();
    if status.factor_selected_all && ui.is_item_active() {
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::SetFactorSelectedAll(false),
        ));
    }
    if changed {
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::SetFactor(text),
        ));
    }
    if ui.is_item_hovered()
        && let Some(tip) = status.factor_tooltip.as_deref()
    {
        ui.tooltip_text(tip);
    }
    drop(_red);
    drop(disabled);
    ui.same_line();
    if crate::widget_abi::button(ui, "v##scale-factor-menu", [24.0, 22.0]) {
        ui.open_popup(FACTOR_MENU);
    }
    draw_factor_menu(ui, status, parameters, actions);
}

fn draw_factor_menu(
    ui: &Ui,
    status: &GuiSketchScaleStatus,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.begin_popup(FACTOR_MENU) else {
        return;
    };
    if ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::DismissFactorMenu,
        ));
        ui.close_current_popup();
        return;
    }
    if ui.menu_item("Measure") {
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::StartMeasure,
        ));
        ui.close_current_popup();
    }
    if ui.menu_item("Select Feature Dimension") {
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::SelectFeatureDimension,
        ));
        ui.close_current_popup();
    }
    if ui.menu_item("Parameters") {
        parameters.set_open(true);
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::OpenParameters,
        ));
        ui.close_current_popup();
    }
    if !status.recent_factors.is_empty() {
        ui.separator();
        for entry in &status.recent_factors {
            if ui.menu_item(entry) {
                actions.push(GuiShellAction::SketchScale(
                    GuiSketchScaleAction::SelectRecentFactor(entry.clone()),
                ));
                ui.close_current_popup();
            }
        }
    }
}

fn draw_options(
    ui: &Ui,
    status: &GuiSketchScaleStatus,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut enabled = precise.scale_option();
    if ui.checkbox("Precise Input", &mut enabled) {
        precise.set_scale_option(enabled);
    }
    let mut optimize = status.optimize_single;
    if ui.checkbox("Optimize for Single Selection", &mut optimize) {
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::SetOptimizeSingle(optimize),
        ));
    }
}

fn draw_policies(ui: &Ui, status: &GuiSketchScaleStatus, actions: &mut Vec<GuiShellAction>) {
    if !ui.collapsing_header("Constraint Policies", imgui::TreeNodeFlags::empty()) {
        return;
    }
    if let Some(_combo) = ui.begin_combo("Relax Dimensions", status.dim_policy.label()) {
        for policy in GuiSketchScaleDimPolicy::ALL {
            if ui
                .selectable_config(policy.label())
                .selected(policy == status.dim_policy)
                .build()
                && policy != status.dim_policy
            {
                actions.push(GuiShellAction::SketchScale(
                    GuiSketchScaleAction::SetDimPolicy(policy),
                ));
            }
        }
    }
    if let Some(_combo) = ui.begin_combo("Break Constraints", status.geom_policy.label()) {
        for policy in GuiSketchScaleGeomPolicy::ALL {
            if ui
                .selectable_config(policy.label())
                .selected(policy == status.geom_policy)
                .build()
                && policy != status.geom_policy
            {
                actions.push(GuiShellAction::SketchScale(
                    GuiSketchScaleAction::SetGeomPolicy(policy),
                ));
            }
        }
    }
}

fn draw_frequency_combo(
    ui: &Ui,
    current: GuiScalePromptFrequency,
    actions: &mut Vec<GuiShellAction>,
) {
    if let Some(_combo) = ui.begin_combo("Prompts", current.label()) {
        for freq in GuiScalePromptFrequency::ALL {
            let disabled = freq == GuiScalePromptFrequency::OncePerOperation;
            let _dis = disabled.then(|| ui.begin_disabled(true));
            if ui
                .selectable_config(freq.label())
                .selected(freq == current)
                .build()
                && !disabled
                && freq != current
            {
                actions.push(GuiShellAction::SketchScale(
                    GuiSketchScaleAction::SetPromptFrequency(freq),
                ));
            }
        }
    }
}

fn dim_relax_dialog(
    ui: &Ui,
    status: Option<&GuiSketchScaleStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let asking = status.is_some_and(|value| value.stage == GuiSketchScaleStage::ConfirmDimRelax);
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
    let freq = status.map_or(GuiScalePromptFrequency::Always, |s| s.prompt_frequency);
    ui.text("Existing dimensions on the selected geometry may need to be relaxed. Relax dimensions if necessary?");
    draw_frequency_combo(ui, freq, actions);
    ui.spacing();
    if ui.button("Yes") {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::RespondDimRelax(true),
        ));
    }
    ui.same_line();
    if ui.button("No") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::RespondDimRelax(false),
        ));
    }
}

fn geom_remove_dialog(
    ui: &Ui,
    status: Option<&GuiSketchScaleStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let asking = status.is_some_and(|value| value.stage == GuiSketchScaleStage::ConfirmGeomRemove);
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
    let freq = status.map_or(GuiScalePromptFrequency::Always, |s| s.prompt_frequency);
    ui.text("The geometry being scaled is constrained to other geometry. Remove constraints?");
    draw_frequency_combo(ui, freq, actions);
    ui.spacing();
    if ui.button("Yes") {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::RespondGeomRemove(true),
        ));
    }
    ui.same_line();
    if ui.button("No") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::RespondGeomRemove(false),
        ));
    }
}

fn rejected_scale_dialog(
    ui: &Ui,
    status: Option<&GuiSketchScaleStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let rejected =
        status.is_some_and(|value| value.stage == GuiSketchScaleStage::ConstrainedRejection);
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
    ui.text("The selected geometry could not be scaled. Check Constraint Settings for Sketch Edit Tools.");
    if ui.button("Cancel") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchScale(
            GuiSketchScaleAction::CancelRejection,
        ));
    }
}
