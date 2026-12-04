// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end tests for diagnostic shader params/presets and real first-class Curve3D,
//! DeformSurface, and MeshSurface ribbon tools (M49 Product Fix 5; #4250, #4258, #4259, #4261).

use super::{new_part_owner, surfacing_feature_names};
use oblikovati_gui::{
    DiagnosticShaderParams, GuiAdvancedSurfacingAction as Act, GuiDiagnosticShaderPreset,
    GuiSurfacingToolKind,
};
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::diagnostics::{DiagnosticShaderMode, ZebraDirection};

#[test]
fn diagnostic_shader_params_presets_and_curve_deform_mesh_ribbon_tools_are_live() {
    let mut owner = new_part_owner();
    assert!(
        owner
            .gui_command_state()
            .unwrap()
            .advanced_surfacing
            .workspace_enabled
    );

    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::ApplyDiagnosticShaderPreset(
                GuiDiagnosticShaderPreset::FineZebra
            ))
            .unwrap()
    );
    let fine = owner.diagnostic_shader().unwrap();
    assert_eq!(fine.mode, DiagnosticShaderMode::Zebra);
    assert_eq!(fine.zebra.repeats, 2.0);

    let custom = DiagnosticShaderParams {
        zebra_repeats: 3.5,
        zebra_horizontal: false,
        zebra_thickness: 0.35,
        isophote_count: 12,
        draft_pos_deg: 2.5,
        draft_neg_deg: -2.5,
        curvature_scale: 2.0,
        use_bands: true,
    };
    assert!(
        owner
            .advanced_surfacing_action_from_gui(Act::SetDiagnosticShaderParams(custom))
            .unwrap()
    );
    let live = owner.diagnostic_shader().unwrap();
    assert_eq!(live.zebra.repeats, 3.5);
    assert_eq!(live.zebra.direction, ZebraDirection::Vertical);
    assert_eq!(live.isophote.count, 12);
    assert_eq!(live.draft.positive_threshold_deg, 2.5);
    assert!(live.curvature.use_bands);
    assert_eq!(owner.diagnostic_shader_params(), custom);
    assert_eq!(
        owner
            .gui_command_state()
            .unwrap()
            .advanced_surfacing
            .diagnostic_shader_params,
        custom
    );

    // Section 2 / N5 / 5g: All 21 Curve, Curve Edit, Deform, and Mesh ribbon buttons commit
    // their real first-class feature kind (never Skin ribbons or generic RebuildSurface).
    let panel_tools = [
        (
            Act::CreateCvCurve,
            GuiSurfacingToolKind::CvCurve,
            "CvCurve1",
            "CV Curve",
        ),
        (
            Act::CreateEditPointCurve,
            GuiSurfacingToolKind::EditPointCurve,
            "EditPointCurve1",
            "Edit-Point Curve",
        ),
        (
            Act::CreateBlendCurve,
            GuiSurfacingToolKind::BlendCurve,
            "BlendCurve1",
            "Blend Curve",
        ),
        (
            Act::CreateKeypointCurve,
            GuiSurfacingToolKind::KeypointCurve,
            "KeypointCurve1",
            "Keypoint Curve",
        ),
        (
            Act::CreateCurveFillet,
            GuiSurfacingToolKind::CurveFillet,
            "CurveFillet1",
            "Curve Fillet",
        ),
        (
            Act::ReverseCurve,
            GuiSurfacingToolKind::ReverseCurve,
            "ReverseCurve1",
            "Reverse Curve",
        ),
        (
            Act::RebuildCurve,
            GuiSurfacingToolKind::RebuildCurve,
            "RebuildCurve1",
            "Rebuild Curve",
        ),
        (
            Act::FairCurve,
            GuiSurfacingToolKind::FairCurve,
            "FairCurve1",
            "Fair Curve",
        ),
        (
            Act::PlanarizeCurve,
            GuiSurfacingToolKind::PlanarizeCurve,
            "PlanarizeCurve1",
            "Planarize Curve",
        ),
        (
            Act::ProjectCos,
            GuiSurfacingToolKind::ProjectCos,
            "TrimSurface1",
            "Trim Surface",
        ),
        (
            Act::OffsetCurve,
            GuiSurfacingToolKind::OffsetCurve,
            "OffsetCurve1",
            "Offset Curve",
        ),
        (
            Act::DeformLatticeFfd,
            GuiSurfacingToolKind::LatticeFfd,
            "LatticeFfd1",
            "Lattice FFD",
        ),
        (
            Act::DeformBend,
            GuiSurfacingToolKind::BendDeform,
            "BendDeform1",
            "Bend Deform",
        ),
        (
            Act::DeformTwist,
            GuiSurfacingToolKind::TwistDeform,
            "TwistDeform1",
            "Twist Deform",
        ),
        (
            Act::DeformTaper,
            GuiSurfacingToolKind::TaperDeform,
            "TaperDeform1",
            "Taper Deform",
        ),
        (
            Act::DeformStretch,
            GuiSurfacingToolKind::StretchDeform,
            "StretchDeform1",
            "Stretch Deform",
        ),
        (
            Act::MeshSmooth,
            GuiSurfacingToolKind::MeshSmooth,
            "MeshSmooth1",
            "Mesh Smooth",
        ),
        (
            Act::MeshReduce,
            GuiSurfacingToolKind::MeshReduce,
            "MeshReduce1",
            "Mesh Reduce",
        ),
        (
            Act::MeshHoleFill,
            GuiSurfacingToolKind::MeshHoleFill,
            "MeshHoleFill1",
            "Mesh Hole Fill",
        ),
        (
            Act::MeshOffset,
            GuiSurfacingToolKind::MeshOffset,
            "MeshOffset1",
            "Mesh Offset",
        ),
        (
            Act::FitNurbsFromMesh,
            GuiSurfacingToolKind::FitNurbsFromMesh,
            "FitNurbsFromMesh1",
            "Fit NURBS from Mesh",
        ),
    ];
    for (action, expected_tool, expected_name, expected_kind) in panel_tools {
        let mut tool_owner = new_part_owner();
        assert!(
            tool_owner
                .advanced_surfacing_action_from_gui(action)
                .unwrap()
        );
        assert_eq!(tool_owner.active_surfacing_tool(), Some(expected_tool));
        let _ = tool_owner
            .advanced_surfacing_action_from_gui(Act::SetSurfacingPickMode(false))
            .unwrap();
        assert!(
            tool_owner
                .advanced_surfacing_action_from_gui(Act::AcceptSurfacingTool)
                .unwrap()
        );
        assert_eq!(tool_owner.active_surfacing_tool(), None);
        assert_eq!(surfacing_feature_names(&tool_owner), vec![expected_name]);
        let browser = tool_owner.gui_command_state().unwrap().browser.unwrap();
        let entry = browser
            .features
            .iter()
            .find(|f| f.name == expected_name)
            .unwrap();
        assert_eq!(
            entry.kind, expected_kind,
            "{expected_tool:?}: wrong browser kind"
        );
    }
}
