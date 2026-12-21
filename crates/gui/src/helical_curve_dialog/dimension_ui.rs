// SPDX-License-Identifier: GPL-2.0-only
//! Compact inline editor and viewport dimension labels for 3D Sketch Dimension.
use super::line_types::GuiSpatialLineState;
use super::types::GuiSpatialSketchAction;
use crate::{GuiShellAction, application::document_creation::workspaces::WorkspaceArea};
use imgui::{Key, MouseButton, StyleColor, Ui, WindowFlags};

const DIMENSION_LABELS_WINDOW: &str = "##spatial-dimension-labels";
const LABEL_GREEN: [f32; 4] = [0.18, 0.86, 0.28, 1.0];
const LABEL_SELECTED_BLUE: [f32; 4] = [0.20, 0.55, 1.0, 1.0];
const CHECK_GREEN: [f32; 4] = [0.16, 0.68, 0.24, 1.0];
const CHECK_GREEN_HOVER: [f32; 4] = [0.22, 0.78, 0.30, 1.0];
const CHECK_GREEN_ACTIVE: [f32; 4] = [0.12, 0.56, 0.20, 1.0];
const WHITE_TEXT: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

pub(crate) fn draw_dimension_overlays(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    draw_dimension_labels(ui, line, area, actions);
    draw_dimension_editor(ui, line, area, actions);
}

fn draw_dimension_labels(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    if line.dimension.annotations.is_empty() {
        return;
    }
    let width = (area.right - area.left).max(120.0);
    let height = (area.bottom - area.top).max(120.0);
    crate::widget_abi::window_position(ui, [area.left, area.top], imgui::Condition::Always);
    let flags = WindowFlags::NO_DECORATION
        | WindowFlags::NO_BACKGROUND
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_RESIZE
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_NAV
        | WindowFlags::NO_INPUTS;
    let can_double_click = !line.dimension.editor.open
        && !ui.is_window_hovered_with_flags(crate::widget_abi::over_any_panel())
        && ui.is_mouse_double_clicked(MouseButton::Left);
    let mouse = ui.io().mouse_pos;
    ui.window(DIMENSION_LABELS_WINDOW)
        .size([width, height], imgui::Condition::Always)
        .flags(flags)
        .build(|| {
            for ann in &line.dimension.annotations {
                let x = (ann.screen_pixel[0] as f32)
                    .clamp(area.left + 12.0, (area.right - 72.0).max(area.left + 12.0));
                let y = (ann.screen_pixel[1] as f32)
                    .clamp(area.top + 12.0, (area.bottom - 28.0).max(area.top + 12.0));
                ui.set_cursor_screen_pos([x, y]);
                let color = if ann.selected {
                    LABEL_SELECTED_BLUE
                } else {
                    LABEL_GREEN
                };
                let _tint = crate::widget_abi::push_style_color(ui, StyleColor::Text, color);
                ui.text(&ann.label);
                crate::accessibility::record_last_item(
                    ui,
                    crate::GuiAccessibleRole::StaticText,
                    &ann.label,
                    true,
                );
                drop(_tint);
                if can_double_click {
                    let min = ui.item_rect_min();
                    let max = ui.item_rect_max();
                    let pad = 10.0_f32;
                    if mouse[0] >= min[0] - pad
                        && mouse[0] <= max[0] + pad
                        && mouse[1] >= min[1] - pad
                        && mouse[1] <= max[1] + pad
                    {
                        actions.push(GuiShellAction::SpatialSketch(
                            GuiSpatialSketchAction::OpenDimensionEditor(ann.id),
                        ));
                    }
                }
            }
        });
}

fn draw_dimension_editor(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let editor = &line.dimension.editor;
    if !editor.open {
        return;
    }
    let pos = [
        (editor.screen_pixel[0] as f32 + 14.0)
            .clamp(area.left + 24.0, (area.right - 260.0).max(area.left + 24.0)),
        (editor.screen_pixel[1] as f32 + 14.0)
            .clamp(area.top + 24.0, (area.bottom - 100.0).max(area.top + 24.0)),
    ];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::Appearing);
    let flags =
        WindowFlags::ALWAYS_AUTO_RESIZE | WindowFlags::NO_SAVED_SETTINGS | WindowFlags::NO_COLLAPSE;
    let title_buf = format!("{}###spatial-dimension-editor", editor.title);
    let title: &str = &title_buf;
    let mut open = true;
    let mut confirmed = false;
    let mut closed = false;
    ui.window(title).opened(&mut open).flags(flags).build(|| {
        crate::accessibility::record_dialog(ui, &editor.title);
        if ui.is_window_appearing() {
            ui.set_keyboard_focus_here();
        }
        let mut buf = editor.value_text.clone();
        ui.set_next_item_width(142.0);
        let entered = ui
            .input_text("##spatial-dim-value", &mut buf)
            .auto_select_all(true)
            .enter_returns_true(true)
            .build();
        crate::accessibility::record_input(ui, &editor.title, true);
        if buf != editor.value_text {
            actions.push(GuiShellAction::SpatialSketch(
                GuiSpatialSketchAction::SetDimensionEditorText(buf),
            ));
        }
        ui.same_line();
        let _bg = crate::widget_abi::push_style_color(ui, StyleColor::Button, CHECK_GREEN);
        let _hov =
            crate::widget_abi::push_style_color(ui, StyleColor::ButtonHovered, CHECK_GREEN_HOVER);
        let _act =
            crate::widget_abi::push_style_color(ui, StyleColor::ButtonActive, CHECK_GREEN_ACTIVE);
        let _txt = crate::widget_abi::push_style_color(ui, StyleColor::Text, WHITE_TEXT);
        let check_clicked = crate::widget_abi::button(ui, "OK##spatial-dim-confirm", [34., 24.]);
        drop(_txt);
        drop(_act);
        drop(_hov);
        drop(_bg);
        ui.same_line();
        let x_clicked = crate::widget_abi::button(ui, "X##spatial-dim-close", [24., 24.]);
        if entered || check_clicked {
            confirmed = true;
        } else if x_clicked || ui.is_key_pressed_no_repeat(Key::Escape) {
            closed = true;
        }
    });
    if confirmed {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::ConfirmDimensionEditor,
        ));
    } else if closed || !open {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::CloseDimensionEditor,
        ));
    }
}
