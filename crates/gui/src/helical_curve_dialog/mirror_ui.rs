// SPDX-License-Identifier: GPL-2.0-only
//! Compact floating Mirror palette for 3D Sketch curve mirroring.
use super::line_types::{GuiSpatialLineState, GuiSpatialMirrorPickMode};
use super::types::GuiSpatialSketchAction;
use crate::{GuiShellAction, application::document_creation::workspaces::WorkspaceArea};
use imgui::{StyleColor, Ui, WindowFlags};

const MIRROR_PALETTE_WINDOW: &str = "Mirror";

pub(crate) fn draw_mirror_palette(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    if !line.mirror.active {
        return;
    }
    let pos = [area.left + 210.0, area.top + 84.0];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::FirstUseEver);
    let flags =
        WindowFlags::ALWAYS_AUTO_RESIZE | WindowFlags::NO_SAVED_SETTINGS | WindowFlags::NO_COLLAPSE;
    let mut open = true;
    ui.window(MIRROR_PALETTE_WINDOW)
        .opened(&mut open)
        .flags(flags)
        .build(|| {
            crate::accessibility::record_dialog(ui, MIRROR_PALETTE_WINDOW);
            let select_active = line.mirror.pick_mode == GuiSpatialMirrorPickMode::Select;
            let _sel_color = select_active.then(|| {
                let active = ui.style_color(StyleColor::ButtonActive);
                crate::widget_abi::push_style_color(ui, StyleColor::Button, active)
            });
            if crate::widget_abi::button(ui, "Select##spatial-mirror-select", [96., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::SetMirrorPickMode(GuiSpatialMirrorPickMode::Select),
                ));
            }
            drop(_sel_color);

            let plane_active = line.mirror.pick_mode == GuiSpatialMirrorPickMode::MirrorPlane;
            let _plane_color = plane_active.then(|| {
                let active = ui.style_color(StyleColor::ButtonActive);
                crate::widget_abi::push_style_color(ui, StyleColor::Button, active)
            });
            if crate::widget_abi::button(ui, "Mirror Plane##spatial-mirror-plane", [96., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::SetMirrorPickMode(
                        GuiSpatialMirrorPickMode::MirrorPlane,
                    ),
                ));
            }
            drop(_plane_color);

            ui.separator();

            let _apply_disabled = ui.begin_disabled(!line.mirror.can_apply);
            if crate::widget_abi::button(ui, "Apply##spatial-mirror-apply", [64., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ApplyMirror,
                ));
            }
            drop(_apply_disabled);
            ui.same_line();
            if crate::widget_abi::button(ui, "Done##spatial-mirror-done", [64., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::CloseMirror,
                ));
            }
            ui.same_line();
            let _ = crate::widget_abi::button(ui, "?##spatial-mirror-help", [24., 24.]);
        });
    if !open {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::CloseMirror,
        ));
    }
}
