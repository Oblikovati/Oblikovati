// SPDX-License-Identifier: GPL-2.0-only
//! Panel command tables for the unified 7-panel `Surface` Part ribbon tab
//! (#4248, #4250, #4258, #4259).

use crate::{
    GuiAdvancedSurfacingAction, GuiConstructionPlaneMode, GuiShellAction, GuiSurfacePrimitiveKind,
    GuiSurfacingToolKind, GuiSymmetryPlanePreset,
};

pub(super) type SurfacingRibbonEntry = (&'static str, Option<GuiSurfacingToolKind>, GuiShellAction);

fn tool_entry(
    label: &'static str,
    kind: GuiSurfacingToolKind,
    action: GuiAdvancedSurfacingAction,
) -> SurfacingRibbonEntry {
    (label, Some(kind), GuiShellAction::AdvancedSurfacing(action))
}

fn action_entry(label: &'static str, action: GuiShellAction) -> SurfacingRibbonEntry {
    (label, None, action)
}

pub(super) fn curves_panel_entries() -> Vec<SurfacingRibbonEntry> {
    use GuiAdvancedSurfacingAction as A;
    use GuiSurfacingToolKind as K;
    vec![
        tool_entry("CV Curve", K::CvCurve, A::CreateCvCurve),
        tool_entry(
            "Edit-Point Curve",
            K::EditPointCurve,
            A::CreateEditPointCurve,
        ),
        tool_entry("Blend Curve", K::BlendCurve, A::CreateBlendCurve),
        tool_entry(
            "Keypoint Line/Arc/Circle",
            K::KeypointCurve,
            A::CreateKeypointCurve,
        ),
        tool_entry("Curve Fillet", K::CurveFillet, A::CreateCurveFillet),
        tool_entry("Reverse", K::ReverseCurve, A::ReverseCurve),
        tool_entry("Rebuild Curve", K::RebuildCurve, A::RebuildCurve),
        tool_entry("Fair Curve", K::FairCurve, A::FairCurve),
        tool_entry("Planarize", K::PlanarizeCurve, A::PlanarizeCurve),
        tool_entry("Project COS", K::ProjectCos, A::ProjectCos),
        tool_entry("Offset Curve", K::OffsetCurve, A::OffsetCurve),
    ]
}

pub(super) fn create_panel_entries() -> Vec<SurfacingRibbonEntry> {
    use GuiAdvancedSurfacingAction as A;
    use GuiSurfacePrimitiveKind as P;
    use GuiSurfacingToolKind as K;
    vec![
        tool_entry("Skin", K::Skin, A::CreateSkin),
        tool_entry("Rail", K::Rail, A::CreateRail),
        tool_entry("Square", K::Square, A::CreateSquare),
        tool_entry("Revolve", K::SurfaceRevolve, A::CreateSurfaceRevolve),
        tool_entry(
            "Plane",
            K::SurfacePrimitive,
            A::CreateSurfacePrimitiveKind(P::Plane),
        ),
        tool_entry(
            "Cylinder",
            K::SurfacePrimitive,
            A::CreateSurfacePrimitiveKind(P::Cylinder),
        ),
        tool_entry(
            "Sphere",
            K::SurfacePrimitive,
            A::CreateSurfacePrimitiveKind(P::Sphere),
        ),
        tool_entry(
            "Cone",
            K::SurfacePrimitive,
            A::CreateSurfacePrimitiveKind(P::Cone),
        ),
        tool_entry(
            "Torus",
            K::SurfacePrimitive,
            A::CreateSurfacePrimitiveKind(P::Torus),
        ),
        tool_entry(
            "Cube",
            K::SurfacePrimitive,
            A::CreateSurfacePrimitiveKind(P::Cube),
        ),
        tool_entry("SubD", K::SubdSurface, A::CreateSubdSurface),
    ]
}

pub(super) fn blend_fillet_panel_entries() -> Vec<SurfacingRibbonEntry> {
    vec![tool_entry(
        "Round / Fillet",
        GuiSurfacingToolKind::SurfaceFillet,
        GuiAdvancedSurfacingAction::CreateSurfaceFillet,
    )]
}

pub(super) fn modify_panel_entries() -> Vec<SurfacingRibbonEntry> {
    use GuiAdvancedSurfacingAction as A;
    use GuiSurfacingToolKind as K;
    vec![
        tool_entry("Trim", K::TrimSurface, A::CreateTrimSurface),
        tool_entry("Untrim", K::UntrimSurface, A::CreateUntrimSurface),
        tool_entry("Extend", K::ExtendSurface, A::CreateExtendSurface),
        tool_entry("Align", K::AlignSurface, A::CreateAlignSurface),
        tool_entry("Rebuild", K::RebuildSurface, A::CreateRebuildSurface),
        tool_entry("Fair", K::FairSurface, A::CreateFairSurface),
    ]
}

pub(super) fn sculpt_refine_panel_entries() -> Vec<SurfacingRibbonEntry> {
    use GuiAdvancedSurfacingAction as A;
    use GuiSurfacingToolKind as K;
    vec![
        tool_entry("Edit CVs", K::EditCvs, A::StartEditCvs),
        tool_entry("Lattice FFD", K::LatticeFfd, A::DeformLatticeFfd),
        tool_entry("Bend", K::BendDeform, A::DeformBend),
        tool_entry("Twist", K::TwistDeform, A::DeformTwist),
        tool_entry("Taper", K::TaperDeform, A::DeformTaper),
        tool_entry("Stretch", K::StretchDeform, A::DeformStretch),
        tool_entry("NURBS to Mesh", K::NurbsToMesh, A::NurbsToMesh),
        tool_entry("Mesh Smooth", K::MeshSmooth, A::MeshSmooth),
        tool_entry("Mesh Reduce", K::MeshReduce, A::MeshReduce),
        tool_entry("Hole Fill", K::MeshHoleFill, A::MeshHoleFill),
        tool_entry("Mesh Offset", K::MeshOffset, A::MeshOffset),
        tool_entry(
            "Fit NURBS from Mesh",
            K::FitNurbsFromMesh,
            A::FitNurbsFromMesh,
        ),
        action_entry(
            "Center Pivot",
            GuiShellAction::AdvancedSurfacing(A::CenterPivot),
        ),
        action_entry(
            "Set Pivot",
            GuiShellAction::AdvancedSurfacing(A::SetPivot([0.0; 3])),
        ),
        action_entry(
            "Local Axes",
            GuiShellAction::AdvancedSurfacing(A::ToggleLocalAxes),
        ),
    ]
}

pub(super) fn solidify_panel_entries() -> Vec<SurfacingRibbonEntry> {
    vec![
        action_entry(
            "Stitch",
            GuiShellAction::Stitch(crate::GuiStitchAction::Open),
        ),
        action_entry(
            "Thicken / Offset",
            GuiShellAction::ThickenOffset(crate::GuiThickenOffsetAction::Open),
        ),
        action_entry(
            "Sculpt",
            GuiShellAction::Sculpt(crate::GuiSculptAction::Open),
        ),
        action_entry(
            "Boundary Patch",
            GuiShellAction::BoundaryPatch(crate::GuiBoundaryPatchAction::Open),
        ),
    ]
}

pub(super) fn work_symmetry_panel_entries() -> Vec<SurfacingRibbonEntry> {
    use GuiAdvancedSurfacingAction as A;
    use GuiConstructionPlaneMode as M;
    vec![
        action_entry(
            "Work Plane",
            GuiShellAction::AdvancedSurfacing(A::CreateConstructionPlane(M::World)),
        ),
        action_entry(
            "View Plane",
            GuiShellAction::AdvancedSurfacing(A::CreateConstructionPlane(M::View)),
        ),
        action_entry(
            "Slice Plane",
            GuiShellAction::AdvancedSurfacing(A::CreateConstructionPlane(M::Slice)),
        ),
        action_entry(
            "3-Point Plane",
            GuiShellAction::AdvancedSurfacing(A::CreateConstructionPlane(M::ThreePoint)),
        ),
        action_entry(
            "Geom Plane",
            GuiShellAction::AdvancedSurfacing(A::CreateConstructionPlane(M::Geom)),
        ),
        action_entry(
            "Work Point",
            GuiShellAction::AdvancedSurfacing(A::CreateConstructionPoint),
        ),
        action_entry(
            "Work Axis",
            GuiShellAction::AdvancedSurfacing(A::CreateConstructionVector),
        ),
        action_entry(
            "Toggle Plane",
            GuiShellAction::AdvancedSurfacing(A::ToggleConstructionPlane),
        ),
        action_entry(
            "Symmetric Modeling",
            GuiShellAction::AdvancedSurfacing(A::ToggleSymmetry),
        ),
        action_entry(
            "Symmetry Plane",
            GuiShellAction::AdvancedSurfacing(A::SetSymmetryPlane(GuiSymmetryPlanePreset::Xz)),
        ),
        action_entry(
            "Align to C-Plane",
            GuiShellAction::AdvancedSurfacing(A::SetSymmetryPlane(
                GuiSymmetryPlanePreset::ActiveConstructionPlane,
            )),
        ),
        action_entry(
            "Suspend",
            GuiShellAction::AdvancedSurfacing(A::ToggleSuspendSymmetryDisplay),
        ),
        action_entry(
            "Realize Mirror",
            GuiShellAction::AdvancedSurfacing(A::CreateSymmetricGeometry),
        ),
    ]
}
