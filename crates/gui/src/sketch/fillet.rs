// SPDX-License-Identifier: GPL-2.0-only
//! Modeless 2D Sketch Fillet dialog, radius dropdown, Parameters helper link, and equals toggle.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{InputTextFlags, StyleColor, Ui};

const TITLE: &str = "2D Fillet";
const RADIUS_MENU: &str = "##fillet-radius-dropdown";
const INVALID_TEXT: [f32; 4] = [0.95, 0.25, 0.25, 1.0];
const ACTIVE_BG: [f32; 4] = [0.22, 0.50, 0.78, 1.0];

/// Snapshot of the open 2D Sketch Fillet dialog rendered by the GUI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchFilletStatus {
    pub radius: String,
    pub radius_invalid: bool,
    pub independent_radii: bool,
    pub recent_radii: Vec<String>,
    pub focus_radius_select_all: bool,
}

/// Actions emitted by the 2D Sketch Fillet dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchFilletAction {
    SetRadius(String),
    SetIndependentRadii(bool),
    SelectRecentRadius(String),
    ClearFocusSelectAll,
    Cancel,
}

pub(crate) fn panel(
    ui: &Ui,
    state: &GuiCommandState,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
    dock: &crate::external_dock_window::ExternalDockWindow,
) {
    if !dock.is_open() {
        return;
    }
    let Some(status) = state.sketch_fillet.as_ref() else {
        return;
    };
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        TITLE,
        [280.0, 92.0],
        [330.0, 118.0],
    );
    let mut open = true;
    let mut escape_cancel = false;
    crate::external_dock_window::ExternalDockWindow::dockable_window(ui, TITLE, &mut open).build(
        || {
            let popup_open = draw_radius_row(ui, status, parameters, actions);
            if !parameters.is_open()
                && !popup_open
                && ui.is_key_pressed_no_repeat(imgui::Key::Escape)
            {
                escape_cancel = true;
            }
        },
    );
    if !open || escape_cancel {
        actions.push(GuiShellAction::SketchFillet(GuiSketchFilletAction::Cancel));
    }
}

fn draw_radius_row(
    ui: &Ui,
    status: &GuiSketchFilletStatus,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let _eq_color = status
        .independent_radii
        .then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BG));
    if crate::widget_abi::button(ui, "=", [28.0, 22.0]) {
        actions.push(GuiShellAction::SketchFillet(
            GuiSketchFilletAction::SetIndependentRadii(!status.independent_radii),
        ));
    }
    drop(_eq_color);
    ui.same_line();
    ui.text("Radius");
    ui.same_line();
    let _text_color = status
        .radius_invalid
        .then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT));
    let _width = ui.push_item_width(136.0);
    let mut draft = status.radius.clone();
    let flags = if status.focus_radius_select_all {
        ui.set_keyboard_focus_here();
        InputTextFlags::AUTO_SELECT_ALL
    } else {
        InputTextFlags::empty()
    };
    let changed = ui
        .input_text("##fillet-radius", &mut draft)
        .flags(flags)
        .build();
    if status.focus_radius_select_all && ui.is_item_active() {
        actions.push(GuiShellAction::SketchFillet(
            GuiSketchFilletAction::ClearFocusSelectAll,
        ));
    }
    if changed {
        actions.push(GuiShellAction::SketchFillet(
            GuiSketchFilletAction::SetRadius(draft),
        ));
    }
    drop(_width);
    drop(_text_color);
    ui.same_line();
    if crate::widget_abi::button(ui, "v##fillet-radius-menu", [24.0, 22.0]) {
        ui.open_popup(RADIUS_MENU);
    }
    let mut popup_open = false;
    if let Some(_popup) = ui.begin_popup(RADIUS_MENU) {
        popup_open = true;
        if ui.menu_item("Parameters") {
            parameters.set_open(true);
            ui.close_current_popup();
        }
        if !status.recent_radii.is_empty() {
            ui.separator();
            for entry in &status.recent_radii {
                if ui.menu_item(entry) {
                    actions.push(GuiShellAction::SketchFillet(
                        GuiSketchFilletAction::SelectRecentRadius(entry.clone()),
                    ));
                    ui.close_current_popup();
                }
            }
        }
    }
    popup_open
}
