// SPDX-License-Identifier: GPL-2.0-only
//! Searchable command catalog for the application-bar Command Search popup.
use crate::GuiShellAction;
use crate::declarative::view_models::GuiSpatialAxis as SpatialAxis;

pub(super) struct SearchableCommand {
    pub label: &'static str,
    pub category: &'static str,
    pub keywords: &'static str,
    pub action: fn() -> GuiShellAction,
}

pub(super) const COMMANDS: &[SearchableCommand] = &[
    SearchableCommand {
        label: "Constraint Visibility",
        category: "3D Sketch > Constrain > Constraint Visibility",
        keywords: "",
        action: || {
            GuiShellAction::SpatialSketch(
                crate::GuiSpatialSketchAction::OpenConstraintVisibilityDialog,
            )
        },
    },
    SearchableCommand {
        label: "Dimension",
        category: "3D Sketch > Constrain > Dimension",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartDimension),
    },
    SearchableCommand {
        label: "Driven Dimension",
        category: "3D Sketch > Format > Driven Dimension",
        keywords: "",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::ToggleDrivenDimension)
        },
    },
    SearchableCommand {
        label: "Dimension",
        category: "Route > Constrain > Dimension",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartDimension),
    },
    SearchableCommand {
        label: "Tangent",
        category: "3D Sketch > Constrain > Tangent",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartTangent),
    },
    SearchableCommand {
        label: "Smooth (G2)",
        category: "3D Sketch > Constrain > Smooth (G2)",
        keywords: "smooth g2 curvature",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartSmooth),
    },
    SearchableCommand {
        label: "Smooth (G2)",
        category: "Sketch > Constrain > Smooth (G2)",
        keywords: "smooth g2 curvature",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Smooth),
    },
    SearchableCommand {
        label: "Tangent to Surface and Parallel to Plane",
        category: "3D Sketch > Work Features > Plane > Tangent to Surface and Parallel to Plane",
        keywords: "",
        action: || {
            GuiShellAction::WorkPlane(crate::GuiWorkPlaneAction::Start(
                crate::GuiWorkPlaneMode::TangentParallelToPlane,
            ))
        },
    },
    SearchableCommand {
        label: "Tangent to Surface and Parallel to Plane",
        category: "3D Model > Work Features > Plane > Tangent to Surface and Parallel to Plane",
        keywords: "",
        action: || {
            GuiShellAction::WorkPlane(crate::GuiWorkPlaneAction::Start(
                crate::GuiWorkPlaneMode::TangentParallelToPlane,
            ))
        },
    },
    SearchableCommand {
        label: "Coincident",
        category: "3D Sketch > Constrain > Coincident",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartCoincident),
    },
    SearchableCommand {
        label: "Coincident",
        category: "Route > Constrain > Coincident",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartCoincident),
    },
    SearchableCommand {
        label: "Coincident",
        category: "Sketch > Constrain > Coincident",
        keywords: "",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Coincident),
    },
    SearchableCommand {
        label: "Perpendicular",
        category: "3D Sketch > Constrain > Perpendicular",
        keywords: "",
        action: || {
            GuiShellAction::SpatialSketch(
                crate::GuiSpatialSketchAction::StartPerpendicularFromSearch,
            )
        },
    },
    SearchableCommand {
        label: "Perpendicular",
        category: "Route > Constrain > Perpendicular",
        keywords: "",
        action: || {
            GuiShellAction::SpatialSketch(
                crate::GuiSpatialSketchAction::StartPerpendicularFromSearch,
            )
        },
    },
    SearchableCommand {
        label: "Perpendicular",
        category: "Sketch > Constrain > Perpendicular",
        keywords: "",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Perpendicular),
    },
    SearchableCommand {
        label: "Parallel",
        category: "3D Sketch > Constrain > Parallel",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallel),
    },
    SearchableCommand {
        label: "Parallel to Line through Point",
        category: "3D Model > Work Features > Axis > Parallel to Line through Point",
        keywords: "",
        action: || {
            GuiShellAction::WorkAxis(crate::GuiWorkAxisAction::Start(
                crate::GuiWorkAxisMode::ParallelToLineThroughPoint,
            ))
        },
    },
    SearchableCommand {
        label: "Parallel to Line through Point",
        category: "3D Sketch > Work Features > Axis > Parallel to Line through Point",
        keywords: "",
        action: || {
            GuiShellAction::WorkAxis(crate::GuiWorkAxisAction::Start(
                crate::GuiWorkAxisMode::ParallelToLineThroughPoint,
            ))
        },
    },
    SearchableCommand {
        label: "X Parallel",
        category: "3D Sketch > Constrain > X Parallel",
        keywords: "parallel with x axis",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
                SpatialAxis::X,
            ))
        },
    },
    SearchableCommand {
        label: "Y Parallel",
        category: "3D Sketch > Constrain > Y Parallel",
        keywords: "parallel with y axis",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
                SpatialAxis::Y,
            ))
        },
    },
    SearchableCommand {
        label: "Z Parallel",
        category: "3D Sketch > Constrain > Z Parallel",
        keywords: "parallel with z axis",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
                SpatialAxis::Z,
            ))
        },
    },
    SearchableCommand {
        label: "XY Parallel",
        category: "3D Sketch > Constrain > XY Parallel",
        keywords: "x parallel parallel with xy plane",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
                SpatialAxis::Xy,
            ))
        },
    },
    SearchableCommand {
        label: "XZ Parallel",
        category: "3D Sketch > Constrain > XZ Parallel",
        keywords: "x parallel parallel with xz plane",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
                SpatialAxis::Xz,
            ))
        },
    },
    SearchableCommand {
        label: "YZ Parallel",
        category: "3D Sketch > Constrain > YZ Parallel",
        keywords: "y parallel parallel with yz plane",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
                SpatialAxis::Yz,
            ))
        },
    },
    SearchableCommand {
        label: "Fix",
        category: "3D Sketch > Constrain > Fix",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartFix),
    },
    SearchableCommand {
        label: "Fix",
        category: "Sketch > Constrain > Fix",
        keywords: "",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Fix),
    },
    SearchableCommand {
        label: "Equal",
        category: "3D Sketch > Constrain > Equal",
        keywords: "",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartEqualFromSearch)
        },
    },
    SearchableCommand {
        label: "Equal",
        category: "Sketch > Constrain > Equal",
        keywords: "",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Equal),
    },
    SearchableCommand {
        label: "Mirror",
        category: "3D Model > Pattern > Mirror",
        keywords: "equal",
        action: || GuiShellAction::Mirror(crate::GuiMirrorAction::Open),
    },
    SearchableCommand {
        label: "Colinear",
        category: "3D Sketch > Constrain > Colinear",
        keywords: "collinear",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartColinear),
    },
    SearchableCommand {
        label: "Colinear",
        category: "Route > Constrain > Colinear",
        keywords: "collinear",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartColinear),
    },
    SearchableCommand {
        label: "On Line or Edge",
        category: "3D Model > Work Features > Axis > On Line or Edge",
        keywords: "colinear collinear",
        action: || {
            GuiShellAction::WorkAxis(crate::GuiWorkAxisAction::Start(
                crate::GuiWorkAxisMode::OnLineOrEdge,
            ))
        },
    },
    SearchableCommand {
        label: "Coincident",
        category: "3D Sketch > Constrain > Coincident",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartCoincident),
    },
    SearchableCommand {
        label: "Coincident",
        category: "Route > Constrain > Coincident",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartCoincident),
    },
    SearchableCommand {
        label: "Coincident",
        category: "Sketch > Constrain > Coincident",
        keywords: "",
        action: || GuiShellAction::ConstrainSketch(crate::GuiSketchConstraint::Coincident),
    },
    SearchableCommand {
        label: "On Face",
        category: "3D Sketch > Constrain > On Face",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartOnFace),
    },
    SearchableCommand {
        label: "Curve On Face",
        category: "3D Sketch > Draw > Curve On Face",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartCurveOnFace),
    },
    SearchableCommand {
        label: "Include Geometry",
        category: "3D Sketch > Draw > Include Geometry",
        keywords: "project edge wireframe",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartIncludeGeometry)
        },
    },
    SearchableCommand {
        label: "Silhouette Curve",
        category: "3D Sketch > Draw > Silhouette Curve",
        keywords: "",
        action: || {
            GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::OpenSilhouetteCurve)
        },
    },
    SearchableCommand {
        label: "Equation Curve",
        category: "3D Sketch > Draw > Equation Curve",
        keywords: "parametric equation curve",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartEquationCurve),
    },
    SearchableCommand {
        label: "Equation Curve",
        category: "Sketch > Create > Line > Equation Curve",
        keywords: "parametric equation curve",
        action: || GuiShellAction::PlaceSketchTool(crate::GuiSketchTool::Line),
    },
    SearchableCommand {
        label: "ACAD",
        category: "3D Sketch > Insert > ACAD",
        keywords: "dwg autocad import drawing",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartInsertAcad),
    },
    SearchableCommand {
        label: "Spline",
        category: "3D Sketch > Draw > Spline",
        keywords: "control vertex interpolation curve",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartSpline),
    },
    SearchableCommand {
        label: "Points",
        category: "3D Sketch > Insert > Points",
        keywords: "import points excel spreadsheet",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::OpenInsertPoints),
    },
    SearchableCommand {
        label: "Construction",
        category: "3D Sketch > Format > Construction",
        keywords: "",
        action: || GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::ToggleConstruction),
    },
    SearchableCommand {
        label: "Construction Surfaces",
        category: "View > Visibility > Object Visibility > Construction Surfaces",
        keywords: "on face",
        action: || {
            GuiShellAction::SetOverlayVisibility(
                crate::GuiOverlayCategory::ConstructionSurfaces,
                true,
            )
        },
    },
    SearchableCommand {
        label: "Construction",
        category: "Sketch > Format > Construction",
        keywords: "",
        action: || {
            GuiShellAction::ToggleSketchFormat(
                crate::declarative::view_models::sketch::GuiSketchCurveFormat::Construction,
            )
        },
    },
    SearchableCommand {
        label: "Extract iFeature",
        category: "Manage > Author",
        keywords: "",
        action: || GuiShellAction::ExtractIFeature(crate::GuiExtractIFeatureAction::Open),
    },
    SearchableCommand {
        label: "Insert iFeature",
        category: "3D Model > Manage > Insert",
        keywords: "",
        action: || GuiShellAction::InsertIFeature(crate::GuiInsertIFeatureAction::Open),
    },
    SearchableCommand {
        label: "Boss_round",
        category: "3D Model > Manage > Insert > Catalog",
        keywords: "",
        action: || {
            GuiShellAction::InsertIFeature(crate::GuiInsertIFeatureAction::OpenCatalog(
                "Boss_round".to_owned(),
            ))
        },
    },
    SearchableCommand {
        label: "iMate",
        category: "Manage > Author",
        keywords: "",
        action: || GuiShellAction::IMate(crate::GuiIMateAction::Open),
    },
    SearchableCommand {
        label: "Extrude",
        category: "3D Model > Create",
        keywords: "",
        action: || GuiShellAction::OpenExtrude,
    },
    SearchableCommand {
        label: "Revolve",
        category: "3D Model > Create",
        keywords: "",
        action: || GuiShellAction::Revolve(crate::GuiRevolveAction::Open),
    },
    SearchableCommand {
        label: "Sweep",
        category: "3D Model > Create",
        keywords: "",
        action: || GuiShellAction::Sweep(crate::GuiSweepAction::Open),
    },
    SearchableCommand {
        label: "Loft",
        category: "3D Model > Create",
        keywords: "",
        action: || GuiShellAction::Loft(crate::GuiLoftAction::Open),
    },
    SearchableCommand {
        label: "Hole",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::Hole(crate::GuiHoleAction::Open),
    },
    SearchableCommand {
        label: "Fillet",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::OpenFillet,
    },
    SearchableCommand {
        label: "Chamfer",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::OpenChamfer,
    },
    SearchableCommand {
        label: "Shell",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::OpenShellFeature,
    },
    SearchableCommand {
        label: "Bend Part",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::BendPart(crate::GuiBendPartAction::Open),
    },
    SearchableCommand {
        label: "Copy Object",
        category: "3D Model > Modify",
        keywords: "",
        action: || GuiShellAction::CopyObject(crate::GuiCopyObjectAction::Open),
    },
    SearchableCommand {
        label: "Derive",
        category: "Manage > Insert",
        keywords: "",
        action: || GuiShellAction::Derive(crate::GuiDeriveAction::Open),
    },
    SearchableCommand {
        label: "Save",
        category: "File",
        keywords: "",
        action: || GuiShellAction::Save,
    },
];
