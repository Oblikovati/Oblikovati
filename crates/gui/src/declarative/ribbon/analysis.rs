// SPDX-License-Identifier: GPL-2.0-only
//! Declarative contextual Shape Generator (Analysis) environment ribbon panels (#4432).

use crate::icons::GuiRibbonIcons;
use crate::ribbon_command_layout::RibbonAppearance;
use crate::ribbon_panels::RibbonPanel;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

pub(crate) const MANAGE_ENTRIES: &[(&str, &str)] =
    &[("Shape Generator Settings", "Part.ShapeGenerator")];
pub(crate) const GEOMETRY_ENTRIES: &[(&str, &str)] = &[
    ("Preserve Region", "Analysis.PreserveRegion"),
    ("Symmetry Plane", "Analysis.SymmetryPlane"),
];
pub(crate) const CONSTRAINT_ENTRIES: &[(&str, &str)] = &[
    ("Fixed", "Analysis.Fixed"),
    ("Pin", "Analysis.Pin"),
    ("Frictionless", "Analysis.Frictionless"),
];
pub(crate) const LOAD_ENTRIES: &[(&str, &str)] = &[
    ("Force", "Analysis.Force"),
    ("Pressure", "Analysis.Pressure"),
    ("Bearing Load", "Analysis.BearingLoad"),
    ("Moment", "Analysis.Moment"),
    ("Gravity", "Analysis.Gravity"),
];
pub(crate) const GENERATE_ENTRIES: &[(&str, &str)] =
    &[("Generate Shape", "Analysis.GenerateShape")];
pub(crate) const RESULT_ENTRIES: &[(&str, &str)] = &[
    ("Promote Shape", "Analysis.PromoteShape"),
    ("Report", "Analysis.Report"),
];

pub(crate) fn analysis_cell(appearance: RibbonAppearance, idx: usize) -> ([f32; 2], [f32; 2]) {
    if appearance != RibbonAppearance::Normal {
        return appearance.cell(idx);
    }
    let pos = [(idx / 3) as f32 * 92., (idx % 3) as f32 * 22.];
    (pos, [88., 20.])
}

pub(crate) fn panel_entries(panel: RibbonPanel) -> Option<&'static [(&'static str, &'static str)]> {
    Some(match panel {
        RibbonPanel::AnalysisManage => MANAGE_ENTRIES,
        RibbonPanel::AnalysisGeometry => GEOMETRY_ENTRIES,
        RibbonPanel::AnalysisConstraints => CONSTRAINT_ENTRIES,
        RibbonPanel::AnalysisLoads => LOAD_ENTRIES,
        RibbonPanel::AnalysisGenerate => GENERATE_ENTRIES,
        RibbonPanel::AnalysisResult => RESULT_ENTRIES,
        _ => return None,
    })
}

fn draw_analysis_grid(
    (ui, origin, state, icons): (&Ui, [f32; 2], &GuiCommandState, &GuiRibbonIcons),
    entries: &[(&str, &'static str)],
    actions: &mut Vec<GuiShellAction>,
) {
    for (idx, &(label, cmd)) in entries.iter().enumerate() {
        let (pos, size) = analysis_cell(icons.appearance, idx);
        icons.cursor(ui, origin, pos);
        let act = GuiShellAction::Command(cmd);
        icons.command_button(ui, label, act, state, size, actions);
    }
}

pub(crate) fn draw_analysis_panel(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
    panel: RibbonPanel,
) -> bool {
    if let Some(entries) = panel_entries(panel) {
        draw_analysis_grid((ui, origin, state, icons), entries, actions);
        return true;
    }
    if panel == RibbonPanel::AnalysisMesh {
        draw_analysis_mesh(ui, origin, state, icons, actions);
        return true;
    }
    false
}

fn draw_analysis_mesh(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos0, size0) = analysis_cell(icons.appearance, 0);
    icons.cursor(ui, origin, pos0);
    let view = ("Mesh View", GuiShellAction::Command("Analysis.MeshView"));
    let toggle = (state, size0, state.shape_generator_mesh_view);
    icons.command_toggle_button(ui, view, toggle, actions);
    let (pos1, size1) = analysis_cell(icons.appearance, 1);
    icons.cursor(ui, origin, pos1);
    let set_act = GuiShellAction::Command("Analysis.MeshSettings");
    icons.command_button(ui, "Mesh Settings", set_act, state, size1, actions);
}

#[cfg(test)]
#[path = "analysis_tests.rs"]
mod tests;
