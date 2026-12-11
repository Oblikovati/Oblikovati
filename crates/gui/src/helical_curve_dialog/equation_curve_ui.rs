// SPDX-License-Identifier: GPL-2.0-only
//! Floating mini-toolbar and context menu for 3D Sketch `Equation Curve`.
use super::line_types::GuiSpatialLineState;
use super::types::GuiSpatialSketchAction;
use crate::declarative::view_models::GuiSpatialEquationCoordinateSystem as SpatialEquationCoordinateSystem;
use crate::{GuiShellAction, application::document_creation::workspaces::WorkspaceArea};
use imgui::{StyleColor, Ui, WindowFlags};
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId as SketchEntityId};

const EQUATION_TOOLBAR_WINDOW: &str = "Equation Curve";
const COORD_POPUP: &str = "##spatial-eq-coord-popup";
const OPTIONS_POPUP: &str = "##spatial-eq-options-popup";

/// Live UI state published by `DesktopOwner` for the 3D Sketch Equation Curve tool.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiSpatialEquationCurveState {
    pub active: bool,
    pub coordinate_system: SpatialEquationCoordinateSystem,
    pub expr_1: String,
    pub expr_2: String,
    pub expr_3: String,
    pub t_min_text: String,
    pub t_max_text: String,
    pub show_units_enabled: bool,
    pub can_accept: bool,
    pub preview_active: bool,
    pub field_focused: bool,
    pub pin_position: bool,
    pub auto_fade: bool,
    pub selected_curve: Option<(DocumentSketchId, SketchEntityId)>,
    pub selected_curve_construction: bool,
    pub selected_curve_curvature: bool,
}

impl Default for GuiSpatialEquationCurveState {
    fn default() -> Self {
        Self {
            active: false,
            coordinate_system: SpatialEquationCoordinateSystem::Cartesian,
            expr_1: "0".to_owned(),
            expr_2: "0".to_owned(),
            expr_3: "0".to_owned(),
            t_min_text: "0".to_owned(),
            t_max_text: "1".to_owned(),
            show_units_enabled: false,
            can_accept: false,
            preview_active: false,
            field_focused: false,
            pin_position: false,
            auto_fade: false,
            selected_curve: None,
            selected_curve_construction: false,
            selected_curve_curvature: false,
        }
    }
}

pub(crate) fn draw_equation_curve_toolbar(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let eq = &line.equation_curve;
    if !eq.active {
        return;
    }
    let pos = [area.left + 210.0, area.top + 54.0];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::FirstUseEver);
    let flags = WindowFlags::NO_TITLE_BAR
        | WindowFlags::ALWAYS_AUTO_RESIZE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_COLLAPSE;
    ui.window(EQUATION_TOOLBAR_WINDOW).flags(flags).build(|| {
        draw_header_row(ui, eq, actions);
        let any_focused = draw_equation_inputs(ui, eq, actions);
        if any_focused != eq.field_focused {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::SetEquationCurveFieldFocused(any_focused),
            ));
        }
        draw_footer_row(ui, eq, actions);
    });
}

fn draw_header_row(ui: &Ui, eq: &GuiSpatialEquationCurveState, actions: &mut Vec<GuiShellAction>) {
    let coord_btn = format!("{}##spatial-eq-coord", eq.coordinate_system.label());
    if crate::widget_abi::button(ui, &coord_btn, [96.0, 24.0]) {
        ui.open_popup(COORD_POPUP);
    }
    if let Some(_popup) = ui.begin_popup(COORD_POPUP) {
        for system in SpatialEquationCoordinateSystem::ALL {
            if ui
                .menu_item_config(system.label())
                .selected(eq.coordinate_system == system)
                .build()
            {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::SetEquationCurveCoordinateSystem(system),
                ));
            }
        }
    }
    ui.same_line();
    let mut show_units = false;
    let _dis = ui.begin_disabled(!eq.show_units_enabled);
    let _ = ui.checkbox("Show units##spatial-eq-show-units", &mut show_units);
    drop(_dis);
    ui.same_line();
    if crate::widget_abi::button(ui, "Options##spatial-eq-options", [64.0, 24.0]) {
        ui.open_popup(OPTIONS_POPUP);
    }
    if let Some(_popup) = ui.begin_popup(OPTIONS_POPUP) {
        if ui
            .menu_item_config("Pin Mini-toolbar Position")
            .selected(eq.pin_position)
            .build()
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleEquationCurvePin,
            ));
        }
        if ui
            .menu_item_config("Auto Fade")
            .selected(eq.auto_fade)
            .build()
        {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleEquationCurveAutoFade,
            ));
        }
    }
}

fn draw_equation_inputs(
    ui: &Ui,
    eq: &GuiSpatialEquationCurveState,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let labels = eq.coordinate_system.field_labels();
    let mut focused = false;
    let fields = [
        (0u8, labels[0], "##eq-expr-1", &eq.expr_1),
        (1u8, labels[1], "##eq-expr-2", &eq.expr_2),
        (2u8, labels[2], "##eq-expr-3", &eq.expr_3),
    ];
    for (index, label, id, value) in fields {
        ui.text(label);
        ui.same_line();
        let mut buf = value.clone();
        ui.set_next_item_width(110.0);
        if ui.input_text(id, &mut buf).build() {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::SetEquationCurveExpr { index, text: buf },
            ));
        }
        focused |= ui.is_item_active() || ui.is_item_focused();
    }
    ui.text("tmin");
    ui.same_line();
    let mut tmin_buf = eq.t_min_text.clone();
    ui.set_next_item_width(54.0);
    if ui.input_text("##eq-tmin", &mut tmin_buf).build() {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::SetEquationCurveRange {
                is_max: false,
                text: tmin_buf,
            },
        ));
    }
    focused |= ui.is_item_active() || ui.is_item_focused();
    ui.same_line();
    ui.text("tmax");
    ui.same_line();
    let mut tmax_buf = eq.t_max_text.clone();
    ui.set_next_item_width(54.0);
    if ui.input_text("##eq-tmax", &mut tmax_buf).build() {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::SetEquationCurveRange {
                is_max: true,
                text: tmax_buf,
            },
        ));
    }
    focused |= ui.is_item_active() || ui.is_item_focused();
    focused
}

fn draw_footer_row(ui: &Ui, eq: &GuiSpatialEquationCurveState, actions: &mut Vec<GuiShellAction>) {
    let _dis = ui.begin_disabled(!eq.can_accept);
    let _ok_btn =
        crate::widget_abi::push_style_color(ui, StyleColor::Button, [0.18, 0.56, 0.24, 1.0]);
    if crate::widget_abi::button(ui, "OK##spatial-eq-accept", [46.0, 24.0]) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::AcceptEquationCurve,
        ));
    }
    drop(_ok_btn);
    drop(_dis);
    ui.same_line();
    let _red_btn =
        crate::widget_abi::push_style_color(ui, StyleColor::Button, [0.78, 0.18, 0.18, 1.0]);
    let _red_hov =
        crate::widget_abi::push_style_color(ui, StyleColor::ButtonHovered, [0.90, 0.24, 0.24, 1.0]);
    if crate::widget_abi::button(ui, "X##spatial-eq-cancel", [28.0, 24.0]) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::CancelEquationCurve,
        ));
    }
}

/// Draw marking and context menu items when a 3D Equation Curve is selected.
pub(crate) fn draw_equation_curve_context_menu(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    if line.equation_curve.selected_curve.is_none() {
        return false;
    }
    if ui.menu_item("Edit Equation Curve") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::EditSelectedEquationCurve,
        ));
    }
    if ui
        .menu_item_config("Construction")
        .selected(line.equation_curve.selected_curve_construction)
        .build()
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleConstruction,
        ));
    }
    if ui.menu_item("Delete") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::DeleteSelectedEntity,
        ));
    }
    if ui
        .menu_item_config("Display Curvature")
        .selected(line.equation_curve.selected_curve_curvature)
        .build()
    {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ToggleSelectedEquationCurveCurvature,
        ));
    }
    draw_selected_line_menu(ui, line, actions);
    true
}

pub(super) fn draw_selected_line_menu(
    ui: &Ui,
    line: &GuiSpatialLineState,
    actions: &mut Vec<GuiShellAction>,
) {
    if line.selected_entity_fixed && ui.menu_item("Remove Fix Constraints") {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::RemoveFixFromSelected,
        ));
    }
    let items = [
        ("Copy", None),
        ("Edit 3D Sketch", None),
        (
            "Delete Constraints",
            Some(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::DeleteSelectedConstraints,
            )),
        ),
        (
            "Show All Constraints",
            Some(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::ToggleShowConstraints(true),
            )),
        ),
        (
            "Show Constraints",
            Some(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::StartShowConstraints,
            )),
        ),
        ("Properties", None),
        (
            "Measure",
            Some(GuiShellAction::Inspect(
                crate::GuiInspectAction::StartMeasure,
            )),
        ),
        ("Export Object", None),
        ("Find in Browser", None),
        ("Previous View", None),
        ("Home View", Some(GuiShellAction::Home)),
        ("Help Topics", None),
    ];
    for (label, action) in items {
        if ui.menu_item(label)
            && let Some(act) = action
        {
            actions.push(act);
        }
    }
}
