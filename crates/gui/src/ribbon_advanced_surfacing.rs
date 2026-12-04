// SPDX-License-Identifier: GPL-2.0-only
//! Advanced Surfaces ribbon tab panels, key tips, and P0 foundation controls (`RIBBON-DESIGN.md`, #4248).

use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::ribbon_panels::RibbonPanel;
use crate::{GuiAdvancedSurfacingAction, GuiCommandState, GuiShellAction, GuiSurfacePickFilter};
use imgui::Ui;

/// The 14 ordered panels of the `Advanced Surfaces` Part ribbon tab (`RIBBON-DESIGN.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum SurfacingRibbonPanel {
    Select,
    Curve,
    CurveEdit,
    Surface,
    BlendFillet,
    SurfaceEdit,
    Shell,
    Transform,
    Deform,
    Symmetry,
    Subdivision,
    Mesh,
    Construction,
    Evaluate,
}

impl SurfacingRibbonPanel {
    /// Ordered panel sequence matching `RIBBON-DESIGN.md` / `ribbon-map.json`.
    pub(crate) const ALL: [Self; 14] = [
        Self::Select,
        Self::Curve,
        Self::CurveEdit,
        Self::Surface,
        Self::BlendFillet,
        Self::SurfaceEdit,
        Self::Shell,
        Self::Transform,
        Self::Deform,
        Self::Symmetry,
        Self::Subdivision,
        Self::Mesh,
        Self::Construction,
        Self::Evaluate,
    ];

    /// Panel display title matching `RIBBON-DESIGN.md`.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Select => "Select",
            Self::Curve => "Curve",
            Self::CurveEdit => "Curve Edit",
            Self::Surface => "Surface",
            Self::BlendFillet => "Blend & Fillet",
            Self::SurfaceEdit => "Surface Edit",
            Self::Shell => "Shell",
            Self::Transform => "Transform",
            Self::Deform => "Deform",
            Self::Symmetry => "Symmetry",
            Self::Subdivision => "Subdivision",
            Self::Mesh => "Mesh",
            Self::Construction => "Construction",
            Self::Evaluate => "Evaluate",
        }
    }

    /// Two-letter panel key tip under the `U` (`Advanced Surfaces`) tab (`RIBBON-DESIGN.md`).
    #[cfg(test)]
    pub(crate) fn key_tip(self) -> &'static str {
        match self {
            Self::Select => "SL",
            Self::Curve => "CV",
            Self::CurveEdit => "CE",
            Self::Surface => "SF",
            Self::BlendFillet => "BF",
            Self::SurfaceEdit => "SE",
            Self::Shell => "SH",
            Self::Transform => "TR",
            Self::Deform => "DF",
            Self::Symmetry => "SY",
            Self::Subdivision => "SD",
            Self::Mesh => "ME",
            Self::Construction => "CN",
            Self::Evaluate => "EV",
        }
    }

    /// Collapsed-panel icon glyph for compact ribbon modes.
    pub(crate) fn collapsed_icon(self) -> IconGlyph {
        match self {
            Self::Select => IconGlyph::Select,
            Self::Symmetry => IconGlyph::Mirror,
            Self::Construction => IconGlyph::WorkPlane,
            Self::Evaluate => IconGlyph::Measure,
            _ => IconGlyph::RuledSurface,
        }
    }
}

/// Return all 14 `Advanced Surfaces` panels wrapped as `RibbonPanel` entries.
pub(crate) fn all_panels() -> Vec<RibbonPanel> {
    SurfacingRibbonPanel::ALL
        .into_iter()
        .map(RibbonPanel::AdvancedSurfacing)
        .collect()
}

/// Draw controls for an `Advanced Surfaces` ribbon panel.
pub(crate) fn draw_panel_content(
    ui: &Ui,
    panel: SurfacingRibbonPanel,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    match panel {
        SurfacingRibbonPanel::Select => draw_select_panel(ui, origin, state, icons, actions),
        SurfacingRibbonPanel::Surface => draw_surface_panel(ui, origin, state, icons, actions),
        SurfacingRibbonPanel::Shell => draw_shell_panel(ui, origin, state, icons, actions),
        SurfacingRibbonPanel::Construction => {
            draw_construction_panel(ui, origin, state, icons, actions)
        }
        SurfacingRibbonPanel::Transform => draw_transform_panel(ui, origin, state, icons, actions),
        SurfacingRibbonPanel::Symmetry => draw_symmetry_panel(ui, origin, state, icons, actions),
        SurfacingRibbonPanel::Evaluate => draw_evaluate_panel(ui, origin, state, icons, actions),
        other => draw_placeholder_panel(ui, origin, icons, other.label()),
    }
}

fn surface_panel_entries() -> [(&'static str, GuiShellAction); 5] {
    [
        (
            "Skin",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSkin),
        ),
        (
            "Rail",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateRail),
        ),
        (
            "Square",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSquare),
        ),
        (
            "Revolve",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSurfaceRevolve),
        ),
        (
            "Primitives",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSurfacePrimitive),
        ),
    ]
}

fn shell_panel_entries() -> [(&'static str, GuiShellAction); 1] {
    [(
        "Stitch",
        GuiShellAction::Stitch(crate::GuiStitchAction::Open),
    )]
}

fn draw_surface_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, (label, action)) in surface_panel_entries().into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(ui, label, action, state, size, actions);
    }
}

fn draw_shell_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, (label, action)) in shell_panel_entries().into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(ui, label, action, state, size, actions);
    }
}

fn draw_select_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, preset) in GuiSurfacePickFilter::ALL.into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let action =
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::SetPickFilter(preset));
        icons.command_button(ui, preset.label(), action, state, size, actions);
    }
}

fn draw_construction_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let entries = [
        (
            "Plane",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateConstructionPlane),
        ),
        (
            "Toggle Plane",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleConstructionPlane),
        ),
        (
            "Promote Plane",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::PromoteConstructionPlane),
        ),
    ];
    for (index, (label, action)) in entries.into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(ui, label, action, state, size, actions);
    }
}

fn draw_transform_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let action = GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CenterPivot);
    icons.command_button(ui, "Center Pivot", action, state, size, actions);
}

fn draw_symmetry_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let action = GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleSymmetry);
    icons.command_button(ui, "Symmetry", action, state, size, actions);
}

fn draw_evaluate_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let entries = [
        (
            "Zebra",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::SetDiagnosticShader(
                Some("Zebra".to_string()),
            )),
        ),
        (
            "Curvature",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::SetDiagnosticShader(
                Some("GaussianCurvature".to_string()),
            )),
        ),
        (
            "Clear Shader",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::SetDiagnosticShader(
                None,
            )),
        ),
        (
            "CVs",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleCvDisplay),
        ),
        (
            "Hulls",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleHullDisplay),
        ),
    ];
    for (index, (label, action)) in entries.into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(ui, label, action, state, size, actions);
    }
}

fn draw_placeholder_panel(ui: &Ui, origin: [f32; 2], icons: &GuiRibbonIcons, label: &str) {
    let (position, size) = icons.appearance.cell(0);
    icons.cursor(ui, origin, position);
    let disabled = ui.begin_disabled(true);
    icons.button(ui, label, IconGlyph::RuledSurface, size);
    drop(disabled);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surfacing_ribbon_panels_have_unique_key_tips_and_spec_order() {
        let labels: Vec<&str> = SurfacingRibbonPanel::ALL
            .iter()
            .map(|panel| panel.label())
            .collect();
        assert_eq!(
            labels,
            [
                "Select",
                "Curve",
                "Curve Edit",
                "Surface",
                "Blend & Fillet",
                "Surface Edit",
                "Shell",
                "Transform",
                "Deform",
                "Symmetry",
                "Subdivision",
                "Mesh",
                "Construction",
                "Evaluate",
            ]
        );
        let tips: std::collections::BTreeSet<&str> = SurfacingRibbonPanel::ALL
            .iter()
            .map(|panel| panel.key_tip())
            .collect();
        assert_eq!(tips.len(), 14);
    }

    #[test]
    fn surface_and_shell_panels_wire_live_surfacing_and_existing_stitch_commands() {
        let state = GuiCommandState {
            document: Some(1),
            document_type: Some(oblikovati_api::types::DOCUMENT_PART),
            ..Default::default()
        };
        let surface = surface_panel_entries();
        let labels: Vec<&str> = surface.iter().map(|(label, _)| *label).collect();
        assert_eq!(labels, ["Skin", "Rail", "Square", "Revolve", "Primitives"]);
        for (_, action) in &surface {
            assert!(action.enabled(&state));
        }
        let shell = shell_panel_entries();
        assert_eq!(shell.len(), 1);
        assert_eq!(shell[0].0, "Stitch");
        assert_eq!(
            shell[0].1,
            GuiShellAction::Stitch(crate::GuiStitchAction::Open)
        );
    }
}
