// SPDX-License-Identifier: GPL-2.0-only
//! Compact non-intrusive Viewport Display Overlay Bar for 1-click surfacing display toggles
//! (`[Isoparms]`, `[CVs]`, `[Hulls]`, `[Zebra]`, `[Symmetry]`) and active `Deg U×V | Spans U×V`
//! HUD readout (#4248, #4255, #4260).

use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::{
    GuiAdvancedSurfacingAction, GuiAuthoringContext, GuiCommandState, GuiDiagnosticShaderMode,
    GuiShellAction,
};
use imgui::{Condition, StyleColor, Ui, WindowFlags};

const BAR_HEIGHT: f32 = 30.0;
const BAR_MARGIN: f32 = 10.0;

/// Format the active `Deg U×V | Spans U×V` HUD readout shown in the viewport display overlay bar.
pub fn viewport_display_bar_summary(state: &GuiCommandState) -> String {
    match state.advanced_surfacing.active_surface_info.as_ref() {
        Some(info) => format!(
            "Deg {}x{} | Spans {}x{}",
            info.u_degree, info.v_degree, info.u_spans, info.v_spans
        ),
        None => "Deg -- | Spans --".to_string(),
    }
}

/// Draw the compact non-modal Viewport Display Overlay Bar inside the Part viewport chrome.
pub(crate) fn draw_viewport_display_bar(
    ui: &Ui,
    state: &GuiCommandState,
    area: WorkspaceArea,
    actions: &mut Vec<GuiShellAction>,
) {
    if state.document.is_none()
        || state.document_type != Some(oblikovati_api::types::DOCUMENT_PART)
        || state.authoring == GuiAuthoringContext::Sketch
    {
        return;
    }
    let width = (area.right - area.left - BAR_MARGIN * 2.0).max(0.0);
    if width < 220.0 || (area.bottom - area.top) < BAR_HEIGHT + BAR_MARGIN * 2.0 {
        return;
    }
    let pos = [
        area.left + BAR_MARGIN,
        (area.bottom - BAR_HEIGHT - BAR_MARGIN).max(area.top + BAR_MARGIN),
    ];
    let surf = &state.advanced_surfacing;
    let zebra_active = surf.active_diagnostic_shader == Some(GuiDiagnosticShaderMode::Zebra);
    let flags = WindowFlags::NO_TITLE_BAR
        | WindowFlags::NO_RESIZE
        | WindowFlags::NO_MOVE
        | WindowFlags::NO_SCROLLBAR
        | WindowFlags::NO_SAVED_SETTINGS
        | WindowFlags::NO_FOCUS_ON_APPEARING
        | WindowFlags::NO_DOCKING
        | WindowFlags::ALWAYS_AUTO_RESIZE;
    let _bg = ui.push_style_color(StyleColor::WindowBg, [0.11, 0.13, 0.16, 0.84]);
    ui.window("##surfacing-viewport-display-bar")
        .position(pos, Condition::Always)
        .flags(flags)
        .build(|| {
            toggle_chip(
                ui,
                "Isoparms",
                surf.show_isoparms,
                GuiAdvancedSurfacingAction::ToggleIsoparmDisplay,
                actions,
            );
            ui.same_line();
            toggle_chip(
                ui,
                "CVs",
                surf.show_cvs,
                GuiAdvancedSurfacingAction::ToggleCvDisplay,
                actions,
            );
            ui.same_line();
            toggle_chip(
                ui,
                "Hulls",
                surf.show_hulls,
                GuiAdvancedSurfacingAction::ToggleHullDisplay,
                actions,
            );
            ui.same_line();
            toggle_chip(
                ui,
                "Zebra",
                zebra_active,
                GuiAdvancedSurfacingAction::SetDiagnosticShader(if zebra_active {
                    None
                } else {
                    Some(GuiDiagnosticShaderMode::Zebra)
                }),
                actions,
            );
            ui.same_line();
            toggle_chip(
                ui,
                "Comb",
                surf.show_curvature_comb,
                GuiAdvancedSurfacingAction::ToggleCurvatureComb,
                actions,
            );
            ui.same_line();
            toggle_chip(
                ui,
                "Symmetry",
                surf.symmetry_active,
                GuiAdvancedSurfacingAction::ToggleSymmetry,
                actions,
            );
            ui.same_line();
            toggle_chip(
                ui,
                "Panel",
                surf.control_panel_open,
                GuiAdvancedSurfacingAction::ToggleSurfacingControlPanel,
                actions,
            );
            ui.same_line();
            ui.text_disabled(viewport_display_bar_summary(state));
        });
}

fn toggle_chip(
    ui: &Ui,
    label: &str,
    active: bool,
    action: GuiAdvancedSurfacingAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let lit = active.then(|| {
        ui.push_style_color(
            StyleColor::Button,
            ui.style_color(StyleColor::ButtonActive),
        )
    });
    let btn_label = format!("[{label}]##vp-bar-{label}");
    if ui.small_button(&btn_label) {
        actions.push(GuiShellAction::AdvancedSurfacing(action));
    }
    drop(lit);
}
