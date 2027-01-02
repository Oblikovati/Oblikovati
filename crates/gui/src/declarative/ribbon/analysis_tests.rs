// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative Shape Generator (Analysis) ribbon panels (#4432).

use super::*;
use crate::ribbon_command_layout::RibbonAppearance;
use crate::ribbon_panels::RibbonPanel;

#[test]
fn analysis_panel_entries_cover_all_command_panels() {
    assert_eq!(
        panel_entries(RibbonPanel::AnalysisManage),
        Some(MANAGE_ENTRIES)
    );
    assert_eq!(
        panel_entries(RibbonPanel::AnalysisGeometry),
        Some(GEOMETRY_ENTRIES)
    );
    assert_eq!(
        panel_entries(RibbonPanel::AnalysisConstraints),
        Some(CONSTRAINT_ENTRIES)
    );
    assert_eq!(
        panel_entries(RibbonPanel::AnalysisLoads),
        Some(LOAD_ENTRIES)
    );
    assert_eq!(
        panel_entries(RibbonPanel::AnalysisGenerate),
        Some(GENERATE_ENTRIES)
    );
    assert_eq!(
        panel_entries(RibbonPanel::AnalysisResult),
        Some(RESULT_ENTRIES)
    );
    assert_eq!(panel_entries(RibbonPanel::AnalysisMesh), None);
    assert_eq!(panel_entries(RibbonPanel::PartCreate), None);
}

#[test]
fn analysis_cell_uses_three_row_compact_grid_in_normal_appearance() {
    assert_eq!(
        analysis_cell(RibbonAppearance::Normal, 0),
        ([0., 0.], [88., 20.])
    );
    assert_eq!(
        analysis_cell(RibbonAppearance::Normal, 2),
        ([0., 44.], [88., 20.])
    );
    assert_eq!(
        analysis_cell(RibbonAppearance::Normal, 3),
        ([92., 0.], [88., 20.])
    );
    assert_eq!(
        analysis_cell(RibbonAppearance::Compact, 1),
        RibbonAppearance::Compact.cell(1)
    );
}
