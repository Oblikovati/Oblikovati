// SPDX-License-Identifier: GPL-2.0-only
//! Cross-platform (non-Xvfb, Linux + Windows CI) Advanced Surfacing parity tests:
//! - Automation ribbon vs GUI ribbon 1:1 panel/item/availability sync (Sections 5q/5r)
//! - Option-window schema pick-mode cleanliness (no leaked demo Width/Height/Length)
//! - `FUNCTIONAL.md` spec option verification (fail-closed under `OBK_BDD_STRICT=1`; Section 5o, #4261)

use crate::advanced_surfacing_bdd_root::resolve_bdd_feature;
use oblikovati_gui::{
    GuiSurfacingToolKind, advanced_surfacing_ribbon_panels, tool_option_field_labels,
    tool_requires_picks,
};

#[test]
fn automation_advanced_surfaces_ribbon_matches_gui_ribbon_panels_and_items() {
    let auto_tab = oblikovati_automation::ribbon::advanced_surfaces_tab();
    assert_eq!(auto_tab.name, "Advanced Surfaces");
    let auto_panels = auto_tab.panels.expect("automation ribbon panels");
    let gui_panels = advanced_surfacing_ribbon_panels();

    let auto_summary: Vec<(String, Vec<String>)> = auto_panels
        .iter()
        .map(|panel| {
            let controls = panel.controls.as_ref().expect("panel controls");
            let labels = controls
                .iter()
                .map(|c| {
                    assert!(
                        c.enabled,
                        "automation control '{}' in '{}' must be enabled",
                        c.display_name,
                        panel.name
                    );
                    c.display_name.clone()
                })
                .collect();
            (panel.name.clone(), labels)
        })
        .collect();

    let gui_summary: Vec<(String, Vec<String>)> = gui_panels
        .into_iter()
        .map(|(name, items)| {
            (
                name.to_string(),
                items.into_iter().map(str::to_string).collect(),
            )
        })
        .collect();

    assert_eq!(
        auto_summary, gui_summary,
        "Automation Advanced Surfaces ribbon must match GUI ribbon 1:1"
    );
}

#[test]
fn pick_mode_option_windows_never_leak_demo_geometry_fields() {
    const ALL_TOOLS: [GuiSurfacingToolKind; 34] = [
        GuiSurfacingToolKind::Skin,
        GuiSurfacingToolKind::Rail,
        GuiSurfacingToolKind::Square,
        GuiSurfacingToolKind::SurfaceRevolve,
        GuiSurfacingToolKind::SurfacePrimitive,
        GuiSurfacingToolKind::SurfaceFillet,
        GuiSurfacingToolKind::TrimSurface,
        GuiSurfacingToolKind::UntrimSurface,
        GuiSurfacingToolKind::ExtendSurface,
        GuiSurfacingToolKind::AlignSurface,
        GuiSurfacingToolKind::RebuildSurface,
        GuiSurfacingToolKind::FairSurface,
        GuiSurfacingToolKind::SubdSurface,
        GuiSurfacingToolKind::CvCurve,
        GuiSurfacingToolKind::EditPointCurve,
        GuiSurfacingToolKind::BlendCurve,
        GuiSurfacingToolKind::KeypointCurve,
        GuiSurfacingToolKind::CurveFillet,
        GuiSurfacingToolKind::ReverseCurve,
        GuiSurfacingToolKind::RebuildCurve,
        GuiSurfacingToolKind::FairCurve,
        GuiSurfacingToolKind::PlanarizeCurve,
        GuiSurfacingToolKind::ProjectCos,
        GuiSurfacingToolKind::OffsetCurve,
        GuiSurfacingToolKind::LatticeFfd,
        GuiSurfacingToolKind::BendDeform,
        GuiSurfacingToolKind::TwistDeform,
        GuiSurfacingToolKind::TaperDeform,
        GuiSurfacingToolKind::StretchDeform,
        GuiSurfacingToolKind::MeshSmooth,
        GuiSurfacingToolKind::MeshReduce,
        GuiSurfacingToolKind::MeshHoleFill,
        GuiSurfacingToolKind::MeshOffset,
        GuiSurfacingToolKind::FitNurbsFromMesh,
    ];
    for kind in ALL_TOOLS {
        if !tool_requires_picks(kind) {
            continue;
        }
        let labels = tool_option_field_labels(kind, true);
        for forbidden in ["Width", "Height", "Length"] {
            assert!(
                !labels.iter().any(|l| l.eq_ignore_ascii_case(forbidden)),
                "{kind:?} leaked demo field '{forbidden}' in pick mode: {labels:?}"
            );
        }
    }
}

#[test]
fn functional_md_spec_fields_match_gui_option_schema_cross_platform() {
    const CHECKS: [(&str, GuiSurfacingToolKind, &[(&str, &str)]); 6] = [
        (
            "skin-surface",
            GuiSurfacingToolKind::Skin,
            &[("crown", "Crown"), ("rebuild", "Rebuild"), ("topology", "Topology")],
        ),
        (
            "class-a-surface-fillet",
            GuiSurfacingToolKind::SurfaceFillet,
            &[("radius", "Radius"), ("form factor", "Form Factor")],
        ),
        (
            "extend-surface-class-a",
            GuiSurfacingToolKind::ExtendSurface,
            &[("extend", "Extend Type"), ("merge", "Merge"), ("distance", "Distance")],
        ),
        (
            "align-continuity",
            GuiSurfacingToolKind::AlignSurface,
            &[("continuity", "Continuity")],
        ),
        (
            "rebuild-surface",
            GuiSurfacingToolKind::RebuildSurface,
            &[("degree", "U Degree"), ("spans", "U Spans")],
        ),
        (
            "smooth-surface",
            GuiSurfacingToolKind::FairSurface,
            &[
                ("smoothing factor", "Smoothing Factor"),
                ("smooth u", "Smooth U"),
                ("edge influence", "Edge Influence"),
            ],
        ),
    ];

    for (folder, kind, pairs) in CHECKS {
        let rel = format!("features/advanced-surfacing/{folder}/FUNCTIONAL.md");
        let Some(path) = resolve_bdd_feature(&rel) else {
            return;
        };
        let content = std::fs::read_to_string(&path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", path.display()));
        let lower = content.to_ascii_lowercase();
        let labels = tool_option_field_labels(kind, true);
        for (doc_needle, gui_needle) in pairs {
            assert!(
                lower.contains(doc_needle),
                "{folder}: expected '{doc_needle}' in {}",
                path.display()
            );
            assert!(
                labels
                    .iter()
                    .any(|l| l.to_ascii_lowercase().contains(&gui_needle.to_ascii_lowercase())),
                "{folder} ({kind:?}): expected GUI option containing '{gui_needle}' in {labels:?}"
            );
        }
    }
}
