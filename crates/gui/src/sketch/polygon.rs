// SPDX-License-Identifier: GPL-2.0-only
//! Modeless 2D Sketch Polygon dialog, side-count expression menu, validation modals, and size menu.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{InputTextFlags, StyleColor, Ui};

const TITLE: &str = "Polygon";
const RANGE_POPUP: &str = "Expression Out of Range";
const FAILURE_POPUP: &str = "Create Polygon";
const SIDES_MENU: &str = "##polygon-sides-dropdown";
const SIZE_MENU: &str = "##polygon-size-menu";
const INVALID_TEXT: [f32; 4] = [0.95, 0.25, 0.25, 1.0];
const ACTIVE_BG: [f32; 4] = [0.22, 0.50, 0.78, 1.0];

/// Construction mode for the 2D Sketch Polygon command.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchPolygonMode {
    #[default]
    Inscribed,
    Circumscribed,
}

/// Snapshot of the open 2D Sketch Polygon dialog rendered by the GUI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchPolygonStatus {
    pub mode: GuiSketchPolygonMode,
    pub sides_text: String,
    pub sides_invalid: bool,
    pub recent_sides: Vec<String>,
    pub focus_sides_select_all: bool,
    pub dialog_visible: bool,
    pub range_warning: Option<String>,
    pub creation_failure: Option<String>,
    pub has_center: bool,
    pub size_context_token: u64,
    pub autoproject: bool,
}

/// Actions emitted by the 2D Sketch Polygon dialog and its menus.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchPolygonAction {
    SetMode(GuiSketchPolygonMode),
    SetSides(String),
    SelectRecentSides(String),
    ClearFocusSelectAll,
    OpenMeasure,
    SelectFeatureDimension,
    OpenParameters,
    DismissRangeWarning,
    CancelCreationFailure,
    Restart,
    ToggleAutoproject,
    NoteRibbonTooltip,
    Done,
    Cancel,
}

pub(crate) fn panel(
    ui: &Ui,
    state: &GuiCommandState,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
    dock: &crate::external_dock_window::ExternalDockWindow,
    last_size_token: &std::cell::Cell<u64>,
) {
    if !dock.is_open() {
        return;
    }
    let Some(status) = state.sketch_polygon.as_ref() else {
        range_dialog(ui, None, actions);
        failure_dialog(ui, None, actions);
        return;
    };
    if status.dialog_visible {
        crate::external_dock_window::ExternalDockWindow::fit_dockable(
            ui,
            TITLE,
            [280.0, 148.0],
            [260.0, 148.0],
        );
        let mut open = true;
        crate::external_dock_window::ExternalDockWindow::dockable_window(ui, TITLE, &mut open)
            .build(|| {
                draw_modes(ui, status, actions);
                ui.separator();
                draw_sides_row(ui, status, parameters, actions);
                ui.spacing();
                if crate::widget_abi::button(ui, "Done", [76.0, 24.0]) {
                    actions.push(GuiShellAction::SketchPolygon(GuiSketchPolygonAction::Done));
                }
            });
        if !open {
            actions.push(GuiShellAction::SketchPolygon(
                GuiSketchPolygonAction::Cancel,
            ));
        }
    }
    range_dialog(ui, status.range_warning.as_deref(), actions);
    failure_dialog(ui, status.creation_failure.as_deref(), actions);
    size_context_menu(ui, status, actions, last_size_token);
}

fn draw_modes(ui: &Ui, status: &GuiSketchPolygonStatus, actions: &mut Vec<GuiShellAction>) {
    let modes = [
        (GuiSketchPolygonMode::Inscribed, "Inscribed"),
        (GuiSketchPolygonMode::Circumscribed, "Circumscribed"),
    ];
    for (idx, (mode, label)) in modes.into_iter().enumerate() {
        if idx > 0 {
            ui.same_line();
        }
        let active = status.mode == mode;
        let _color = active.then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BG));
        if crate::widget_abi::button(ui, label, [110.0, 24.0]) && !active {
            actions.push(GuiShellAction::SketchPolygon(
                GuiSketchPolygonAction::SetMode(mode),
            ));
        }
        if ui.is_item_hovered() {
            ui.tooltip_text(label);
        }
    }
}

fn draw_sides_row(
    ui: &Ui,
    status: &GuiSketchPolygonStatus,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) {
    let modal_open = status.range_warning.is_some() || status.creation_failure.is_some();
    let select_all = status.focus_sides_select_all && !modal_open;
    let _text_color = status
        .sides_invalid
        .then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT));
    let _width = ui.push_item_width(140.0);
    let mut draft = status.sides_text.clone();
    let flags = if select_all {
        ui.set_keyboard_focus_here();
        InputTextFlags::AUTO_SELECT_ALL
    } else {
        InputTextFlags::empty()
    };
    let changed = ui
        .input_text("##polygon-sides", &mut draft)
        .flags(flags)
        .build();
    let active = ui.is_item_active();
    if ui.is_item_hovered() {
        ui.tooltip_text("Number of Sides");
    }
    drop(_width);
    drop(_text_color);
    if status.focus_sides_select_all && active {
        actions.push(GuiShellAction::SketchPolygon(
            GuiSketchPolygonAction::ClearFocusSelectAll,
        ));
    }
    if changed {
        actions.push(GuiShellAction::SketchPolygon(
            GuiSketchPolygonAction::SetSides(draft),
        ));
    }
    ui.same_line();
    if crate::widget_abi::button(ui, "v##polygon-sides-menu", [24.0, 22.0]) {
        ui.open_popup(SIDES_MENU);
    }
    draw_sides_menu(ui, status, parameters, actions);
}

fn draw_sides_menu(
    ui: &Ui,
    status: &GuiSketchPolygonStatus,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(_popup) = ui.begin_popup(SIDES_MENU) else {
        return;
    };
    if ui.menu_item("Measure") {
        actions.push(GuiShellAction::SketchPolygon(
            GuiSketchPolygonAction::OpenMeasure,
        ));
        ui.close_current_popup();
    }
    if ui.menu_item("Select Feature Dimension") {
        actions.push(GuiShellAction::SketchPolygon(
            GuiSketchPolygonAction::SelectFeatureDimension,
        ));
        ui.close_current_popup();
    }
    if ui.menu_item("Parameters") {
        parameters.set_open(true);
        actions.push(GuiShellAction::SketchPolygon(
            GuiSketchPolygonAction::OpenParameters,
        ));
        ui.close_current_popup();
    }
    if !status.recent_sides.is_empty() {
        ui.separator();
        for entry in &status.recent_sides {
            if ui.menu_item(entry) {
                actions.push(GuiShellAction::SketchPolygon(
                    GuiSketchPolygonAction::SelectRecentSides(entry.clone()),
                ));
                ui.close_current_popup();
            }
        }
    }
}

fn range_dialog(ui: &Ui, message: Option<&str>, actions: &mut Vec<GuiShellAction>) {
    if message.is_some() {
        ui.open_popup(RANGE_POPUP);
    }
    let Some(_popup) = ui.begin_modal_popup(RANGE_POPUP) else {
        return;
    };
    let Some(text) = message else {
        ui.close_current_popup();
        return;
    };
    ui.text(text);
    ui.spacing();
    if crate::widget_abi::button(ui, "OK", [76.0, 24.0])
        || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
        || ui.is_key_pressed_no_repeat(imgui::Key::Enter)
    {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchPolygon(
            GuiSketchPolygonAction::DismissRangeWarning,
        ));
    }
}

fn failure_dialog(ui: &Ui, message: Option<&str>, actions: &mut Vec<GuiShellAction>) {
    if message.is_some() {
        ui.open_popup(FAILURE_POPUP);
    }
    let Some(_popup) = ui.begin_modal_popup(FAILURE_POPUP) else {
        return;
    };
    let Some(text) = message else {
        ui.close_current_popup();
        return;
    };
    ui.text(text);
    ui.spacing();
    if crate::widget_abi::button(ui, "Cancel", [76.0, 24.0])
        || ui.is_key_pressed_no_repeat(imgui::Key::Escape)
    {
        ui.close_current_popup();
        actions.push(GuiShellAction::SketchPolygon(
            GuiSketchPolygonAction::CancelCreationFailure,
        ));
    }
}

fn size_context_menu(
    ui: &Ui,
    status: &GuiSketchPolygonStatus,
    actions: &mut Vec<GuiShellAction>,
    last_size_token: &std::cell::Cell<u64>,
) {
    if status.has_center
        && status.size_context_token != 0
        && status.size_context_token != last_size_token.get()
    {
        last_size_token.set(status.size_context_token);
        ui.open_popup(SIZE_MENU);
    }
    let Some(_popup) = ui.begin_popup(SIZE_MENU) else {
        return;
    };
    if ui.menu_item("Restart") {
        actions.push(GuiShellAction::SketchPolygon(
            GuiSketchPolygonAction::Restart,
        ));
        ui.close_current_popup();
    }
    if let Some(_snaps) = ui.begin_menu("Point Snaps")
        && ui
            .menu_item_config("Autoproject")
            .selected(status.autoproject)
            .build()
    {
        actions.push(GuiShellAction::SketchPolygon(
            GuiSketchPolygonAction::ToggleAutoproject,
        ));
        ui.close_current_popup();
    }
    ui.separator();
    if ui.menu_item("Cancel") {
        actions.push(GuiShellAction::SketchPolygon(
            GuiSketchPolygonAction::Cancel,
        ));
        ui.close_current_popup();
    }
}
