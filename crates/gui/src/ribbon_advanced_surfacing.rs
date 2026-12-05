// SPDX-License-Identifier: GPL-2.0-only
//! Consolidated 7-panel `Surface` ribbon tab, key tips, and live surfacing controls
//! (`RIBBON-DESIGN.md`, #4248).

#[path = "ribbon_advanced_surfacing_entries.rs"]
mod entries;

use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::ribbon_panels::RibbonPanel;
use crate::{GuiAdvancedSurfacingAction, GuiCommandState, GuiShellAction};
use entries::{
    SurfacingRibbonEntry, blend_fillet_panel_entries, create_panel_entries, curves_panel_entries,
    modify_panel_entries, sculpt_refine_panel_entries, solidify_panel_entries,
    work_symmetry_panel_entries,
};
use imgui::Ui;

/// The 7 canonical ordered panels of the `Surface` Part ribbon tab (`RIBBON-DESIGN.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum SurfacingRibbonPanel {
    Curves,
    Create,
    BlendFillet,
    Modify,
    SculptRefine,
    Solidify,
    WorkSymmetry,
}

impl SurfacingRibbonPanel {
    /// Ordered 7-panel sequence matching `RIBBON-DESIGN.md` & `ribbon-map.json`.
    pub(crate) const ALL: [Self; 7] = [
        Self::Curves,
        Self::Create,
        Self::BlendFillet,
        Self::Modify,
        Self::SculptRefine,
        Self::Solidify,
        Self::WorkSymmetry,
    ];

    /// Panel display title matching `RIBBON-DESIGN.md`.
    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Curves => "Curves",
            Self::Create => "Create",
            Self::BlendFillet => "Blend & Fillet",
            Self::Modify => "Modify",
            Self::SculptRefine => "Sculpt & Refine",
            Self::Solidify => "Solidify",
            Self::WorkSymmetry => "Work & Symmetry",
        }
    }

    /// Two-letter panel key tip under the `U` (`Surface`) tab (`RIBBON-DESIGN.md`).
    #[cfg(test)]
    pub(crate) fn key_tip(self) -> &'static str {
        match self {
            Self::Curves => "CV",
            Self::Create => "CR",
            Self::BlendFillet => "BF",
            Self::Modify => "MD",
            Self::SculptRefine => "SR",
            Self::Solidify => "SL",
            Self::WorkSymmetry => "WS",
        }
    }

    /// Collapsed-panel icon glyph for compact ribbon modes.
    pub(crate) fn collapsed_icon(self) -> IconGlyph {
        match self {
            Self::Curves => IconGlyph::SplineInterpolation,
            Self::WorkSymmetry => IconGlyph::WorkPlane,
            Self::Solidify => IconGlyph::Stitch,
            _ => IconGlyph::RuledSurface,
        }
    }

    fn entries(self) -> Vec<SurfacingRibbonEntry> {
        match self {
            Self::Curves => curves_panel_entries(),
            Self::Create => create_panel_entries(),
            Self::BlendFillet => blend_fillet_panel_entries(),
            Self::Modify => modify_panel_entries(),
            Self::SculptRefine => sculpt_refine_panel_entries(),
            Self::Solidify => solidify_panel_entries(),
            Self::WorkSymmetry => work_symmetry_panel_entries(),
        }
    }
}

/// Return all 7 `Surface` panels wrapped as `RibbonPanel` entries.
pub(crate) fn all_panels() -> Vec<RibbonPanel> {
    SurfacingRibbonPanel::ALL
        .into_iter()
        .map(RibbonPanel::AdvancedSurfacing)
        .collect()
}

/// Return the ordered `(panel_label, item_labels)` inventory of the live GUI `Surface`
/// ribbon tab for Automation-vs-GUI 1:1 parity verification.
pub fn advanced_surfacing_ribbon_panels() -> Vec<(&'static str, Vec<&'static str>)> {
    SurfacingRibbonPanel::ALL
        .into_iter()
        .map(|panel| {
            let items: Vec<&'static str> = panel
                .entries()
                .into_iter()
                .map(|(label, _, _)| label)
                .collect();
            (panel.label(), items)
        })
        .collect()
}

/// Draw live controls for every `Surface` ribbon panel (zero placeholders).
pub(crate) fn draw_panel_content(
    ui: &Ui,
    panel: SurfacingRibbonPanel,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let entries = panel.entries();
    let active_tool = state.advanced_surfacing.active_surfacing_tool;
    let active_primitive = state
        .advanced_surfacing
        .active_tool_params
        .get("primitive_kind")
        .map(|v| v.round().max(0.0) as usize);

    for (index, (label, kind, action)) in entries.into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        let active = is_entry_active(kind, &action, active_tool, active_primitive, state);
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

fn is_entry_active(
    kind: Option<crate::GuiSurfacingToolKind>,
    action: &GuiShellAction,
    active_tool: Option<crate::GuiSurfacingToolKind>,
    active_primitive: Option<usize>,
    state: &GuiCommandState,
) -> bool {
    match action {
        GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(prim),
        ) => active_tool == kind && active_primitive == Some(prim.index()),
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleLocalAxes) => {
            state.advanced_surfacing.local_axes_active
        }
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleSymmetry) => {
            state.advanced_surfacing.symmetry_active
        }
        GuiShellAction::AdvancedSurfacing(
            GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay,
        ) => state.advanced_surfacing.symmetry_display_suspended,
        _ => kind.is_some() && active_tool == kind,
    }
}

#[cfg(test)]
pub(crate) fn select_panel_button_label(
    preset: crate::GuiSurfacePickFilter,
    active: bool,
) -> String {
    if active {
        format!("[x] {}", preset.label())
    } else {
        preset.label().to_string()
    }
}

#[cfg(test)]
#[path = "ribbon_advanced_surfacing_tests.rs"]
mod tests;
