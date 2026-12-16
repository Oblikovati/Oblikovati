// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for declarative surfacing and diagnostic panel descriptors (#4304).

use crate::declarative::SurfacingPanelKind;

#[test]
fn surfacing_panel_kind_covers_all_commands_aliases_and_diagnostic_specs() {
    assert_eq!(SurfacingPanelKind::ALL.len(), 14);
    for &kind in SurfacingPanelKind::ALL {
        assert_eq!(
            SurfacingPanelKind::from_command_id(kind.command_id()),
            Some(kind),
            "round-trip failed for {}",
            kind.command_id()
        );
        assert_eq!(
            SurfacingPanelKind::from_command_id(kind.slice_command_id()),
            Some(kind),
            "slice round-trip failed for {}",
            kind.slice_command_id()
        );
        assert!(!kind.title().is_empty());
        assert!(!kind.viewport_prompt().is_empty());
        assert_eq!(kind.is_diagnostic(), kind.diagnostic_panel_spec().is_some());
    }
    assert_eq!(
        SurfacingPanelKind::from_command_id("Surface.Offset"),
        Some(SurfacingPanelKind::ThickenOffset)
    );
    assert_eq!(SurfacingPanelKind::from_command_id("Surface.Unknown"), None);

    let zebra = SurfacingPanelKind::ZebraAnalysis
        .diagnostic_panel_spec()
        .expect("zebra spec");
    assert_eq!(zebra.command_id, "Surface.ZebraAnalysis");
    assert_eq!(zebra.sections[0].controls.len(), 3);

    let comb = SurfacingPanelKind::CurvatureComb
        .diagnostic_panel_spec()
        .expect("curvature comb spec");
    assert_eq!(comb.command_id, "Surface.CurvatureComb");
    assert_eq!(comb.sections[0].controls.len(), 4);
}
