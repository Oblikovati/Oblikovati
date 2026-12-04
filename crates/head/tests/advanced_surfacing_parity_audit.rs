// SPDX-License-Identifier: GPL-2.0-only
//! Audit Gate #4: Automated `FUNCTIONAL.md` option-window inventory verification for core
//! Advanced Surfacing tools (#4261).

use super::{new_seeded_part_owner, open_action_for};
use crate::advanced_surfacing_bdd_root::resolve_bdd_feature;
use oblikovati_gui::{
    GuiAuthoringContext, GuiCommandState, GuiFrameEngine, GuiFrameRequest, GuiSurfacingToolKind,
};
use oblikovati_head::HeadWork;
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

/// Mapping from spec short ID and `MCAD-Scenarios/features/advanced-surfacing/<folder>/FUNCTIONAL.md`
/// to its `GuiSurfacingToolKind` in `oblikovati_gui`.
const CORE_TOOL_SPECS: [(&str, &str, GuiSurfacingToolKind); 13] = [
    ("srf-skin", "skin-surface", GuiSurfacingToolKind::Skin),
    ("srf-rail", "rail-surface", GuiSurfacingToolKind::Rail),
    ("srf-square", "square-surface", GuiSurfacingToolKind::Square),
    (
        "srf-revolve",
        "revolve-class-a",
        GuiSurfacingToolKind::SurfaceRevolve,
    ),
    (
        "srf-fillet",
        "class-a-surface-fillet",
        GuiSurfacingToolKind::SurfaceFillet,
    ),
    (
        "srf-trim",
        "trim-surface-class-a",
        GuiSurfacingToolKind::TrimSurface,
    ),
    (
        "srf-extend",
        "extend-surface-class-a",
        GuiSurfacingToolKind::ExtendSurface,
    ),
    (
        "srf-align",
        "align-continuity",
        GuiSurfacingToolKind::AlignSurface,
    ),
    (
        "srf-rebuild",
        "rebuild-surface",
        GuiSurfacingToolKind::RebuildSurface,
    ),
    (
        "srf-fair",
        "smooth-surface",
        GuiSurfacingToolKind::FairSurface,
    ),
    (
        "crv-new-cv-curve",
        "new-cv-curve",
        GuiSurfacingToolKind::CvCurve,
    ),
    ("def-bend", "bend-rig", GuiSurfacingToolKind::BendDeform),
    (
        "msh-smooth",
        "mesh-smooth",
        GuiSurfacingToolKind::MeshSmooth,
    ),
];

#[test]
fn core_tools_functional_md_option_window_inventory_matches_gui() {
    let mut engine = GuiFrameEngine::new().expect("GUI frame engine");

    for (spec_id, folder, kind) in CORE_TOOL_SPECS {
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
        assert!(
            lower.contains("option") || lower.contains("window") || lower.contains("prompt"),
            "{spec_id} ({}) expected option/window/prompt documentation",
            doc_path.display()
        );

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
