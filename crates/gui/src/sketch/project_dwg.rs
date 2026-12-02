// SPDX-License-Identifier: GPL-2.0-only
//! 2D Sketch Project DWG Geometry (drawing-underlay projection) mini-toolbar and types.
use crate::{
    GuiCommandState, GuiShellAction, GuiSketchProjectGeometryAction, GuiSketchProjectGeometryMode,
};
use imgui::{Condition, StyleColor, Ui, WindowFlags};

/// Selection filter mode on the 2D Sketch Project DWG Geometry mini-toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiProjectDwgSelectionMode {
    SingleGeometry,
    Loops,
    Blocks,
}

/// Live state of the 2D Sketch Project DWG Geometry floating mini-toolbar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiSketchProjectDwgStatus {
    pub selection_mode: GuiProjectDwgSelectionMode,
    pub options_open: bool,
    pub pinned: bool,
    pub auto_fade: bool,
    pub has_eligible_underlay: bool,
}

/// Floating window title for the Project DWG Geometry mini-toolbar.
pub const PROJECT_DWG_MINI_TOOLBAR_TITLE: &str = "Project DWG Geometry";

const ACTIVE_BG: [f32; 4] = [0.22, 0.44, 0.72, 1.0];
const CANCEL_BG: [f32; 4] = [0.72, 0.16, 0.16, 1.0];
const CANCEL_HOVER_BG: [f32; 4] = [0.84, 0.22, 0.22, 1.0];
const CANCEL_ACTIVE_BG: [f32; 4] = [0.60, 0.12, 0.12, 1.0];

/// Render the floating Project DWG Geometry mini-toolbar and its options menu when active.
pub(crate) fn mini_toolbar(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    let Some(GuiSketchProjectGeometryMode::ProjectDwg(status)) = state.sketch_project_geometry
    else {
        return;
    };
    if ui.is_key_pressed(imgui::Key::Escape) {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::Cancel,
        ));
        return;
    }
    let flags =
        WindowFlags::ALWAYS_AUTO_RESIZE | WindowFlags::NO_COLLAPSE | WindowFlags::NO_SAVED_SETTINGS;
    ui.window(PROJECT_DWG_MINI_TOOLBAR_TITLE)
        .position([280.0, 120.0], Condition::FirstUseEver)
        .flags(flags)
        .build(|| {
            draw_selection_buttons(ui, status, actions);
            ui.same_line();
            draw_cancel_button(ui, actions);
            ui.same_line();
            if ui.button("Options##dwg-options") {
                actions.push(GuiShellAction::SketchProjectGeometry(
                    GuiSketchProjectGeometryAction::ToggleDwgOptionsMenu,
                ));
            }
            if status.options_open {
                ui.separator();
                draw_options_menu(ui, status, actions);
            }
        });
}

fn draw_selection_buttons(
    ui: &Ui,
    status: GuiSketchProjectDwgStatus,
    actions: &mut Vec<GuiShellAction>,
) {
    let modes = [
        (
            GuiProjectDwgSelectionMode::SingleGeometry,
            "Single##dwg-single",
            "Single Geometry",
        ),
        (
            GuiProjectDwgSelectionMode::Loops,
            "Loops##dwg-loops",
            "Connected Geometry (Loops)",
        ),
        (
            GuiProjectDwgSelectionMode::Blocks,
            "Blocks##dwg-blocks",
            "Drawing Blocks",
        ),
    ];
    for (index, (mode, label, tooltip)) in modes.into_iter().enumerate() {
        if index > 0 {
            ui.same_line();
        }
        let active = status.selection_mode == mode;
        let _bg = active.then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BG));
        if ui.button(label) {
            actions.push(GuiShellAction::SketchProjectGeometry(
                GuiSketchProjectGeometryAction::SetDwgSelectionMode(mode),
            ));
        }
        if ui.is_item_hovered() {
            ui.tooltip_text(tooltip);
        }
    }
}

fn draw_cancel_button(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    let _bg = ui.push_style_color(StyleColor::Button, CANCEL_BG);
    let _hover = ui.push_style_color(StyleColor::ButtonHovered, CANCEL_HOVER_BG);
    let _active = ui.push_style_color(StyleColor::ButtonActive, CANCEL_ACTIVE_BG);
    if ui.button("X##dwg-cancel") {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::Cancel,
        ));
    }
    if ui.is_item_hovered() {
        ui.tooltip_text("Cancel");
    }
}

fn draw_options_menu(
    ui: &Ui,
    status: GuiSketchProjectDwgStatus,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut pinned = status.pinned;
    if ui.checkbox("Pin Mini-Toolbar Position", &mut pinned) {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::ToggleDwgPin,
        ));
    }
    let mut auto_fade = status.auto_fade;
    if ui.checkbox("Auto Fade", &mut auto_fade) {
        actions.push(GuiShellAction::SketchProjectGeometry(
            GuiSketchProjectGeometryAction::ToggleDwgAutoFade,
        ));
    }
}
