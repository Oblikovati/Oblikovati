// SPDX-License-Identifier: GPL-2.0-only
//! Dockable Surfacing Control Panel (M49 Section 5h, #4255/#4260/#4261).
//!
//! Exposes Alias-style viewport display controls:
//! - Isoparm Display toggle + U/V span count (`1..=16`, default `4`)
//! - Controls Display: CVs (`ToggleCvDisplay`), Hulls (`ToggleHullDisplay`)
//! - Active surface Degree / Spans readout
//! - Diagnostic Shading quick mode selector & parameters

use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{
    DiagnosticShaderParams, GuiAdvancedSurfacingAction, GuiCommandState, GuiDiagnosticShaderMode,
    GuiDiagnosticShaderPreset, GuiShellAction,
};
use imgui::{Condition, Ui};

const TITLE: &str = "Surfacing Control Panel";
/// Default top-Y anchor below the ribbon height so the Control Panel never overlaps the ribbon.
pub const CONTROL_PANEL_DEFAULT_TOP_Y: f32 = 156.0;
/// Default floating size large enough to display all 8 Diagnostic Shading presets without scrolling.
pub const CONTROL_PANEL_DEFAULT_SIZE: [f32; 2] = [330.0, 560.0];
const CONTROL_PANEL_RIGHT_MARGIN: f32 = 12.0;

/// Compute the right-aligned `[x, y]` anchor below the ribbon for `SurfacingControlPanel`.
pub fn control_panel_default_anchor(viewport_width: f32) -> [f32; 2] {
    let min_x = CONTROL_PANEL_DEFAULT_SIZE[0] + CONTROL_PANEL_RIGHT_MARGIN;
    let x = (viewport_width - CONTROL_PANEL_RIGHT_MARGIN).max(min_x);
    [x, CONTROL_PANEL_DEFAULT_TOP_Y]
}

/// Minimum configurable isoparm interior span count per patch.
pub const MIN_ISOPARM_DISPLAY_SPANS: u8 = 1;
/// Default configurable isoparm interior span count per patch.
pub const DEFAULT_ISOPARM_DISPLAY_SPANS: u8 = 4;
/// Maximum configurable isoparm interior span count per patch.
pub const MAX_ISOPARM_DISPLAY_SPANS: u8 = 16;

/// Clamp a requested isoparm span count into `[MIN_ISOPARM_DISPLAY_SPANS, MAX_ISOPARM_DISPLAY_SPANS]`.
pub fn clamp_isoparm_display_spans(spans: u8) -> u8 {
    spans.clamp(MIN_ISOPARM_DISPLAY_SPANS, MAX_ISOPARM_DISPLAY_SPANS)
}

/// Degree and span summary of the active surfacing feature shown in the Surfacing Control Panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiActiveSurfaceInfo {
    pub name: String,
    pub u_degree: usize,
    pub v_degree: usize,
    pub u_spans: usize,
    pub v_spans: usize,
    pub patch_count: usize,
}

/// Dockable Surfacing Control Panel window owned by `DocumentRibbon`.
#[derive(Default)]
pub(crate) struct SurfacingControlPanel {
    open: DockableState,
}

impl DockableWindow for SurfacingControlPanel {}

impl SurfacingControlPanel {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(TITLE, &self.open)
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let should_open = state.advanced_surfacing.control_panel_open;
        if self.open.is_open() != should_open {
            self.open.set_open(should_open);
        }
        if !should_open {
            return;
        }
        let mut open = true;
        let anchor = control_panel_default_anchor(ui.io().display_size[0]);
        crate::widget_abi::window_position_with_pivot(
            ui,
            anchor,
            [1.0, 0.0],
            Condition::FirstUseEver,
        );
        crate::widget_abi::window_size(ui, CONTROL_PANEL_DEFAULT_SIZE, Condition::FirstUseEver);
        Self::dockable_window(ui, TITLE, &mut open).build(|| {
            draw_isoparm_section(ui, state, actions);
            ui.separator();
            draw_controls_display_section(ui, state, actions);
            ui.separator();
            draw_surface_info_section(ui, state);
            ui.separator();
            draw_diagnostic_shading_section(ui, state, actions);
        });
        self.open.set_open(open);
        if !open {
            actions.push(GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::ToggleSurfacingControlPanel,
            ));
        }
    }
}

fn draw_isoparm_section(ui: &Ui, state: &GuiCommandState, actions: &mut Vec<GuiShellAction>) {
    ui.text("Isoparm Display");
    let mut show = state.advanced_surfacing.show_isoparms;
    if ui.checkbox("Show Isoparms", &mut show) {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::ToggleIsoparmDisplay,
        ));
    }
    let spans = clamp_isoparm_display_spans(state.advanced_surfacing.isoparm_display_spans);
    ui.text(format!("U/V Spans: {spans}"));
    ui.same_line();
    if ui.small_button("-##isoparm_dec") && spans > MIN_ISOPARM_DISPLAY_SPANS {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::SetIsoparmDisplaySpans(spans - 1),
        ));
    }
    ui.same_line();
    if ui.small_button("+##isoparm_inc") && spans < MAX_ISOPARM_DISPLAY_SPANS {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::SetIsoparmDisplaySpans(spans + 1),
        ));
    }
}

fn draw_controls_display_section(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Controls Display");
    let mut show_cvs = state.advanced_surfacing.show_cvs;
    if ui.checkbox("CVs", &mut show_cvs) {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::ToggleCvDisplay,
        ));
    }
    ui.same_line();
    let mut show_hulls = state.advanced_surfacing.show_hulls;
    if ui.checkbox("Hulls", &mut show_hulls) {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::ToggleHullDisplay,
        ));
    }
}

fn draw_surface_info_section(ui: &Ui, state: &GuiCommandState) {
    ui.text("Surface Degree / Spans");
    let Some(info) = state.advanced_surfacing.active_surface_info.as_ref() else {
        ui.text_disabled("No surfacing feature in active part");
        return;
    };
    ui.text(format!("Feature: {}", info.name));
    ui.text(format!("Degree: U={}  V={}", info.u_degree, info.v_degree));
    ui.text(format!("Spans:  U={}  V={}", info.u_spans, info.v_spans));
    if info.patch_count > 1 {
        ui.text(format!("Patches: {}", info.patch_count));
    }
}

fn draw_diagnostic_shading_section(
    ui: &Ui,
    state: &GuiCommandState,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.text("Diagnostic Shading");
    let active = state.advanced_surfacing.active_diagnostic_shader;
    let modes: [Option<GuiDiagnosticShaderMode>; 8] = [
        None,
        Some(GuiDiagnosticShaderMode::Zebra),
        Some(GuiDiagnosticShaderMode::GaussianCurvature),
        Some(GuiDiagnosticShaderMode::MeanCurvature),
        Some(GuiDiagnosticShaderMode::DraftAngle),
        Some(GuiDiagnosticShaderMode::Isophote),
        Some(GuiDiagnosticShaderMode::HighlightLines),
        Some(GuiDiagnosticShaderMode::ClayAo),
    ];
    if let Some(_table) = crate::widget_abi::begin_table(ui, "##surfacing-diag-modes", 2) {
        for mode_opt in modes {
            ui.table_next_column();
            let label = match mode_opt {
                None => "Shaded (Off)",
                Some(m) => m.label(),
            };
            if ui.radio_button_bool(label, active == mode_opt) && active != mode_opt {
                actions.push(GuiShellAction::AdvancedSurfacing(
                    GuiAdvancedSurfacingAction::SetDiagnosticShader(mode_opt),
                ));
            }
        }
    }
    ui.text_disabled("Presets");
    let current_params = state.advanced_surfacing.diagnostic_shader_params;
    if let Some(_table) = crate::widget_abi::begin_table(ui, "##surfacing-diag-presets", 2) {
        for preset in GuiDiagnosticShaderPreset::ALL {
            ui.table_next_column();
            let btn = format!("{}##diag-preset-{:?}", preset.label(), preset);
            if ui.small_button(&btn) {
                actions.push(GuiShellAction::AdvancedSurfacing(
                    GuiAdvancedSurfacingAction::SetDiagnosticShader(Some(preset.mode())),
                ));
                actions.push(GuiShellAction::AdvancedSurfacing(
                    GuiAdvancedSurfacingAction::SetDiagnosticShaderParams(
                        preset.apply(current_params),
                    ),
                ));
            }
        }
    }
    if active.is_some() {
        draw_diagnostic_params(ui, current_params, actions);
    }
}

fn draw_diagnostic_params(
    ui: &Ui,
    params: DiagnosticShaderParams,
    actions: &mut Vec<GuiShellAction>,
) {
    let mut next = params;
    let mut changed = false;
    changed |= ui
        .slider_config("Zebra Repeats", 0.25, 16.0)
        .build(&mut next.zebra_repeats);
    changed |= ui.checkbox("Horizontal Stripes", &mut next.zebra_horizontal);
    let mut isophotes = next.isophote_count as i32;
    if ui.slider_config("Isophotes", 1, 64).build(&mut isophotes) {
        next.isophote_count = isophotes.clamp(1, 64) as usize;
        changed = true;
    }
    changed |= ui
        .slider_config("Curvature Scale", 0.01, 20.0)
        .build(&mut next.curvature_scale);
    changed |= ui.checkbox("Curvature Bands", &mut next.use_bands);
    if changed {
        actions.push(GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::SetDiagnosticShaderParams(next.sanitized()),
        ));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn isoparm_display_spans_clamp_to_valid_range() {
        assert_eq!(clamp_isoparm_display_spans(0), MIN_ISOPARM_DISPLAY_SPANS);
        assert_eq!(
            clamp_isoparm_display_spans(4),
            DEFAULT_ISOPARM_DISPLAY_SPANS
        );
        assert_eq!(clamp_isoparm_display_spans(99), MAX_ISOPARM_DISPLAY_SPANS);
    }

    #[test]
    fn surfacing_control_panel_registers_dockable_state() {
        let panel = SurfacingControlPanel::default();
        let mut registry = DockRegistry::default();
        panel.register_dockable(&mut registry).unwrap();
        assert!(!panel.open.is_open());
    }

    #[test]
    fn surfacing_control_panel_anchors_right_aligned_below_ribbon() {
        let anchor = control_panel_default_anchor(1280.0);
        assert!(
            anchor[1] >= 150.0,
            "Control Panel top Y ({}) must sit below the ribbon",
            anchor[1]
        );
        assert_eq!(anchor[0], 1280.0 - CONTROL_PANEL_RIGHT_MARGIN);
        assert!(CONTROL_PANEL_DEFAULT_SIZE[1] >= 520.0);
    }
}
