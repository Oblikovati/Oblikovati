// SPDX-License-Identifier: GPL-2.0-only
//! Modeless 2D Sketch Auto Dimension dialog.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiDimensionAction, GuiShellAction};
use imgui::{StyleColor, Ui};

const TITLE: &str = "Auto Dimension";
const ACTIVE_BG: [f32; 4] = [0.22, 0.50, 0.78, 1.0];

/// Snapshot of the open Auto Dimension dialog rendered by the GUI.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiAutoDimensionStatus {
    pub dimensions: bool,
    pub constraints: bool,
    pub dimensions_required: usize,
    pub selected_curves: usize,
    pub curves_selecting: bool,
}

/// Actions emitted by the 2D Sketch Auto Dimension dialog and ribbon command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiAutoDimensionAction {
    Start,
    SelectCurves,
    SetDimensions(bool),
    SetConstraints(bool),
    Apply,
    Remove,
    Done,
}

pub(crate) fn panel(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
    dock: &crate::external_dock_window::ExternalDockWindow,
) {
    if !dock.is_open() {
        return;
    }
    let Some(status) = state.auto_dimension else {
        return;
    };
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        TITLE,
        [24.0, 140.0],
        [248.0, 204.0],
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(ui, TITLE, &mut open).build(
        || {
            draw_selector(ui, status, actions);
            ui.separator();
            draw_options(ui, status, actions);
            ui.spacing();
            ui.text(format!(
                "{} Dimensions Required",
                status.dimensions_required
            ));
            ui.separator();
            draw_buttons(ui, actions);
            if ui.is_key_pressed_no_repeat(imgui::Key::Escape) {
                emit(actions, GuiAutoDimensionAction::Done);
            }
        },
    );
    if !open {
        emit(actions, GuiAutoDimensionAction::Done);
    }
}

fn draw_selector(ui: &Ui, status: GuiAutoDimensionStatus, actions: &mut Vec<GuiShellAction>) {
    let _color = status
        .curves_selecting
        .then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BG));
    if crate::widget_abi::button(ui, "Curves", [92.0, 22.0]) {
        emit(actions, GuiAutoDimensionAction::SelectCurves);
    }
    drop(_color);
    if status.selected_curves > 0 {
        ui.same_line();
        ui.text(format!("{} selected", status.selected_curves));
    }
}

fn draw_options(ui: &Ui, status: GuiAutoDimensionStatus, actions: &mut Vec<GuiShellAction>) {
    let mut dimensions = status.dimensions;
    if ui.checkbox("Dimensions", &mut dimensions) {
        emit(actions, GuiAutoDimensionAction::SetDimensions(dimensions));
    }
    let mut constraints = status.constraints;
    if ui.checkbox("Constraints", &mut constraints) {
        emit(actions, GuiAutoDimensionAction::SetConstraints(constraints));
    }
}

fn draw_buttons(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    if crate::widget_abi::button(ui, "Apply", [70.0, 24.0]) {
        emit(actions, GuiAutoDimensionAction::Apply);
    }
    ui.same_line();
    if crate::widget_abi::button(ui, "Remove", [70.0, 24.0]) {
        emit(actions, GuiAutoDimensionAction::Remove);
    }
    ui.same_line();
    if crate::widget_abi::button(ui, "Done", [70.0, 24.0]) {
        emit(actions, GuiAutoDimensionAction::Done);
    }
}

fn emit(actions: &mut Vec<GuiShellAction>, action: GuiAutoDimensionAction) {
    actions.push(GuiShellAction::Dimension(
        GuiDimensionAction::AutoDimension(action),
    ));
}
