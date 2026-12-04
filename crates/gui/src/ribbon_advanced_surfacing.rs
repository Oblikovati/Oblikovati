// SPDX-License-Identifier: GPL-2.0-only
//! Advanced Surfaces ribbon tab panels, key tips, and live surfacing controls (`RIBBON-DESIGN.md`, #4248).

use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::ribbon_panels::RibbonPanel;
use crate::{
    GuiAdvancedSurfacingAction, GuiCommandState, GuiConstructionPlaneMode, GuiShellAction,
    GuiSurfacePickFilter, GuiSurfacingToolKind, GuiSymmetryPlanePreset,
};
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
        SurfacingRibbonPanel::Surface => {
            draw_tool_panel(ui, origin, &surface_panel_entries(), state, icons, actions)
        }
        SurfacingRibbonPanel::BlendFillet => draw_tool_panel(
            ui,
            origin,
            &blend_fillet_panel_entries(),
            state,
            icons,
            actions,
        ),
        SurfacingRibbonPanel::SurfaceEdit => draw_tool_panel(
            ui,
            origin,
            &surface_edit_panel_entries(),
            state,
            icons,
            actions,
        ),
        SurfacingRibbonPanel::Shell => draw_shell_panel(ui, origin, state, icons, actions),
        SurfacingRibbonPanel::Construction => {
            draw_construction_panel(ui, origin, state, icons, actions)
        }
        SurfacingRibbonPanel::Transform => draw_transform_panel(ui, origin, state, icons, actions),
        SurfacingRibbonPanel::Symmetry => draw_symmetry_panel(ui, origin, state, icons, actions),
        SurfacingRibbonPanel::Subdivision => draw_tool_panel(
            ui,
            origin,
            &subdivision_panel_entries(),
            state,
            icons,
            actions,
        ),
        SurfacingRibbonPanel::Evaluate => draw_evaluate_panel(ui, origin, state, icons, actions),
        other => draw_placeholder_panel(ui, origin, icons, other.label()),
    }
}

fn surface_panel_entries() -> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 5] {
    [
        (
            "Skin",
            GuiSurfacingToolKind::Skin,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSkin),
        ),
        (
            "Rail",
            GuiSurfacingToolKind::Rail,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateRail),
        ),
        (
            "Square",
            GuiSurfacingToolKind::Square,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSquare),
        ),
        (
            "Revolve",
            GuiSurfacingToolKind::SurfaceRevolve,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSurfaceRevolve),
        ),
        (
            "Primitives",
            GuiSurfacingToolKind::SurfacePrimitive,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSurfacePrimitive),
        ),
    ]
}

fn blend_fillet_panel_entries() -> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 1] {
    [(
        "Round / Fillet",
        GuiSurfacingToolKind::SurfaceFillet,
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSurfaceFillet),
    )]
}

fn surface_edit_panel_entries() -> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 6] {
    [
        (
            "Trim",
            GuiSurfacingToolKind::TrimSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateTrimSurface),
        ),
        (
            "Untrim",
            GuiSurfacingToolKind::UntrimSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateUntrimSurface),
        ),
        (
            "Extend",
            GuiSurfacingToolKind::ExtendSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateExtendSurface),
        ),
        (
            "Align",
            GuiSurfacingToolKind::AlignSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateAlignSurface),
        ),
        (
            "Rebuild",
            GuiSurfacingToolKind::RebuildSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateRebuildSurface),
        ),
        (
            "Fair",
            GuiSurfacingToolKind::FairSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateFairSurface),
        ),
    ]
}

fn subdivision_panel_entries() -> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 1] {
    [(
        "SubD",
        GuiSurfacingToolKind::SubdSurface,
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSubdSurface),
    )]
}

fn active_tool_session_entries() -> [(&'static str, GuiShellAction); 2] {
    [
        (
            "Accept",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::AcceptSurfacingTool),
        ),
        (
            "Cancel",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CancelSurfacingTool),
        ),
    ]
}

fn shell_panel_entries() -> [(&'static str, GuiShellAction); 1] {
    [(
        "Stitch",
        GuiShellAction::Stitch(crate::GuiStitchAction::Open),
    )]
}

fn construction_panel_entries() -> Vec<(&'static str, GuiShellAction)> {
    let mut entries: Vec<(&'static str, GuiShellAction)> = GuiConstructionPlaneMode::ALL
        .into_iter()
        .map(|mode| {
            (
                mode.label(),
                GuiShellAction::AdvancedSurfacing(
                    GuiAdvancedSurfacingAction::CreateConstructionPlane(mode),
                ),
            )
        })
        .collect();
    entries.push((
        "Toggle Plane",
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleConstructionPlane),
    ));
    entries.push((
        "Promote Plane",
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::PromoteConstructionPlane),
    ));
    entries
}

fn symmetry_panel_entries() -> [(&'static str, GuiShellAction); 5] {
    [
        (
            "Symmetric Modeling",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleSymmetry),
        ),
        (
            "Symmetry Plane",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::SetSymmetryPlane(
                GuiSymmetryPlanePreset::Xz,
            )),
        ),
        (
            "Align to C-Plane",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::SetSymmetryPlane(
                GuiSymmetryPlanePreset::ActiveConstructionPlane,
            )),
        ),
        (
            "Suspend",
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay,
            ),
        ),
        (
            "Create Symmetric",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSymmetricGeometry),
        ),
    ]
}

fn evaluate_panel_entries() -> [(&'static str, GuiShellAction); 2] {
    // Diagnostic shading (Zebra, Curvature, Draft, Isophotes, Clay AO) lives on Inspect > Analysis
    // per RIBBON-DESIGN.md; Advanced Surfaces > Evaluate keeps CV/Hull display & evaluation tools.
    [
        (
            "CVs",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleCvDisplay),
        ),
        (
            "Hulls",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleHullDisplay),
        ),
    ]
}

fn draw_tool_panel(
    ui: &Ui,
    origin: [f32; 2],
    entries: &[(&'static str, GuiSurfacingToolKind, GuiShellAction)],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let active_tool = state.advanced_surfacing.active_surfacing_tool;
    let mut panel_has_active_tool = false;
    for (index, (label, kind, action)) in entries.iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let active = active_tool == Some(*kind);
        panel_has_active_tool |= active;
        let lit = active.then(|| {
            ui.push_style_color(
                imgui::StyleColor::Button,
                ui.style_color(imgui::StyleColor::ButtonActive),
            )
        });
        icons.command_button(ui, label, action.clone(), state, size, actions);
        drop(lit);
    }
    if panel_has_active_tool {
        for (offset, (label, action)) in active_tool_session_entries().into_iter().enumerate() {
            let (position, size) = icons.appearance.cell(entries.len() + offset);
            icons.cursor(ui, origin, position);
            icons.command_button(ui, label, action, state, size, actions);
        }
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
    for (index, (label, action)) in construction_panel_entries().into_iter().enumerate() {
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
    for (index, (label, action)) in symmetry_panel_entries().into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let active = match &action {
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleSymmetry) => {
                state.advanced_surfacing.symmetry_active
            }
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay,
            ) => state.advanced_surfacing.symmetry_display_suspended,
            _ => false,
        };
        let lit = active.then(|| {
            ui.push_style_color(
                imgui::StyleColor::Button,
                ui.style_color(imgui::StyleColor::ButtonActive),
            )
        });
        icons.command_button(ui, label, action, state, size, actions);
        drop(lit);
    }
}

fn draw_evaluate_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, (label, action)) in evaluate_panel_entries().into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let active = match &action {
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleCvDisplay) => {
                state.advanced_surfacing.show_cvs
            }
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleHullDisplay) => {
                state.advanced_surfacing.show_hulls
            }
            _ => false,
        };
        let lit = active.then(|| {
            ui.push_style_color(
                imgui::StyleColor::Button,
                ui.style_color(imgui::StyleColor::ButtonActive),
            )
        });
        icons.command_button(ui, label, action, state, size, actions);
        drop(lit);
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
#[path = "ribbon_advanced_surfacing_tests.rs"]
mod tests;
