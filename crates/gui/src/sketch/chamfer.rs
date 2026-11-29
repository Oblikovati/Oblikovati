// SPDX-License-Identifier: GPL-2.0-only
//! Modeless 2D Sketch Chamfer dialog, distance dropdown, range warning, and point chooser cue.
use crate::dockable_window::DockableWindow;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{InputTextFlags, StyleColor, Ui};

const TITLE: &str = "2D Chamfer";
const WARNING_POPUP: &str = "Chamfer Warning";
const DIST_MENU: &str = "##chamfer-dist-dropdown";
const INVALID_TEXT: [f32; 4] = [0.95, 0.25, 0.25, 1.0];
const ACTIVE_BG: [f32; 4] = [0.22, 0.50, 0.78, 1.0];

/// Active 2D Sketch Chamfer creation method.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum GuiSketchChamferMethod {
    #[default]
    EqualDistance,
    TwoDistances,
    DistanceAndAngle,
}

/// Snapshot of the open 2D Sketch Chamfer dialog rendered by the GUI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSketchChamferStatus {
    pub method: GuiSketchChamferMethod,
    pub distance: String,
    pub distance_invalid: bool,
    pub distance1: String,
    pub distance1_invalid: bool,
    pub distance2: String,
    pub distance2_invalid: bool,
    pub angle: String,
    pub angle_invalid: bool,
    pub create_dimensions: bool,
    pub equal_distance_link: bool,
    pub recent_distances: Vec<String>,
    pub warning: Option<String>,
    pub focus_distance_select_all: bool,
    pub point_chooser_open: bool,
}

/// Actions emitted by the 2D Sketch Chamfer dialog.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiSketchChamferAction {
    SetMethod(GuiSketchChamferMethod),
    SetDistance(String),
    SetDistance1(String),
    SetDistance2(String),
    SetAngle(String),
    SetCreateDimensions(bool),
    SetEqualDistanceLink(bool),
    SelectRecentDistance(String),
    DismissWarning,
    ClearFocusSelectAll,
    DismissPointChooser,
    Ok,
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
    let Some(status) = state.sketch_chamfer.as_ref() else {
        warning_dialog(ui, None, actions);
        return;
    };
    crate::external_dock_window::ExternalDockWindow::fit_dockable(
        ui,
        TITLE,
        [280.0, 148.0],
        [340.0, 232.0],
    );
    let mut open = true;
    crate::external_dock_window::ExternalDockWindow::dockable_window(ui, TITLE, &mut open).build(
        || {
            draw_methods(ui, status, actions);
            ui.separator();
            draw_options(ui, status, actions);
            ui.separator();
            draw_fields(ui, status, parameters, actions);
            ui.spacing();
            if crate::widget_abi::button(ui, "OK", [76.0, 24.0]) {
                actions.push(GuiShellAction::SketchChamfer(GuiSketchChamferAction::Ok));
            }
        },
    );
    warning_dialog(ui, status.warning.as_deref(), actions);
    if status.point_chooser_open {
        draw_point_chooser(ui);
    }
    if !open {
        actions.push(GuiShellAction::SketchChamfer(
            GuiSketchChamferAction::Cancel,
        ));
    }
}

fn draw_methods(ui: &Ui, status: &GuiSketchChamferStatus, actions: &mut Vec<GuiShellAction>) {
    let methods = [
        (GuiSketchChamferMethod::EqualDistance, "Equal Distance"),
        (GuiSketchChamferMethod::TwoDistances, "Two Distances"),
        (GuiSketchChamferMethod::DistanceAndAngle, "Distance & Angle"),
    ];
    for (idx, (method, label)) in methods.into_iter().enumerate() {
        if idx > 0 {
            ui.same_line();
        }
        let active = status.method == method;
        let _color = active.then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BG));
        if crate::widget_abi::button(ui, label, [0.0, 22.0]) && !active {
            actions.push(GuiShellAction::SketchChamfer(
                GuiSketchChamferAction::SetMethod(method),
            ));
        }
    }
}

fn draw_options(ui: &Ui, status: &GuiSketchChamferStatus, actions: &mut Vec<GuiShellAction>) {
    let _dim_color = status
        .create_dimensions
        .then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BG));
    if crate::widget_abi::button(ui, "Dimensions", [108.0, 22.0]) {
        actions.push(GuiShellAction::SketchChamfer(
            GuiSketchChamferAction::SetCreateDimensions(!status.create_dimensions),
        ));
    }
    drop(_dim_color);
    ui.same_line();
    let _link_color = status
        .equal_distance_link
        .then(|| ui.push_style_color(StyleColor::Button, ACTIVE_BG));
    if crate::widget_abi::button(ui, "Equal", [84.0, 22.0]) {
        actions.push(GuiShellAction::SketchChamfer(
            GuiSketchChamferAction::SetEqualDistanceLink(!status.equal_distance_link),
        ));
    }
}

fn draw_fields(
    ui: &Ui,
    status: &GuiSketchChamferStatus,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) {
    match status.method {
        GuiSketchChamferMethod::EqualDistance => {
            draw_distance_with_menu(ui, status, parameters, actions);
        }
        GuiSketchChamferMethod::TwoDistances => {
            if let Some(next) = draw_scalar_input(
                ui,
                "Distance1",
                "##chamfer-d1",
                &status.distance1,
                status.distance1_invalid,
                false,
            ) {
                actions.push(GuiShellAction::SketchChamfer(
                    GuiSketchChamferAction::SetDistance1(next),
                ));
            }
            if let Some(next) = draw_scalar_input(
                ui,
                "Distance2",
                "##chamfer-d2",
                &status.distance2,
                status.distance2_invalid,
                false,
            ) {
                actions.push(GuiShellAction::SketchChamfer(
                    GuiSketchChamferAction::SetDistance2(next),
                ));
            }
        }
        GuiSketchChamferMethod::DistanceAndAngle => {
            draw_distance_with_menu(ui, status, parameters, actions);
            if let Some(next) = draw_scalar_input(
                ui,
                "Angle",
                "##chamfer-angle",
                &status.angle,
                status.angle_invalid,
                false,
            ) {
                actions.push(GuiShellAction::SketchChamfer(
                    GuiSketchChamferAction::SetAngle(next),
                ));
            }
        }
    }
}

fn draw_distance_with_menu(
    ui: &Ui,
    status: &GuiSketchChamferStatus,
    parameters: &mut crate::parameters::GuiParameterEditor,
    actions: &mut Vec<GuiShellAction>,
) {
    let (changed, active) = draw_scalar_input_with_active(
        ui,
        "Distance",
        "##chamfer-distance",
        &status.distance,
        status.distance_invalid,
        status.focus_distance_select_all && status.warning.is_none(),
    );
    if status.focus_distance_select_all && active {
        actions.push(GuiShellAction::SketchChamfer(
            GuiSketchChamferAction::ClearFocusSelectAll,
        ));
    }
    if let Some(next) = changed {
        actions.push(GuiShellAction::SketchChamfer(
            GuiSketchChamferAction::SetDistance(next),
        ));
    }
    ui.same_line();
    if crate::widget_abi::button(ui, "v##chamfer-dist-menu", [24.0, 22.0]) {
        ui.open_popup(DIST_MENU);
    }
    if let Some(_popup) = ui.begin_popup(DIST_MENU) {
        if ui.menu_item("Parameters") {
            parameters.set_open(true);
            ui.close_current_popup();
        }
        if !status.recent_distances.is_empty() {
            ui.separator();
            for entry in &status.recent_distances {
                if ui.menu_item(entry) {
                    actions.push(GuiShellAction::SketchChamfer(
                        GuiSketchChamferAction::SelectRecentDistance(entry.clone()),
                    ));
                    ui.close_current_popup();
                }
            }
        }
    }
}

fn draw_scalar_input(
    ui: &Ui,
    label: &str,
    id: &str,
    value: &str,
    invalid: bool,
    select_all: bool,
) -> Option<String> {
    draw_scalar_input_with_active(ui, label, id, value, invalid, select_all).0
}

fn draw_scalar_input_with_active(
    ui: &Ui,
    label: &str,
    id: &str,
    value: &str,
    invalid: bool,
    select_all: bool,
) -> (Option<String>, bool) {
    ui.text(label);
    ui.same_line_with_pos(86.0);
    let _text_color = invalid.then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT));
    let _width = ui.push_item_width(150.0);
    let mut draft = value.to_string();
    let flags = if select_all {
        ui.set_keyboard_focus_here();
        InputTextFlags::AUTO_SELECT_ALL
    } else {
        InputTextFlags::empty()
    };
    let changed = ui.input_text(id, &mut draft).flags(flags).build();
    (changed.then_some(draft), ui.is_item_active())
}

fn warning_dialog(ui: &Ui, message: Option<&str>, actions: &mut Vec<GuiShellAction>) {
    if message.is_some() {
        ui.open_popup(WARNING_POPUP);
    }
    let Some(_popup) = ui.begin_modal_popup(WARNING_POPUP) else {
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
        actions.push(GuiShellAction::SketchChamfer(
            GuiSketchChamferAction::DismissWarning,
        ));
    }
}

fn draw_point_chooser(ui: &Ui) {
    let origin = [420.0, 220.0];
    let size = [120.0, 46.0];
    let list = ui.get_foreground_draw_list();
    list.add_rect(
        origin,
        [origin[0] + size[0], origin[1] + size[1]],
        ui.style_color(StyleColor::PopupBg),
    )
    .filled(true)
    .build();
    list.add_text(
        [origin[0] + 8.0, origin[1] + 6.0],
        ui.style_color(StyleColor::Text),
        "1. Point",
    );
    list.add_text(
        [origin[0] + 8.0, origin[1] + 24.0],
        ui.style_color(StyleColor::Text),
        "2. Line",
    );
}
