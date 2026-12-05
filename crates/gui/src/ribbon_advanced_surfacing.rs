// SPDX-License-Identifier: GPL-2.0-only
//! Advanced Surfaces ribbon tab panels, key tips, and live surfacing controls (`RIBBON-DESIGN.md`, #4248).

#[path = "ribbon_advanced_surfacing_entries.rs"]
mod entries;

use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::ribbon_panels::RibbonPanel;
use crate::{
    GuiAdvancedSurfacingAction, GuiCommandState, GuiShellAction, GuiSurfacePickFilter,
    GuiSurfacingToolKind,
};
use entries::{
    blend_fillet_panel_entries, construction_panel_entries, curve_edit_panel_entries,
    curve_panel_entries, deform_panel_entries, evaluate_panel_entries, mesh_panel_entries,
    shell_panel_entries, subdivision_panel_entries, surface_edit_panel_entries,
    surface_panel_entries, symmetry_panel_entries, transform_panel_entries,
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
            Self::Curve | Self::CurveEdit => IconGlyph::SplineInterpolation,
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

/// Return the ordered `(panel_label, item_labels)` inventory of the live GUI `Advanced Surfaces`
/// ribbon tab for Automation-vs-GUI parity verification (M49 Sections 5q/5r).
pub fn advanced_surfacing_ribbon_panels() -> Vec<(&'static str, Vec<&'static str>)> {
    SurfacingRibbonPanel::ALL
        .into_iter()
        .map(|panel| {
            let items: Vec<&'static str> = match panel {
                SurfacingRibbonPanel::Select => GuiSurfacePickFilter::ALL
                    .into_iter()
                    .map(GuiSurfacePickFilter::label)
                    .collect(),
                SurfacingRibbonPanel::Curve => {
                    curve_panel_entries().into_iter().map(|(l, _, _)| l).collect()
                }
                SurfacingRibbonPanel::CurveEdit => curve_edit_panel_entries()
                    .into_iter()
                    .map(|(l, _, _)| l)
                    .collect(),
                SurfacingRibbonPanel::Surface => surface_panel_entries()
                    .into_iter()
                    .map(|(l, _, _)| l)
                    .collect(),
                SurfacingRibbonPanel::BlendFillet => blend_fillet_panel_entries()
                    .into_iter()
                    .map(|(l, _, _)| l)
                    .collect(),
                SurfacingRibbonPanel::SurfaceEdit => surface_edit_panel_entries()
                    .into_iter()
                    .map(|(l, _, _)| l)
                    .collect(),
                SurfacingRibbonPanel::Shell => {
                    shell_panel_entries().into_iter().map(|(l, _)| l).collect()
                }
                SurfacingRibbonPanel::Transform => transform_panel_entries()
                    .into_iter()
                    .map(|(l, _)| l)
                    .collect(),
                SurfacingRibbonPanel::Deform => deform_panel_entries()
                    .into_iter()
                    .map(|(l, _, _)| l)
                    .collect(),
                SurfacingRibbonPanel::Symmetry => symmetry_panel_entries()
                    .into_iter()
                    .map(|(l, _)| l)
                    .collect(),
                SurfacingRibbonPanel::Subdivision => subdivision_panel_entries()
                    .into_iter()
                    .map(|(l, _, _)| l)
                    .collect(),
                SurfacingRibbonPanel::Mesh => {
                    mesh_panel_entries().into_iter().map(|(l, _, _)| l).collect()
                }
                SurfacingRibbonPanel::Construction => construction_panel_entries()
                    .into_iter()
                    .map(|(l, _)| l)
                    .collect(),
                SurfacingRibbonPanel::Evaluate => evaluate_panel_entries()
                    .into_iter()
                    .map(|(l, _)| l)
                    .collect(),
            };
            (panel.label(), items)
        })
        .collect()
}

/// Draw live controls for every `Advanced Surfaces` ribbon panel (zero placeholders).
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
        SurfacingRibbonPanel::Curve => {
            draw_tool_panel(ui, origin, &curve_panel_entries(), state, icons, actions)
        }
        SurfacingRibbonPanel::CurveEdit => draw_tool_panel(
            ui,
            origin,
            &curve_edit_panel_entries(),
            state,
            icons,
            actions,
        ),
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
        SurfacingRibbonPanel::Transform => draw_transform_panel(ui, origin, state, icons, actions),
        SurfacingRibbonPanel::Deform => {
            draw_tool_panel(ui, origin, &deform_panel_entries(), state, icons, actions)
        }
        SurfacingRibbonPanel::Symmetry => draw_symmetry_panel(ui, origin, state, icons, actions),
        SurfacingRibbonPanel::Subdivision => draw_tool_panel(
            ui,
            origin,
            &subdivision_panel_entries(),
            state,
            icons,
            actions,
        ),
        SurfacingRibbonPanel::Mesh => {
            draw_tool_panel(ui, origin, &mesh_panel_entries(), state, icons, actions)
        }
        SurfacingRibbonPanel::Construction => {
            draw_construction_panel(ui, origin, state, icons, actions)
        }
        SurfacingRibbonPanel::Evaluate => draw_evaluate_panel(ui, origin, state, icons, actions),
    }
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
    let active_primitive = state
        .advanced_surfacing
        .active_tool_params
        .get("primitive_kind")
        .map(|v| v.round().max(0.0) as usize);
    for (index, (label, kind, action)) in entries.iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let active = match action {
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(prim),
            ) => active_tool == Some(*kind) && active_primitive == Some(prim.index()),
            _ => active_tool == Some(*kind),
        };
        let lit = active.then(|| {
            ui.push_style_color(
                imgui::StyleColor::Button,
                ui.style_color(imgui::StyleColor::ButtonActive),
            )
        });
        icons.command_button(ui, label, action.clone(), state, size, actions);
        drop(lit);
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

pub(crate) fn select_panel_button_label(preset: GuiSurfacePickFilter, active: bool) -> String {
    if active {
        format!("[x] {}", preset.label())
    } else {
        preset.label().to_string()
    }
}

fn draw_select_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let current = state.advanced_surfacing.pick_filter;
    for (index, preset) in GuiSurfacePickFilter::ALL.into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let active = current == preset;
        let lit = active.then(|| {
            ui.push_style_color(
                imgui::StyleColor::Button,
                ui.style_color(imgui::StyleColor::ButtonActive),
            )
        });
        let label = select_panel_button_label(preset, active);
        let action =
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::SetPickFilter(preset));
        icons.command_button(ui, &label, action, state, size, actions);
        drop(lit);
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
    for (index, (label, action)) in transform_panel_entries().into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let active = matches!(
            &action,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleLocalAxes)
        ) && state.advanced_surfacing.local_axes_active;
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
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleIsoparmDisplay) => {
                state.advanced_surfacing.show_isoparms
            }
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleCvDisplay) => {
                state.advanced_surfacing.show_cvs
            }
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleHullDisplay) => {
                state.advanced_surfacing.show_hulls
            }
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::ToggleSurfacingControlPanel,
            ) => state.advanced_surfacing.control_panel_open,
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

#[cfg(test)]
#[path = "ribbon_advanced_surfacing_tests.rs"]
mod tests;
