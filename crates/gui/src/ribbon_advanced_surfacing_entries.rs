// SPDX-License-Identifier: GPL-2.0-only
//! Panel command tables for the `Advanced Surfaces` Part ribbon tab (#4248, #4250, #4258, #4259).

use crate::{
    GuiAdvancedSurfacingAction, GuiConstructionPlaneMode, GuiShellAction, GuiSurfacePrimitiveKind,
    GuiSurfacingToolKind, GuiSymmetryPlanePreset,
};

pub(super) fn curve_panel_entries() -> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 5] {
    [
        (
            "CV Curve",
            GuiSurfacingToolKind::CvCurve,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateCvCurve),
        ),
        (
            "Edit-Point Curve",
            GuiSurfacingToolKind::EditPointCurve,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateEditPointCurve),
        ),
        (
            "Blend Curve",
            GuiSurfacingToolKind::BlendCurve,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateBlendCurve),
        ),
        (
            "Keypoint Line/Arc/Circle",
            GuiSurfacingToolKind::KeypointCurve,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateKeypointCurve),
        ),
        (
            "Curve Fillet",
            GuiSurfacingToolKind::CurveFillet,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateCurveFillet),
        ),
    ]
}

pub(super) fn curve_edit_panel_entries() -> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 6]
{
    [
        (
            "Reverse",
            GuiSurfacingToolKind::ReverseCurve,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ReverseCurve),
        ),
        (
            "Rebuild",
            GuiSurfacingToolKind::RebuildCurve,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::RebuildCurve),
        ),
        (
            "Fair",
            GuiSurfacingToolKind::FairCurve,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::FairCurve),
        ),
        (
            "Planarize",
            GuiSurfacingToolKind::PlanarizeCurve,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::PlanarizeCurve),
        ),
        (
            "Project COS",
            GuiSurfacingToolKind::ProjectCos,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ProjectCos),
        ),
        (
            "Offset Curve",
            GuiSurfacingToolKind::OffsetCurve,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::OffsetCurve),
        ),
    ]
}

pub(super) fn deform_panel_entries() -> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 5] {
    [
        (
            "Lattice FFD",
            GuiSurfacingToolKind::LatticeFfd,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::DeformLatticeFfd),
        ),
        (
            "Bend",
            GuiSurfacingToolKind::BendDeform,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::DeformBend),
        ),
        (
            "Twist",
            GuiSurfacingToolKind::TwistDeform,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::DeformTwist),
        ),
        (
            "Taper",
            GuiSurfacingToolKind::TaperDeform,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::DeformTaper),
        ),
        (
            "Stretch",
            GuiSurfacingToolKind::StretchDeform,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::DeformStretch),
        ),
    ]
}

pub(super) fn mesh_panel_entries() -> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 6] {
    [
        (
            "NURBS to Mesh",
            GuiSurfacingToolKind::NurbsToMesh,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::NurbsToMesh),
        ),
        (
            "Mesh Smooth",
            GuiSurfacingToolKind::MeshSmooth,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::MeshSmooth),
        ),
        (
            "Mesh Reduce",
            GuiSurfacingToolKind::MeshReduce,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::MeshReduce),
        ),
        (
            "Hole Fill",
            GuiSurfacingToolKind::MeshHoleFill,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::MeshHoleFill),
        ),
        (
            "Mesh Offset",
            GuiSurfacingToolKind::MeshOffset,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::MeshOffset),
        ),
        (
            "Fit NURBS from Mesh",
            GuiSurfacingToolKind::FitNurbsFromMesh,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::FitNurbsFromMesh),
        ),
    ]
}

pub(super) fn surface_panel_entries() -> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 10]
{
    [
        (
            "Skin",
            GuiSurfacingToolKind::Skin,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSkin),
        ),
        (
            "Rail",
            GuiSurfacingToolKind::Rail,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateRail),
        ),
        (
            "Square",
            GuiSurfacingToolKind::Square,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSquare),
        ),
        (
            "Revolve",
            GuiSurfacingToolKind::SurfaceRevolve,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSurfaceRevolve),
        ),
        (
            "Plane",
            GuiSurfacingToolKind::SurfacePrimitive,
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(
                    GuiSurfacePrimitiveKind::Plane,
                ),
            ),
        ),
        (
            "Cylinder",
            GuiSurfacingToolKind::SurfacePrimitive,
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(
                    GuiSurfacePrimitiveKind::Cylinder,
                ),
            ),
        ),
        (
            "Sphere",
            GuiSurfacingToolKind::SurfacePrimitive,
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(
                    GuiSurfacePrimitiveKind::Sphere,
                ),
            ),
        ),
        (
            "Cone",
            GuiSurfacingToolKind::SurfacePrimitive,
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(
                    GuiSurfacePrimitiveKind::Cone,
                ),
            ),
        ),
        (
            "Torus",
            GuiSurfacingToolKind::SurfacePrimitive,
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(
                    GuiSurfacePrimitiveKind::Torus,
                ),
            ),
        ),
        (
            "Cube",
            GuiSurfacingToolKind::SurfacePrimitive,
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(
                    GuiSurfacePrimitiveKind::Cube,
                ),
            ),
        ),
    ]
}

pub(super) fn blend_fillet_panel_entries()
-> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 1] {
    [(
        "Round / Fillet",
        GuiSurfacingToolKind::SurfaceFillet,
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSurfaceFillet),
    )]
}

pub(super) fn surface_edit_panel_entries()
-> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 6] {
    [
        (
            "Trim",
            GuiSurfacingToolKind::TrimSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateTrimSurface),
        ),
        (
            "Untrim",
            GuiSurfacingToolKind::UntrimSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateUntrimSurface),
        ),
        (
            "Extend",
            GuiSurfacingToolKind::ExtendSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateExtendSurface),
        ),
        (
            "Align",
            GuiSurfacingToolKind::AlignSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateAlignSurface),
        ),
        (
            "Rebuild",
            GuiSurfacingToolKind::RebuildSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateRebuildSurface),
        ),
        (
            "Fair",
            GuiSurfacingToolKind::FairSurface,
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateFairSurface),
        ),
    ]
}

pub(super) fn subdivision_panel_entries()
-> [(&'static str, GuiSurfacingToolKind, GuiShellAction); 1] {
    [(
        "SubD",
        GuiSurfacingToolKind::SubdSurface,
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSubdSurface),
    )]
}

pub(super) fn shell_panel_entries() -> [(&'static str, GuiShellAction); 1] {
    [(
        "Stitch",
        GuiShellAction::Stitch(crate::GuiStitchAction::Open),
    )]
}

pub(super) fn construction_panel_entries() -> Vec<(&'static str, GuiShellAction)> {
    let mut entries: Vec<(&'static str, GuiShellAction)> = GuiConstructionPlaneMode::ALL
        .into_iter()
        .map(|mode| {
            (
                mode.label(),
                GuiShellAction::AdvancedSurfacing(
                    GuiAdvancedSurfacingAction::CreateConstructionPlane(mode),
                ),
            )
        })
        .collect();
    entries.push((
        "Construction Point",
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateConstructionPoint),
    ));
    entries.push((
        "Construction Vector",
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateConstructionVector),
    ));
    entries.push((
        "Toggle Plane",
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleConstructionPlane),
    ));
    entries.push((
        "Promote Plane",
        GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::PromoteConstructionPlane),
    ));
    entries
}

pub(super) fn transform_panel_entries() -> [(&'static str, GuiShellAction); 3] {
    [
        (
            "Center Pivot",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CenterPivot),
        ),
        (
            "Set Pivot",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::SetPivot([0.0; 3])),
        ),
        (
            "Local Axes",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleLocalAxes),
        ),
    ]
}

pub(super) fn symmetry_panel_entries() -> [(&'static str, GuiShellAction); 5] {
    [
        (
            "Symmetric Modeling",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleSymmetry),
        ),
        (
            "Symmetry Plane",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::SetSymmetryPlane(
                GuiSymmetryPlanePreset::Xz,
            )),
        ),
        (
            "Align to C-Plane",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::SetSymmetryPlane(
                GuiSymmetryPlanePreset::ActiveConstructionPlane,
            )),
        ),
        (
            "Suspend",
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay,
            ),
        ),
        (
            "Create Symmetric",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::CreateSymmetricGeometry),
        ),
    ]
}

pub(super) fn evaluate_panel_entries() -> [(&'static str, GuiShellAction); 4] {
    // Diagnostic shading (Zebra, Curvature, Draft, Isophotes, Clay AO) lives on Inspect > Analysis
    // per RIBBON-DESIGN.md; Advanced Surfaces > Evaluate keeps Isoparm, CV/Hull & Control Panel toggles.
    [
        (
            "Isoparms",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleIsoparmDisplay),
        ),
        (
            "CVs",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleCvDisplay),
        ),
        (
            "Hulls",
            GuiShellAction::AdvancedSurfacing(GuiAdvancedSurfacingAction::ToggleHullDisplay),
        ),
        (
            "Control Panel",
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::ToggleSurfacingControlPanel,
            ),
        ),
    ]
}
