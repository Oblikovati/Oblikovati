// SPDX-License-Identifier: GPL-2.0-only
//! Contextual Shape Generator (Analysis) environment ribbon panel controls (#4432).
use super::*;
use crate::ribbon_command_layout::RibbonAppearance;

fn analysis_cell(icons: &crate::icons::GuiRibbonIcons, idx: usize) -> ([f32; 2], [f32; 2]) {
    if icons.appearance != RibbonAppearance::Normal {
        return icons.appearance.cell(idx);
    }
    let pos = [(idx / 3) as f32 * 92., (idx % 3) as f32 * 22.];
    (pos, [88., 20.])
}

fn draw_analysis_grid(d: &mut PanelDraw<'_, '_>, entries: &[(&str, &'static str)]) {
    let icons = d.owners.icons;
    for (idx, &(label, cmd)) in entries.iter().enumerate() {
        let (pos, size) = analysis_cell(icons, idx);
        icons.cursor(d.ui, d.origin, pos);
        let act = GuiShellAction::Command(cmd);
        icons.command_button(d.ui, label, act, d.state, size, d.actions);
    }
}

const GEOMETRY_ENTRIES: &[(&str, &str)] = &[
    ("Preserve Region", "Analysis.PreserveRegion"),
    ("Symmetry Plane", "Analysis.SymmetryPlane"),
];
const CONSTRAINT_ENTRIES: &[(&str, &str)] = &[
    ("Fixed", "Analysis.Fixed"),
    ("Pin", "Analysis.Pin"),
    ("Frictionless", "Analysis.Frictionless"),
];
const LOAD_ENTRIES: &[(&str, &str)] = &[
    ("Force", "Analysis.Force"),
    ("Pressure", "Analysis.Pressure"),
    ("Bearing Load", "Analysis.BearingLoad"),
    ("Moment", "Analysis.Moment"),
    ("Gravity", "Analysis.Gravity"),
];
const RESULT_ENTRIES: &[(&str, &str)] = &[
    ("Promote Shape", "Analysis.PromoteShape"),
    ("Report", "Analysis.Report"),
];

pub(super) fn draw_analysis_panel(d: &mut PanelDraw<'_, '_>, panel: RibbonPanel) -> bool {
    match panel {
        RibbonPanel::AnalysisManage => {
            draw_analysis_grid(d, &[("Shape Generator Settings", "Part.ShapeGenerator")]);
        }
        RibbonPanel::AnalysisGeometry => draw_analysis_grid(d, GEOMETRY_ENTRIES),
        RibbonPanel::AnalysisConstraints => draw_analysis_grid(d, CONSTRAINT_ENTRIES),
        other => return draw_analysis_loads_and_results(d, other),
    }
    true
}

fn draw_analysis_loads_and_results(d: &mut PanelDraw<'_, '_>, panel: RibbonPanel) -> bool {
    match panel {
        RibbonPanel::AnalysisLoads => draw_analysis_grid(d, LOAD_ENTRIES),
        RibbonPanel::AnalysisMesh => draw_analysis_mesh(d),
        RibbonPanel::AnalysisGenerate => {
            draw_analysis_grid(d, &[("Generate Shape", "Analysis.GenerateShape")]);
        }
        RibbonPanel::AnalysisResult => draw_analysis_grid(d, RESULT_ENTRIES),
        _ => return false,
    }
    true
}

fn draw_analysis_mesh(d: &mut PanelDraw<'_, '_>) {
    let icons = d.owners.icons;
    let (pos0, size0) = analysis_cell(icons, 0);
    icons.cursor(d.ui, d.origin, pos0);
    let view_act = GuiShellAction::Command("Analysis.MeshView");
    let checked = d.state.shape_generator_mesh_view;
    icons.command_toggle_button(
        d.ui,
        ("Mesh View", view_act),
        (d.state, size0, checked),
        d.actions,
    );
    let (pos1, size1) = analysis_cell(icons, 1);
    icons.cursor(d.ui, d.origin, pos1);
    let set_act = GuiShellAction::Command("Analysis.MeshSettings");
    icons.command_button(d.ui, "Mesh Settings", set_act, d.state, size1, d.actions);
}
