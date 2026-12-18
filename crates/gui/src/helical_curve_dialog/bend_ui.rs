// SPDX-License-Identifier: GPL-2.0-only
//! Compact floating Bend palette for 3D Sketch corner filleting.
use super::line_types::GuiSpatialLineState;
use super::types::GuiSpatialSketchAction;
use crate::{GuiShellAction, application::document_creation::workspaces::WorkspaceArea};
use imgui::{StyleColor, Ui, WindowFlags};

const BEND_PALETTE_WINDOW: &str = "Bend";

pub(crate) fn draw_bend_palette(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    if !line.bend_active {
        return;
    }
    let pos = [area.left + 210.0, area.top + 84.0];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::FirstUseEver);
    let flags =
        WindowFlags::ALWAYS_AUTO_RESIZE | WindowFlags::NO_SAVED_SETTINGS | WindowFlags::NO_COLLAPSE;
    let mut open = true;
    ui.window(BEND_PALETTE_WINDOW)
        .opened(&mut open)
        .flags(flags)
        .build(|| {
            crate::accessibility::record_dialog(ui, BEND_PALETTE_WINDOW);
            let mut buf = line.bend_radius_text.clone();
            ui.set_next_item_width(104.0);
            if ui.input_text("##bend-radius", &mut buf).build() {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::SetBendRadiusText(buf),
                ));
            }
            crate::accessibility::record_input(ui, "Bend Radius", true);
            ui.same_line();
            let _eq_color = line.bend_equal.then(|| {
                let active = ui.style_color(StyleColor::ButtonActive);
                crate::widget_abi::push_style_color(ui, StyleColor::Button, active)
            });
            if crate::widget_abi::button(ui, "=##bend-equal", [26., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ToggleBendEqual(!line.bend_equal),
                ));
            }
            if ui.is_item_hovered() {
                ui.tooltip_text(
                    "Equal constrains radii of successively placed bends of the same radius.",
                );
            }
            drop(_eq_color);
            ui.same_line();
            if crate::widget_abi::button(ui, "X##bend-close", [24., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::CloseBend,
                ));
            }
        });
    if !open {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::CloseBend,
        ));
    }
}
