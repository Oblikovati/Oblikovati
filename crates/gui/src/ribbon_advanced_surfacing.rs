// SPDX-License-Identifier: GPL-2.0-only
//! Consolidated 10-panel `Surface` ribbon tab, key tips, and live surfacing controls
//! (`RIBBON-DESIGN.md`, #4248).

#[path = "ribbon_advanced_surfacing_entries.rs"]
mod entries;

use crate::icons::{GuiRibbonIcons, IconGlyph};
use crate::ribbon_panels::RibbonPanel;
use crate::{GuiCommandState, GuiShellAction};
use entries::{
    SurfacingRibbonEntry, blend_fillet_panel_entries, create_panel_entries, curves_panel_entries,
    evaluate_panel_entries, mesh_panel_entries, modify_panel_entries, sculpt_refine_panel_entries,
    solidify_panel_entries, subdiv_panel_entries, work_symmetry_panel_entries,
};
use imgui::Ui;

/// The 10 canonical ordered panels of the `Surface` Part ribbon tab (`RIBBON-DESIGN.md`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(crate) enum SurfacingRibbonPanel {
    Curves,
    Create,
    BlendFillet,
    Modify,
    SculptRefine,
    Subdivision,
    Mesh,
    Solidify,
    WorkSymmetry,
    Evaluate,
}

impl SurfacingRibbonPanel {
    pub(crate) const ALL: [Self; 10] = [
        Self::Curves,
        Self::Create,
        Self::BlendFillet,
        Self::Modify,
        Self::SculptRefine,
        Self::Subdivision,
        Self::Mesh,
        Self::Solidify,
        Self::WorkSymmetry,
        Self::Evaluate,
    ];

    pub(crate) fn label(self) -> &'static str {
        match self {
            Self::Curves => "Curves",
            Self::Create => "Create",
            Self::BlendFillet => "Blend & Fillet",
            Self::Modify => "Modify",
            Self::SculptRefine => "Sculpt & Refine",
            Self::Subdivision => "Subdivision",
            Self::Mesh => "Mesh",
            Self::Solidify => "Solidify",
            Self::WorkSymmetry => "Work & Symmetry",
            Self::Evaluate => "Evaluate",
        }
    }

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
            Self::Subdivision => subdiv_panel_entries(),
            Self::Mesh => mesh_panel_entries(),
            Self::Solidify => solidify_panel_entries(),
            Self::WorkSymmetry => work_symmetry_panel_entries(),
            Self::Evaluate => evaluate_panel_entries(),
        }
    }
}

pub(crate) fn all_panels() -> Vec<RibbonPanel> {
    SurfacingRibbonPanel::ALL
        .into_iter()
        .map(RibbonPanel::AdvancedSurfacing)
        .collect()
}

pub(crate) fn draw_panel_content(
    ui: &Ui,
    panel: SurfacingRibbonPanel,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    for (index, (label, action)) in panel.entries().into_iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(ui, label, action, state, size, actions);
    }
}
