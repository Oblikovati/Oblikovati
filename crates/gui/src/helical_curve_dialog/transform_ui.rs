// SPDX-License-Identifier: GPL-2.0-only
//! In-canvas toolbar and inline HUD for 3D Sketch `3D Transform`.
use super::line_types::GuiSpatialLineState;
use super::transform_types::{
    GuiSpatialTransformInlineInput, GuiSpatialTransformMode, GuiSpatialTransformPickMode,
    GuiSpatialTransformSpace,
};
use super::types::GuiSpatialSketchAction;
use crate::{GuiShellAction, application::document_creation::workspaces::WorkspaceArea};
use imgui::{StyleColor, Ui, WindowFlags};

const TRANSFORM_TOOLBAR_WINDOW: &str = "3D Transform";
const TRANSFORM_INLINE_WINDOW: &str = "##spatial-transform-inline";
const MODE_POPUP: &str = "##spatial-transform-mode-popup";
const SPACE_POPUP: &str = "##spatial-transform-space-popup";

pub(crate) fn draw_transform_toolbar(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let tr = &line.transform;
    if !tr.active {
        return;
    }
    let pos = [area.left + 210.0, area.top + 54.0];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::FirstUseEver);
    let flags = WindowFlags::NO_TITLE_BAR
        | WindowFlags::ALWAYS_AUTO_RESIZE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_COLLAPSE;
    ui.window(TRANSFORM_TOOLBAR_WINDOW).flags(flags).build(|| {
        crate::accessibility::record_dialog(ui, TRANSFORM_TOOLBAR_WINDOW);
        ui.text("Mode");
        ui.same_line();
        let mode_btn = format!("{}##spatial-transform-mode", tr.mode.label());
        if crate::widget_abi::button(ui, &mode_btn, [88.0, 24.0]) {
            ui.open_popup(MODE_POPUP);
        }
        if let Some(_popup) = ui.begin_popup(MODE_POPUP) {
            for mode in GuiSpatialTransformMode::ALL {
                if crate::accessibility::menu_item_selected(ui, mode.label(), tr.mode == mode) {
                    actions.push(GuiShellAction::SpatialSketch(
                        GuiSpatialSketchAction::SetTransformMode(mode),
                    ));
                }
            }
        }

        ui.same_line();
        ui.text("Space");
        ui.same_line();
        let space_btn = format!("{}##spatial-transform-space", tr.space.label());
        if crate::widget_abi::button(ui, &space_btn, [68.0, 24.0]) {
            ui.open_popup(SPACE_POPUP);
        }
        if let Some(_popup) = ui.begin_popup(SPACE_POPUP) {
            for space in GuiSpatialTransformSpace::ALL {
                if crate::accessibility::menu_item_selected(ui, space.label(), tr.space == space) {
                    actions.push(GuiShellAction::SpatialSketch(
                        GuiSpatialSketchAction::SetTransformSpace(space),
                    ));
                }
            }
        }

        ui.same_line();
        let _dis = ui.begin_disabled(!tr.has_selection);
        let locate_active = tr.pick_mode == GuiSpatialTransformPickMode::Locate;
        let _loc_color = locate_active.then(|| {
            let active = ui.style_color(StyleColor::ButtonActive);
            crate::widget_abi::push_style_color(ui, StyleColor::Button, active)
        });
        if crate::widget_abi::button(ui, "Locate##spatial-transform-locate", [62.0, 24.0]) {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::StartTransformLocate,
            ));
        }
        drop(_loc_color);

        ui.same_line();
        let orient_active = tr.pick_mode == GuiSpatialTransformPickMode::Orient;
        let _ori_color = orient_active.then(|| {
            let active = ui.style_color(StyleColor::ButtonActive);
            crate::widget_abi::push_style_color(ui, StyleColor::Button, active)
        });
        if crate::widget_abi::button(ui, "Orient##spatial-transform-orient", [62.0, 24.0]) {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::StartTransformOrient,
            ));
        }
        drop(_ori_color);
        drop(_dis);

        ui.same_line();
        let _red_btn =
            crate::widget_abi::push_style_color(ui, StyleColor::Button, [0.78, 0.18, 0.18, 1.0]);
        let _red_hov = crate::widget_abi::push_style_color(
            ui,
            StyleColor::ButtonHovered,
            [0.90, 0.24, 0.24, 1.0],
        );
        if crate::widget_abi::button(ui, "X##spatial-transform-cancel", [26.0, 24.0]) {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::CancelTransform,
            ));
        }
    });

    if tr.drag_tooltip.is_some() || tr.inline_input != GuiSpatialTransformInlineInput::None {
        draw_transform_inline_hud(ui, tr, area);
    }
}

fn draw_transform_inline_hud(
    ui: &Ui,
    tr: &super::transform_types::GuiSpatialTransformState,
    area: WorkspaceArea,
) {
    let pos = [
        (area.left + 120.0)
            .max(tr.inline_pixel[0] as f32 + 18.0)
            .min((area.right - 220.0).max(area.left + 20.0)),
        (area.top + 96.0)
            .max(tr.inline_pixel[1] as f32 + 14.0)
            .min((area.bottom - 90.0).max(area.top + 20.0)),
    ];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::Always);
    let flags = WindowFlags::NO_DECORATION
        | WindowFlags::ALWAYS_AUTO_RESIZE
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_NAV
        | WindowFlags::NO_INPUTS;
    ui.window(TRANSFORM_INLINE_WINDOW).flags(flags).build(|| {
        if let Some(tip) = &tr.drag_tooltip {
            record_static_text(ui, tip);
        }
        match &tr.inline_input {
            GuiSpatialTransformInlineInput::None => {}
            GuiSpatialTransformInlineInput::SingleX { value } => {
                record_static_text(ui, &format!("X {value}"));
            }
            GuiSpatialTransformInlineInput::RotationY { value } => {
                record_static_text(ui, &format!("Y {value}"));
            }
            GuiSpatialTransformInlineInput::PlaneXY { x, y } => {
                record_static_text(ui, &format!("X {x}"));
                ui.same_line();
                record_static_text(ui, &format!("Y {y}"));
            }
        }
    });
}

fn record_static_text(ui: &Ui, text: &str) {
    ui.text(text);
    crate::accessibility::record_last_item(ui, crate::GuiAccessibleRole::StaticText, text, true);
}
