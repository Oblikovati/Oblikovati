// SPDX-License-Identifier: GPL-2.0-only
//! The 2D Sketch Rotate dockable tool window, angle expression menu, and constraint modals.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{StyleColor, Ui};

const ANGLE_MENU: &str = "##rotate-angle-menu";
const CONSTRAINT_REMOVAL_POPUP: &str = "Remove Constraints";
const REJECTION_POPUP: &str = "Rotate could not be completed";
const INVALID_TEXT: [f32; 4] = [0.95, 0.2, 0.2, 1.0];

/// One stage of a 2D sketch Rotate command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiSketchRotateStage {
    Geometry,
    Center,
    ConfirmConstraintRemoval,
    Angle,
    ConstrainedRejection,
}

/// Dimensional constraint relaxation policy for Rotate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchRotateDimPolicy {
    #[default]
    Prompt,
    Always,
    Never,
    IfNoEquation,
}

impl GuiSketchRotateDimPolicy {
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

/// Geometric constraint breaking policy for Rotate.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchRotateGeomPolicy {
    #[default]
    Prompt,
    Always,
    Never,
}

impl GuiSketchRotateGeomPolicy {
    pub const ALL: [Self; 3] = [Self::Prompt, Self::Always, Self::Never];
    pub fn label(self) -> &'static str {
        match self {
            Self::Prompt => "Prompt",
            Self::Always => "Always",
            Self::Never => "Never",
        }
    }
}

/// Current Rotate stage, angle input state, and constraint policies.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchRotateStatus {
    pub stage: GuiSketchRotateStage,
    pub selection_count: usize,
    pub optimize_single: bool,
    pub copy: bool,
    pub angle: String,
    pub angle_invalid: bool,
    pub angle_selected_all: bool,
    pub angle_revision: u64,
    pub apply_enabled: bool,
    pub dim_policy: GuiSketchRotateDimPolicy,
    pub geom_policy: GuiSketchRotateGeomPolicy,
    pub recent_angles: Vec<String>,
    pub has_pending_precise_center: bool,
    pub picking_dimension: bool,
}

/// Control the current 2D Sketch Rotate command.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchRotateAction {
    Start,
    Done,
    Select,
    ChooseCenter,
    SetOptimizeSingle(bool),
    SetCopy(bool),
    SetAngle(String),
    SetAngleSelectedAll(bool),
    SetDimPolicy(GuiSketchRotateDimPolicy),
    SetGeomPolicy(GuiSketchRotateGeomPolicy),
    SelectFeatureDimension,
    OpenParameters,
    SelectRecentAngle(String),
    ConfirmPreciseCenter,
    RespondConstraintRemoval(bool),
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
    precise.sync_rotate_context(state.sketch_rotate.as_ref());
    if !dock.is_open() {
        return;
    }
    let Some(status) = state.sketch_rotate.as_ref() else {
        constraint_removal_dialog(ui, None, actions);
        rejected_rotate_dialog(ui, None, actions);
        return;
    };
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        "Rotate",
        [1100., 250.],
        [340., 310.],
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(ui, "Rotate", &mut open)
        .build(|| {
            draw_body(ui, state, status, precise, parameters, actions);
        });
    constraint_removal_dialog(ui, Some(status), actions);
    rejected_rotate_dialog(ui, Some(status), actions);
    if !open {
        actions.push(GuiShellAction::SketchRotate(GuiSketchRotateAction::Done));
    }
}

fn draw_body(
    ui: &Ui,
    state: &GuiCommandState,
    status: &GuiSketchRotateStatus,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text(stage_caption(status.stage));
    if ui.button("Select") {
        actions.push(GuiShellAction::SketchRotate(GuiSketchRotateAction::Select));
    }
    ui.same_line();
    let center = GuiShellAction::SketchRotate(GuiSketchRotateAction::ChooseCenter);
    let disabled = ui.begin_disabled(!center.enabled(state));
    if ui.button("Center Point") {
        actions.push(center);
    }
    drop(disabled);
    draw_angle_row(ui, status, parameters, actions);
    draw_options(ui, status, precise, actions);
    draw_policies(ui, status, actions);
    let apply = GuiShellAction::SketchRotate(GuiSketchRotateAction::Apply);
    let disabled = ui.begin_disabled(!apply.enabled(state));
    if ui.button("Apply") {
        actions.push(apply);
    }
    drop(disabled);
    ui.same_line();
    if ui.button("Done") {
        actions.push(GuiShellAction::SketchRotate(GuiSketchRotateAction::Done));
    }
}

fn stage_caption(stage: GuiSketchRotateStage) -> &'static str {
    match stage {
        GuiSketchRotateStage::Geometry => "Select geometry",
        GuiSketchRotateStage::Center => "Select center point",
        GuiSketchRotateStage::ConfirmConstraintRemoval => "Remove constraints?",
        GuiSketchRotateStage::Angle => "Enter angle",
        GuiSketchRotateStage::ConstrainedRejection => "Rotate could not be completed",
    }
}

fn draw_angle_row(
    ui: &Ui,
    status: &GuiSketchRotateStatus,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Angle");
    ui.same_line();
    let angle_editable = status.stage == GuiSketchRotateStage::Angle;
    let disabled = ui.begin_disabled(!angle_editable);
    let _red = status
        .angle_invalid
        .then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT));
    let mut text = status.angle.clone();
    ui.set_next_item_width(140.0);
    if status.angle_selected_all && angle_editable {
        ui.set_keyboard_focus_here();
    }
    let input_id = format!("##rotate-angle-{}", status.angle_revision);
    let changed = ui
        .input_text(&input_id, &mut text)
        .auto_select_all(status.angle_selected_all)
        .build();
    if status.angle_selected_all && ui.is_item_active() {
        actions.push(GuiShellAction::SketchRotate(
            GuiSketchRotateAction::SetAngleSelectedAll(false),
        ));
    }
    if changed {
        actions.push(GuiShellAction::SketchRotate(
            GuiSketchRotateAction::SetAngle(text),
        ));
    }
    drop(_red);
    drop(disabled);
    ui.same_line();
    if crate::widget_abi::button(ui, "v##rotate-angle-menu", [24.0, 22.0]) {
        ui.open_popup(ANGLE_MENU);
    }
    draw_angle_menu(ui, status, parameters, actions);
}

fn draw_angle_menu(
    ui: &Ui,
    status: &GuiSketchRotateStatus,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.begin_popup(ANGLE_MENU) else {
        return;
    };
    if ui.menu_item("Select Feature Dimension") {
        actions.push(GuiShellAction::SketchRotate(
            GuiSketchRotateAction::SelectFeatureDimension,
        ));
        ui.close_current_popup();
    }
    if ui.menu_item("Parameters") {
        parameters.set_open(true);
        actions.push(GuiShellAction::SketchRotate(
            GuiSketchRotateAction::OpenParameters,
        ));
        ui.close_current_popup();
    }
    if !status.recent_angles.is_empty() {
        ui.separator();
        for entry in &status.recent_angles {
            if ui.menu_item(entry) {
                actions.push(GuiShellAction::SketchRotate(
                    GuiSketchRotateAction::SelectRecentAngle(entry.clone()),
                ));
                ui.close_current_popup();
            }
        }
    }
}

fn draw_options(
    ui: &Ui,
    status: &GuiSketchRotateStatus,
    precise: &mut crate::sketch::precise_input::PreciseInputBar,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut copy = status.copy;
    if ui.checkbox("Copy", &mut copy) {
        actions.push(GuiShellAction::SketchRotate(
            GuiSketchRotateAction::SetCopy(copy),
        ));
    }
    let mut enabled = precise.rotate_option();
    if ui.checkbox("Precise Input", &mut enabled) {
        precise.set_rotate_option(enabled);
    }
    let mut optimize = status.optimize_single;
    if ui.checkbox("Optimize for Single Selection", &mut optimize) {
        actions.push(GuiShellAction::SketchRotate(
            GuiSketchRotateAction::SetOptimizeSingle(optimize),
        ));
    }
}

fn draw_policies(ui: &Ui, status: &GuiSketchRotateStatus, actions: &mut Vec<GuiShellAction>) {
    if !ui.collapsing_header("Constraint Policies", imgui::TreeNodeFlags::empty()) {
        return;
    }
    if let Some(_combo) = ui.begin_combo("Relax Dimensions", status.dim_policy.label()) {
        for policy in GuiSketchRotateDimPolicy::ALL {
            if ui
                .selectable_config(policy.label())
                .selected(policy == status.dim_policy)
                .build()
                && policy != status.dim_policy
            {
                actions.push(GuiShellAction::SketchRotate(
                    GuiSketchRotateAction::SetDimPolicy(policy),
                ));
            }
        }
    }
    if let Some(_combo) = ui.begin_combo("Break Constraints", status.geom_policy.label()) {
        for policy in GuiSketchRotateGeomPolicy::ALL {
            if ui
                .selectable_config(policy.label())
                .selected(policy == status.geom_policy)
                .build()
                && policy != status.geom_policy
            {
                actions.push(GuiShellAction::SketchRotate(
                    GuiSketchRotateAction::SetGeomPolicy(policy),
                ));
            }
        }
    }
}

fn constraint_removal_dialog(
    ui: &Ui,
    status: Option<&GuiSketchRotateStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let asking =
        status.is_some_and(|value| value.stage == GuiSketchRotateStage::ConfirmConstraintRemoval);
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
    ui.text("The geometry being rotated is constrained to other geometry. Remove constraints?");
    ui.spacing();
    if ui.button("Yes") {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchRotate(
            GuiSketchRotateAction::RespondConstraintRemoval(true),
        ));
    }
    ui.same_line();
    if ui.button("No") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchRotate(
            GuiSketchRotateAction::RespondConstraintRemoval(false),
        ));
    }
}

fn rejected_rotate_dialog(
    ui: &Ui,
    status: Option<&GuiSketchRotateStatus>,
    actions: &mut Vec<GuiShellAction>,
) {
    let rejected =
        status.is_some_and(|value| value.stage == GuiSketchRotateStage::ConstrainedRejection);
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
    ui.text("The selected geometry could not be rotated.");
    if ui.button("Cancel") || ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchRotate(
            GuiSketchRotateAction::CancelRejection,
        ));
    }
}
