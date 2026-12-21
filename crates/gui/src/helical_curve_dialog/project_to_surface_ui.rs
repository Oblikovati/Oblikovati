// SPDX-License-Identifier: GPL-2.0-only
//! Compact floating `Project Curve to Surface` dialog for 3D Sketch curve projection.
use super::line_types::{
    GuiSpatialLineState, GuiSpatialProjectOutputMode, GuiSpatialProjectPickMode,
};
use super::types::GuiSpatialSketchAction;
use crate::{GuiShellAction, application::document_creation::workspaces::WorkspaceArea};
use imgui::{StyleColor, Ui, WindowFlags};

pub(crate) const PROJECT_TO_SURFACE_WINDOW: &str = "Project Curve to Surface";
const ACTIVE_BLUE: [f32; 4] = [0.18, 0.48, 0.90, 1.0];

pub(crate) fn draw_project_to_surface_dialog(
    ui: &Ui,
    line: &GuiSpatialLineState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    let pts = &line.project_to_surface;
    if !pts.active {
        return;
    }
    let pos = [area.left + 210.0, area.top + 84.0];
    crate::widget_abi::window_position(ui, pos, imgui::Condition::FirstUseEver);
    let flags =
        WindowFlags::ALWAYS_AUTO_RESIZE | WindowFlags::NO_SAVED_SETTINGS | WindowFlags::NO_COLLAPSE;
    let mut open = true;
    ui.window(PROJECT_TO_SURFACE_WINDOW)
        .opened(&mut open)
        .flags(flags)
        .build(|| {
            crate::accessibility::record_dialog(ui, PROJECT_TO_SURFACE_WINDOW);
            draw_selector_button(
                ui,
                "Faces##pts-faces",
                pts.pick_mode == GuiSpatialProjectPickMode::Faces,
                [112., 24.],
                || {
                    actions.push(GuiShellAction::SpatialSketch(
                        GuiSpatialSketchAction::SetProjectToSurfacePickMode(
                            GuiSpatialProjectPickMode::Faces,
                        ),
                    ));
                },
            );
            draw_selector_button(
                ui,
                "Curves##pts-curves",
                pts.pick_mode == GuiSpatialProjectPickMode::Curves,
                [112., 24.],
                || {
                    actions.push(GuiShellAction::SpatialSketch(
                        GuiSpatialSketchAction::SetProjectToSurfacePickMode(
                            GuiSpatialProjectPickMode::Curves,
                        ),
                    ));
                },
            );

            ui.separator();
            ui.text("Output");
            draw_output_choice(
                ui,
                "1##pts-out-0",
                pts.output_mode == GuiSpatialProjectOutputMode::AlongVector,
                GuiSpatialProjectOutputMode::AlongVector,
                actions,
            );
            ui.same_line();
            draw_output_choice(
                ui,
                "2##pts-out-1",
                pts.output_mode == GuiSpatialProjectOutputMode::ClosestPoint,
                GuiSpatialProjectOutputMode::ClosestPoint,
                actions,
            );
            ui.same_line();
            draw_output_choice(
                ui,
                "3##pts-out-2",
                pts.output_mode == GuiSpatialProjectOutputMode::WrapToSurface,
                GuiSpatialProjectOutputMode::WrapToSurface,
                actions,
            );

            let _dir_disabled = ui.begin_disabled(!pts.direction_enabled);
            draw_selector_button(
                ui,
                "Direction##pts-direction",
                pts.direction_enabled && pts.pick_mode == GuiSpatialProjectPickMode::Direction,
                [112., 24.],
                || {
                    actions.push(GuiShellAction::SpatialSketch(
                        GuiSpatialSketchAction::SetProjectToSurfacePickMode(
                            GuiSpatialProjectPickMode::Direction,
                        ),
                    ));
                },
            );
            drop(_dir_disabled);

            ui.separator();
            let _ = crate::widget_abi::button(ui, "?##pts-help", [24., 24.]);
            ui.same_line();
            let _ok_disabled = ui.begin_disabled(!pts.can_ok);
            if crate::widget_abi::button(ui, "OK##pts-ok", [56., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::AcceptProjectToSurface,
                ));
            }
            drop(_ok_disabled);
            ui.same_line();
            if crate::widget_abi::button(ui, "Cancel##pts-cancel", [60., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::CancelProjectToSurface,
                ));
            }
            ui.same_line();
            let _apply_disabled = ui.begin_disabled(!pts.can_apply);
            if crate::widget_abi::button(ui, "Apply##pts-apply", [56., 24.]) {
                actions.push(GuiShellAction::SpatialSketch(
                    GuiSpatialSketchAction::ApplyProjectToSurface,
                ));
            }
            drop(_apply_disabled);
        });
    if !open {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::CancelProjectToSurface,
        ));
    }
}

fn draw_selector_button(
    ui: &Ui,
    label: &str,
    active: bool,
    size: [f32; 2],
    on_click: impl FnOnce(),
) {
    let _color =
        active.then(|| crate::widget_abi::push_style_color(ui, StyleColor::Button, ACTIVE_BLUE));
    if crate::widget_abi::button(ui, label, size) {
        on_click();
    }
    drop(_color);
}

fn draw_output_choice(
    ui: &Ui,
    label: &str,
    selected: bool,
    mode: GuiSpatialProjectOutputMode,
    actions: &mut Vec<GuiShellAction>,
) {
    let _color =
        selected.then(|| crate::widget_abi::push_style_color(ui, StyleColor::Button, ACTIVE_BLUE));
    if crate::widget_abi::button(ui, label, [30., 26.]) {
        actions.push(GuiShellAction::SpatialSketch(
            GuiSpatialSketchAction::SetProjectToSurfaceOutputMode(mode),
        ));
    }
    drop(_color);
}
