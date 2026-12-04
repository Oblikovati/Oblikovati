// SPDX-License-Identifier: GPL-2.0-only
//! Audit Gate #4: Automated `FUNCTIONAL.md` option-window inventory verification for core
//! Advanced Surfacing tools (#4261).

use super::{new_seeded_part_owner, open_action_for};
use crate::advanced_surfacing_bdd_root::resolve_bdd_feature;
use oblikovati_gui::{
    GuiAdvancedSurfacingAction, GuiAuthoringContext, GuiCommandState, GuiConstructionPlaneMode,
    GuiFrameEngine, GuiFrameRequest, GuiSurfacePrimitiveKind, GuiSurfacingToolKind,
    GuiSymmetryPlanePreset, tool_option_field_labels, tool_requires_picks,
};
use oblikovati_head::HeadWork;
use oblikovati_model::feature::part::PartFeatureDefinition;
use oblikovati_model::feature::surfacing_feature::{
    SurfaceTrimTool, SurfacingCurveKind, SurfacingDeformKind, SurfacingMeshKind, SurfacingOperation,
};

pub(super) fn assert_expected_operation(kind: GuiSurfacingToolKind, op: &SurfacingOperation) {
    use GuiSurfacingToolKind as K;
    let matched = match kind {
        K::Skin => matches!(op, SurfacingOperation::Skin { .. }),
        K::Rail => matches!(op, SurfacingOperation::Rail { .. }),
        K::Square => matches!(op, SurfacingOperation::Square { .. }),
        K::SurfaceRevolve => matches!(op, SurfacingOperation::Revolve { .. }),
        K::SurfacePrimitive => matches!(op, SurfacingOperation::PrimitivePlane { .. }),
        K::SurfaceFillet => matches!(op, SurfacingOperation::SurfaceFillet { .. }),
        K::TrimSurface => matches!(op, SurfacingOperation::TrimSurface { .. }),
        K::UntrimSurface => matches!(op, SurfacingOperation::UntrimSurface { .. }),
        K::ExtendSurface => matches!(op, SurfacingOperation::ExtendSurface { .. }),
        K::AlignSurface => matches!(op, SurfacingOperation::AlignSurface { .. }),
        K::RebuildSurface => matches!(op, SurfacingOperation::RebuildSurface { .. }),
        K::FairSurface => matches!(op, SurfacingOperation::FairSurface { .. }),
        K::SubdSurface => matches!(op, SurfacingOperation::SubdSurface { .. }),
        K::CvCurve => matches!(
            op,
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::CvCurve,
                ..
            }
        ),
        K::EditPointCurve => matches!(
            op,
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::EditPointCurve,
                ..
            }
        ),
        K::BlendCurve => matches!(
            op,
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::BlendCurve,
                ..
            }
        ),
        K::KeypointCurve => matches!(
            op,
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::KeypointCurve,
                ..
            }
        ),
        K::CurveFillet => matches!(
            op,
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::CurveFillet,
                ..
            }
        ),
        K::ReverseCurve => matches!(
            op,
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::ReverseCurve,
                ..
            }
        ),
        K::RebuildCurve => matches!(
            op,
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::RebuildCurve,
                ..
            }
        ),
        K::FairCurve => matches!(
            op,
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::FairCurve,
                ..
            }
        ),
        K::PlanarizeCurve => matches!(
            op,
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::PlanarizeCurve,
                ..
            }
        ),
        K::ProjectCos => matches!(
            op,
            SurfacingOperation::TrimSurface {
                tool: SurfaceTrimTool::Curve3D { .. },
                ..
            }
        ),
        K::OffsetCurve => matches!(
            op,
            SurfacingOperation::Curve3D {
                kind: SurfacingCurveKind::OffsetCurve,
                ..
            }
        ),
        K::LatticeFfd => matches!(
            op,
            SurfacingOperation::DeformSurface {
                kind: SurfacingDeformKind::LatticeFfd,
                ..
            }
        ),
        K::BendDeform => matches!(
            op,
            SurfacingOperation::DeformSurface {
                kind: SurfacingDeformKind::Bend,
                ..
            }
        ),
        K::TwistDeform => matches!(
            op,
            SurfacingOperation::DeformSurface {
                kind: SurfacingDeformKind::Twist,
                ..
            }
        ),
        K::TaperDeform => matches!(
            op,
            SurfacingOperation::DeformSurface {
                kind: SurfacingDeformKind::Taper,
                ..
            }
        ),
        K::StretchDeform => matches!(
            op,
            SurfacingOperation::DeformSurface {
                kind: SurfacingDeformKind::Stretch,
                ..
            }
        ),
        K::NurbsToMesh => matches!(
            op,
            SurfacingOperation::MeshSurface {
                kind: SurfacingMeshKind::NurbsToMesh,
                ..
            }
        ),
        K::MeshSmooth => matches!(
            op,
            SurfacingOperation::MeshSurface {
                kind: SurfacingMeshKind::MeshSmooth,
                ..
            }
        ),
        K::MeshReduce => matches!(
            op,
            SurfacingOperation::MeshSurface {
                kind: SurfacingMeshKind::MeshReduce,
                ..
            }
        ),
        K::MeshHoleFill => matches!(
            op,
            SurfacingOperation::MeshSurface {
                kind: SurfacingMeshKind::MeshHoleFill,
                ..
            }
        ),
        K::MeshOffset => matches!(
            op,
            SurfacingOperation::MeshSurface {
                kind: SurfacingMeshKind::MeshOffset,
                ..
            }
        ),
        K::FitNurbsFromMesh => matches!(
            op,
            SurfacingOperation::MeshSurface {
                kind: SurfacingMeshKind::FitNurbsFromMesh,
                ..
            }
        ),
    };
    assert!(
        matched,
        "{kind:?} committed wrong SurfacingOperation variant: {op:?}"
    );
}

/// Mapping from spec short ID, `FUNCTIONAL.md` folder, `GuiSurfacingToolKind`, and key
/// `(functional_md_needle, gui_label_needle)` pairs verified against `tool_option_field_labels(kind, true)`.
const CORE_TOOL_SPECS: [(&str, &str, GuiSurfacingToolKind, &[(&str, &str)]); 13] = [
    (
        "srf-skin",
        "skin-surface",
        GuiSurfacingToolKind::Skin,
        &[("crown", "Crown"), ("rebuild", "Rebuild"), ("topology", "Topology")],
    ),
    ("srf-rail", "rail-surface", GuiSurfacingToolKind::Rail, &[("rail", "Crown")]),
    ("srf-square", "square-surface", GuiSurfacingToolKind::Square, &[("boundary", "Crown")]),
    ("srf-revolve", "revolve-class-a", GuiSurfacingToolKind::SurfaceRevolve, &[("angle", "Angle")]),
    (
        "srf-fillet",
        "class-a-surface-fillet",
        GuiSurfacingToolKind::SurfaceFillet,
        &[("radius", "Radius"), ("form factor", "Form Factor")],
    ),
    ("srf-trim", "trim-surface-class-a", GuiSurfacingToolKind::TrimSurface, &[("trim", "Trim Type")]),
    (
        "srf-extend",
        "extend-surface-class-a",
        GuiSurfacingToolKind::ExtendSurface,
        &[("extend", "Extend Type"), ("merge", "Merge"), ("distance", "Distance")],
    ),
    (
        "srf-align",
        "align-continuity",
        GuiSurfacingToolKind::AlignSurface,
        &[("continuity", "Continuity")],
    ),
    (
        "srf-rebuild",
        "rebuild-surface",
        GuiSurfacingToolKind::RebuildSurface,
        &[("degree", "U Degree"), ("spans", "U Spans")],
    ),
    (
        "srf-fair",
        "smooth-surface",
        GuiSurfacingToolKind::FairSurface,
        &[
            ("smoothing factor", "Smoothing Factor"),
            ("smooth u", "Smooth U"),
            ("edge influence", "Edge Influence"),
        ],
    ),
    (
        "crv-new-cv-curve",
        "new-cv-curve",
        GuiSurfacingToolKind::CvCurve,
        &[("degree", "Degree")],
    ),
    ("def-bend", "bend-rig", GuiSurfacingToolKind::BendDeform, &[("bend", "Angle")]),
    ("msh-smooth", "mesh-smooth", GuiSurfacingToolKind::MeshSmooth, &[("iteration", "Iterations")]),
];

const FORBIDDEN_PICK_DEMO_LABELS: [&str; 3] = ["Width", "Height", "Length"];

#[test]
fn core_tools_functional_md_option_window_inventory_matches_gui() {
    let mut engine = GuiFrameEngine::new().expect("GUI frame engine");

    for (spec_id, folder, kind, expected_pairs) in CORE_TOOL_SPECS {
        let rel_path = format!("features/advanced-surfacing/{folder}/FUNCTIONAL.md");
        let Some(doc_path) = resolve_bdd_feature(&rel_path) else {
            eprintln!(
                "skipping core_tools_functional_md_option_window_inventory_matches_gui ({spec_id}): set OBK_BDD_ROOT or OBK_BDD_STRICT=1"
            );
            return;
        };

        let content = std::fs::read_to_string(&doc_path)
            .unwrap_or_else(|e| panic!("failed to read {}: {e}", doc_path.display()));
        assert!(
            !content.trim().is_empty(),
            "{spec_id} ({}) must not be empty",
            doc_path.display()
        );
        let lower = content.to_ascii_lowercase();
        let pick_labels = tool_option_field_labels(kind, true);

        if tool_requires_picks(kind) {
            for forbidden in FORBIDDEN_PICK_DEMO_LABELS {
                assert!(
                    !pick_labels.iter().any(|lbl| lbl.eq_ignore_ascii_case(forbidden)),
                    "{spec_id} ({kind:?}): forbidden demo field '{forbidden}' leaked into pick-mode options: {pick_labels:?}"
                );
            }
        }
        for (doc_needle, gui_label) in expected_pairs {
            assert!(
                lower.contains(doc_needle),
                "{spec_id} ({}): expected spec needle '{doc_needle}' in FUNCTIONAL.md",
                doc_path.display()
            );
            assert!(
                pick_labels
                    .iter()
                    .any(|lbl| lbl.to_ascii_lowercase().contains(&gui_label.to_ascii_lowercase())),
                "{spec_id} ({kind:?}): expected GUI option label containing '{gui_label}' in {pick_labels:?}"
            );
        }

        // 1. Verify non-empty option window title and command prompt exposed by `oblikovati_gui`.
        let title = kind.option_window_title();
        let prompt = kind.command_prompt();
        assert!(
            !title.trim().is_empty(),
            "{spec_id} ({kind:?}): option_window_title must be non-empty"
        );
        assert!(
            !prompt.trim().is_empty(),
            "{spec_id} ({kind:?}): command_prompt must be non-empty"
        );

        // 2. Open the tool on a real DesktopOwner and verify its live parameter set.
        let mut owner = new_seeded_part_owner();
        owner
            .advanced_surfacing_action_from_gui(open_action_for(kind))
            .unwrap_or_else(|e| panic!("{spec_id} ({kind:?}): open failed: {e}"));
        let state = owner.gui_command_state().unwrap();
        assert_eq!(
            state.advanced_surfacing.active_surfacing_tool,
            Some(kind),
            "{spec_id} ({kind:?}): expected active tool in GUI command state"
        );
        assert!(
            !state.advanced_surfacing.active_tool_params.is_empty(),
            "{spec_id} ({kind:?}): expected non-empty option-window parameter set"
        );

        // 3. Render the floating option window through `GuiFrameEngine` to verify live UI draw output.
        let request = GuiFrameRequest {
            extent: [1280, 800],
            events: Vec::new(),
            commands: GuiCommandState {
                document: Some(1),
                document_type: Some(oblikovati_api::types::DOCUMENT_PART),
                authoring: GuiAuthoringContext::Part,
                advanced_surfacing: state.advanced_surfacing,
                ..Default::default()
            },
            status: None,
            delta_seconds: 1.0 / 60.0,
            framebuffer_scale: [1.0, 1.0],
        };
        let output = engine
            .frame(&request)
            .unwrap_or_else(|e| panic!("{spec_id} ({kind:?}): GUI frame failed: {e}"));
        assert!(
            !output.draws.batches.is_empty(),
            "{spec_id} ({kind:?}): floating option window must emit draw batches"
        );
    }
}

#[test]
fn control_panel_dismissal_and_studio_symmetry_construction_transform_work_visibly() {
    let mut owner = new_seeded_part_owner();
    let doc = owner
        .documents()
        .workspace()
        .active_document()
        .expect("seeded part doc");

    // Create a surface primitive so Symmetry, Construction, and Center Pivot act on real geometry.
    owner
        .advanced_surfacing_action_from_gui(
            GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(GuiSurfacePrimitiveKind::Plane),
        )
        .unwrap();
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::AcceptSurfacingTool)
        .unwrap();
    let base_tris = owner
        .take_scene()
        .unwrap()
        .expect("baseline scene")
        .scene
        .triangles
        .len();

    // 1. Open Control Panel, run Studio ribbon actions while open, then dismiss cleanly via X & toggle.
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSurfacingControlPanel)
        .unwrap();
    assert!(owner.gui_command_state().unwrap().advanced_surfacing.control_panel_open);

    // Symmetry > Symmetric Modeling opens options dialog + draws symmetry plane overlay.
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSymmetry)
        .unwrap();
    let sym_state = owner.gui_command_state().unwrap().advanced_surfacing;
    assert!(sym_state.symmetry_active);
    assert!(sym_state.symmetry_options_open);
    let sym_tris = owner
        .take_scene()
        .unwrap()
        .expect("symmetry scene")
        .scene
        .triangles
        .len();
    assert!(
        sym_tris > base_tris,
        "enabling Symmetry must add visible symmetry plane overlay triangles ({sym_tris} vs {base_tris})"
    );

    // Symmetry > Create Symmetric commits a real mirrored surfacing feature into PartDocument.
    let before_surfacing = owner
        .documents()
        .workspace()
        .session(doc)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .filter(|f| matches!(f.definition(), PartFeatureDefinition::Surfacing(_)))
        .count();
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::SetSymmetryPlane(
            GuiSymmetryPlanePreset::Yz,
        ))
        .unwrap();
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateSymmetricGeometry)
        .unwrap();
    let after_surfacing = owner
        .documents()
        .workspace()
        .session(doc)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .filter(|f| matches!(f.definition(), PartFeatureDefinition::Surfacing(_)))
        .count();
    assert_eq!(
        after_surfacing,
        before_surfacing + 1,
        "Create Symmetric must commit a mirrored surfacing feature"
    );

    // Construction > World Plane, Point, Vector create real visible datums in PartDocument.
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateConstructionPlane(
            GuiConstructionPlaneMode::World,
        ))
        .unwrap();
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateConstructionPoint)
        .unwrap();
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CreateConstructionVector)
        .unwrap();
    let features = owner
        .documents()
        .workspace()
        .session(doc)
        .unwrap()
        .snapshot()
        .work_geometry
        .features();
    assert!(features.iter().any(|f| f.name().starts_with("cplane#")));
    assert!(features.iter().any(|f| f.name().starts_with("CPoint")));
    assert!(features.iter().any(|f| f.name().starts_with("CVector")));

    // Transform > Center Pivot updates pivot, shows pivot marker, and adds viewport triad triangles.
    let before_pivot_tris = owner
        .take_scene()
        .unwrap()
        .expect("pre-pivot scene")
        .scene
        .triangles
        .len();
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::CenterPivot)
        .unwrap();
    assert!(owner.gui_command_state().unwrap().advanced_surfacing.show_pivot_marker);
    let after_pivot_tris = owner
        .take_scene()
        .unwrap()
        .expect("post-pivot scene")
        .scene
        .triangles
        .len();
    assert!(
        after_pivot_tris > before_pivot_tris,
        "Center Pivot must emit visible viewport pivot triad ({after_pivot_tris} vs {before_pivot_tris})"
    );

    // Dismiss Control Panel via idempotent X action, then re-open and dismiss via ribbon toggle.
    owner
        .advanced_surfacing_action_from_gui(
            GuiAdvancedSurfacingAction::SetSurfacingControlPanelOpen(false),
        )
        .unwrap();
    assert!(!owner.gui_command_state().unwrap().advanced_surfacing.control_panel_open);
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSurfacingControlPanel)
        .unwrap();
    assert!(owner.gui_command_state().unwrap().advanced_surfacing.control_panel_open);
    owner
        .advanced_surfacing_action_from_gui(GuiAdvancedSurfacingAction::ToggleSurfacingControlPanel)
        .unwrap();
    assert!(!owner.gui_command_state().unwrap().advanced_surfacing.control_panel_open);
}
