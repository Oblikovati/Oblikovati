// SPDX-License-Identifier: GPL-2.0-only
//! Canonical command-ID to `GuiShellAction` dispatch table covering the Go Command Manual
//! and Unified Surfacing commands.
use crate::{
    GuiAdvancedSurfacingAction as Surf, GuiAssemblyConstraintAction, GuiAssemblyFreeMoveAction,
    GuiAssemblyJointAction, GuiAssemblyMirrorAction, GuiAssemblyPatternAction,
    GuiAssemblyPlacementAction, GuiBoundaryPatchAction, GuiCircularPatternAction, GuiCoilAction,
    GuiCombineAction, GuiCommandBarAction, GuiConstructionPlaneMode, GuiCopyComponentsAction,
    GuiCubeFace, GuiDecalAction, GuiDeleteFaceAction, GuiDeriveAction, GuiDimensionAction,
    GuiDirectEditAction, GuiDocumentTemplate, GuiDraftAction, GuiEmbossAction,
    GuiExtendSurfaceAction, GuiFreeformBoxAction, GuiFreeformPlaneAction,
    GuiFreeformQuadballAction, GuiHoleAction, GuiLoftAction, GuiMirrorAction, GuiOrientCommand,
    GuiRectangularPatternAction, GuiReplaceFaceAction, GuiRevolveAction, GuiRibAction,
    GuiRuledSurfaceAction, GuiSculptAction, GuiShellAction, GuiSketchCircularPatternAction,
    GuiSketchConstraint, GuiSketchCopyAction, GuiSketchDrivenPatternAction, GuiSketchExtendAction,
    GuiSketchMirrorAction, GuiSketchMoveAction, GuiSketchOffsetAction,
    GuiSketchProjectGeometryAction, GuiSketchRotateAction, GuiSketchScaleAction,
    GuiSketchSplitAction, GuiSketchStretchAction, GuiSketchTool, GuiSketchTrimAction,
    GuiSpatialSketchAction, GuiSplitAction, GuiStitchAction, GuiSurfacePrimitiveKind as Prim,
    GuiSurfaceTrimAction, GuiSweepAction, GuiTemplateKind, GuiTemplateUnits,
    GuiThickenOffsetAction, GuiThreadAction, GuiViewCommand, GuiWorkPlaneAction, GuiWorkPlaneMode,
};
use oblikovati_model::sketch::SketchCurveFormat;

pub(crate) fn resolve_command_id(id: &str) -> Option<GuiShellAction> {
    resolve_sketch(id)
        .or_else(|| resolve_part(id))
        .or_else(|| resolve_surface(id))
        .or_else(|| resolve_env_and_view(id))
}

/// Sketch placement tool command IDs (canonical `Sketch.*` id and its legacy ribbon alias).
const SKETCH_TOOL_IDS: &[(&str, GuiSketchTool)] = &[
    ("Sketch.Line", GuiSketchTool::Line),
    ("sketch-line", GuiSketchTool::Line),
    ("Sketch.MidpointLine", GuiSketchTool::MidpointLine),
    ("sketch-midpoint-line", GuiSketchTool::MidpointLine),
    ("Sketch.Circle", GuiSketchTool::Circle),
    ("sketch-circle", GuiSketchTool::Circle),
    ("Sketch.Circle.ThreePoint", GuiSketchTool::ThreePointCircle),
    ("sketch-three-point-circle", GuiSketchTool::ThreePointCircle),
    ("Sketch.Arc", GuiSketchTool::ThreePointArc),
    ("Sketch.ThreePointArc", GuiSketchTool::ThreePointArc),
    ("sketch-three-point-arc", GuiSketchTool::ThreePointArc),
    ("Sketch.Arc.CenterPoint", GuiSketchTool::CenterPointArc),
    ("sketch-center-arc", GuiSketchTool::CenterPointArc),
    ("Sketch.Rectangle", GuiSketchTool::Rectangle),
    ("sketch-rectangle", GuiSketchTool::Rectangle),
    ("Sketch.Rectangle.Center", GuiSketchTool::CenterRectangle),
    ("sketch-center-rectangle", GuiSketchTool::CenterRectangle),
    (
        "Sketch.Rectangle.ThreePoint",
        GuiSketchTool::ThreePointRectangle,
    ),
    (
        "sketch-three-point-rectangle",
        GuiSketchTool::ThreePointRectangle,
    ),
    (
        "Sketch.Rectangle.ThreePointCenter",
        GuiSketchTool::ThreePointCenterRectangle,
    ),
    (
        "sketch-three-point-center-rectangle",
        GuiSketchTool::ThreePointCenterRectangle,
    ),
    ("Sketch.Point", GuiSketchTool::Point),
    ("sketch-point", GuiSketchTool::Point),
    ("Sketch.Polygon", GuiSketchTool::Polygon),
    ("sketch-polygon", GuiSketchTool::Polygon),
    ("Sketch.Ellipse", GuiSketchTool::Ellipse),
    ("sketch-ellipse", GuiSketchTool::Ellipse),
    ("Sketch.Spline", GuiSketchTool::SplineInterpolation),
    (
        "sketch-spline-interpolation",
        GuiSketchTool::SplineInterpolation,
    ),
    ("Sketch.Slot", GuiSketchTool::SlotCenterToCenter),
    ("Sketch.StraightSlot", GuiSketchTool::SlotCenterToCenter),
    (
        "sketch-slot-center-to-center",
        GuiSketchTool::SlotCenterToCenter,
    ),
    ("Sketch.Slot.Arc", GuiSketchTool::SlotArc),
    ("sketch-slot-arc", GuiSketchTool::SlotArc),
    ("Sketch.Text", GuiSketchTool::Text),
    ("sketch-text", GuiSketchTool::Text),
    ("Sketch.Fillet", GuiSketchTool::Fillet),
    ("sketch-fillet", GuiSketchTool::Fillet),
    ("Sketch.Chamfer", GuiSketchTool::Chamfer),
    ("sketch-chamfer", GuiSketchTool::Chamfer),
];

/// Geometric constraint command IDs (canonical `Sketch.*` id and its `constraint-*` alias).
const SKETCH_CONSTRAINT_IDS: &[(&str, GuiSketchConstraint)] = &[
    ("Sketch.Coincident", GuiSketchConstraint::Coincident),
    ("constraint-coincident", GuiSketchConstraint::Coincident),
    ("Sketch.Collinear", GuiSketchConstraint::Collinear),
    ("constraint-collinear", GuiSketchConstraint::Collinear),
    ("Sketch.Concentric", GuiSketchConstraint::Concentric),
    ("constraint-concentric", GuiSketchConstraint::Concentric),
    ("Sketch.Equal", GuiSketchConstraint::Equal),
    ("constraint-equal", GuiSketchConstraint::Equal),
    ("Sketch.Fix", GuiSketchConstraint::Fix),
    ("constraint-fix", GuiSketchConstraint::Fix),
    ("Sketch.Horizontal", GuiSketchConstraint::Horizontal),
    ("constraint-horizontal", GuiSketchConstraint::Horizontal),
    ("Sketch.Vertical", GuiSketchConstraint::Vertical),
    ("constraint-vertical", GuiSketchConstraint::Vertical),
    ("Sketch.Parallel", GuiSketchConstraint::Parallel),
    ("constraint-parallel", GuiSketchConstraint::Parallel),
    ("Sketch.Perpendicular", GuiSketchConstraint::Perpendicular),
    (
        "constraint-perpendicular",
        GuiSketchConstraint::Perpendicular,
    ),
    ("Sketch.Tangent", GuiSketchConstraint::Tangent),
    ("constraint-tangent", GuiSketchConstraint::Tangent),
    ("Sketch.Symmetric", GuiSketchConstraint::Symmetric),
    ("constraint-symmetric", GuiSketchConstraint::Symmetric),
    ("Sketch.Smooth", GuiSketchConstraint::Smooth),
];

fn lookup_id<T: Copy>(table: &[(&str, T)], id: &str) -> Option<T> {
    table.iter().find(|(key, _)| *key == id).map(|(_, v)| *v)
}

fn resolve_sketch(id: &str) -> Option<GuiShellAction> {
    lookup_id(SKETCH_TOOL_IDS, id)
        .map(GuiShellAction::PlaceSketchTool)
        .or_else(|| lookup_id(SKETCH_CONSTRAINT_IDS, id).map(GuiShellAction::ConstrainSketch))
        .or_else(|| resolve_sketch_session(id))
        .or_else(|| resolve_sketch_modify(id))
}

fn resolve_sketch_session(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
        "Sketch.Dimension" | "dimension" => A::Dimension(GuiDimensionAction::Start),
        "Sketch.AutoDimension" => A::Dimension(GuiDimensionAction::AutoDimension(
            crate::GuiAutoDimensionAction::Start,
        )),
        "Sketch.Centerline" => A::ToggleSketchFormat(SketchCurveFormat::Centerline),
        "Sketch.Construction" => A::ToggleSketchFormat(SketchCurveFormat::Construction),
        "Sketch.Project" | "Sketch.ProjectGeometry" | "sketch-project-geometry" => {
            A::SketchProjectGeometry(GuiSketchProjectGeometryAction::Start)
        }
        "Sketch.Create2D" => A::ChooseSketchPlane,
        "Sketch.Create3D" => A::SpatialSketch(GuiSpatialSketchAction::Start),
        "Sketch.Finish" => A::FinishSketch,
        "Sketch3D.Line" => A::SpatialSketch(GuiSpatialSketchAction::StartLine),
        "Sketch3D.Finish" => A::SpatialSketch(GuiSpatialSketchAction::Finish),
        _ => return None,
    })
}

fn resolve_sketch_modify(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
        "Sketch.Trim" => A::SketchTrim(GuiSketchTrimAction::Start),
        "Sketch.Extend" => A::SketchExtend(GuiSketchExtendAction::Start),
        "Sketch.Offset" | "sketch-offset" => A::SketchOffset(GuiSketchOffsetAction::Start),
        "Sketch.Mirror" => A::SketchMirror(GuiSketchMirrorAction::Start),
        "Sketch.Move" => A::SketchMove(GuiSketchMoveAction::Start),
        "Sketch.Copy" => A::SketchCopy(GuiSketchCopyAction::Start),
        "Sketch.Rotate" => A::SketchRotate(GuiSketchRotateAction::Start),
        "Sketch.Scale" => A::SketchScale(GuiSketchScaleAction::Start),
        "Sketch.Stretch" => A::SketchStretch(GuiSketchStretchAction::Start),
        "Sketch.Split" | "sketch-split" => A::SketchSplit(GuiSketchSplitAction::Start),
        "Sketch.CircularPattern" => A::SketchCircularPattern(GuiSketchCircularPatternAction::Start),
        _ => return None,
    })
}

fn resolve_part(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
        "Create.Extrude" => A::OpenExtrude,
        "Create.Revolve" => A::Revolve(GuiRevolveAction::Open),
        "Create.Sweep" => A::Sweep(GuiSweepAction::Open),
        "Create.Loft" => A::Loft(GuiLoftAction::Open),
        "Create.Coil" => A::Coil(GuiCoilAction::Open),
        "Create.Rib" => A::Rib(GuiRibAction::Open),
        "Create.Emboss" => A::Emboss(GuiEmbossAction::Open),
        "Create.Decal" => A::Decal(GuiDecalAction::Open),
        "Modify.Hole" => A::Hole(GuiHoleAction::Open),
        "Modify.Fillet" => A::OpenFillet,
        "Modify.Chamfer" => A::OpenChamfer,
        "Modify.Shell" => A::OpenShellFeature,
        "Modify.Thread" => A::Thread(GuiThreadAction::Open),
        "Modify.Thicken" => A::ThickenOffset(GuiThickenOffsetAction::Open),
        "Modify.Draft" => A::Draft(GuiDraftAction::Open),
        "Modify.FaceOffset" => A::ThickenOffset(GuiThickenOffsetAction::Open),
        "Modify.DeleteFace" => A::DeleteFace(GuiDeleteFaceAction::Open),
        "Modify.ReplaceFace" => A::ReplaceFace(GuiReplaceFaceAction::Open),
        "Modify.MoveFace" => A::DirectEdit(GuiDirectEditAction::Open),
        "Modify.Combine" => A::Combine(GuiCombineAction::Open),
        "Modify.Split" => A::Split(GuiSplitAction::Open),
        "Modify.DirectEdit" => A::DirectEdit(GuiDirectEditAction::Open),
        "Modify.MoveBodies" => A::OpenMoveBody,
        "Modify.Mirror" => A::Mirror(GuiMirrorAction::Open),
        "Modify.RectangularPattern" => A::RectangularPattern(GuiRectangularPatternAction::Open),
        "Modify.CircularPattern" => A::CircularPattern(GuiCircularPatternAction::Open),
        "Modify.SketchDrivenPattern" => A::SketchDrivenPattern(GuiSketchDrivenPatternAction::Open),
        "WorkPlane.Offset" => A::OpenOffsetPlane,
        "WorkPlane.Midplane" => A::WorkPlane(GuiWorkPlaneAction::Start(
            GuiWorkPlaneMode::MidplaneTwoPlanes,
        )),
        "WorkPlane.ThreePoints" => {
            A::WorkPlane(GuiWorkPlaneAction::Start(GuiWorkPlaneMode::ThreePoints))
        }
        "WorkPlane.Tangent" => A::WorkPlane(GuiWorkPlaneAction::Start(
            GuiWorkPlaneMode::TangentParallelToPlane,
        )),
        "WorkPlane.NormalToAxis" => A::WorkPlane(GuiWorkPlaneAction::Start(
            GuiWorkPlaneMode::NormalToAxisThroughPoint,
        )),
        "Freeform.Box" => A::FreeformBox(GuiFreeformBoxAction::Open),
        "Freeform.Plane" => A::FreeformPlane(GuiFreeformPlaneAction::Open),
        "Freeform.QuadBall" => A::FreeformQuadball(GuiFreeformQuadballAction::Open),
        "Manage.Derive" => A::Derive(GuiDeriveAction::Open),
        _ => return None,
    })
}

fn resolve_surface(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
        "Surface.Patch" => A::BoundaryPatch(GuiBoundaryPatchAction::Open),
        "Surface.Trim" => A::SurfaceTrim(GuiSurfaceTrimAction::Open),
        "Surface.Extend" => A::ExtendSurface(GuiExtendSurfaceAction::Open),
        "Surface.Offset" => A::ThickenOffset(GuiThickenOffsetAction::Open),
        "Surface.Ruled" => A::RuledSurface(GuiRuledSurfaceAction::Open),
        "Surface.Stitch" => A::Stitch(GuiStitchAction::Open),
        "Surface.Sculpt" => A::Sculpt(GuiSculptAction::Open),
        "Surface.Skin" => A::AdvancedSurfacing(Surf::CreateSkin),
        "Surface.Rail" => A::AdvancedSurfacing(Surf::CreateRail),
        "Surface.Square" => A::AdvancedSurfacing(Surf::CreateSquare),
        "Surface.Revolve" => A::AdvancedSurfacing(Surf::CreateSurfaceRevolve),
        "Surface.Primitive.Plane" => {
            A::AdvancedSurfacing(Surf::CreateSurfacePrimitiveKind(Prim::Plane))
        }
        "Surface.Primitive.Cylinder" => {
            A::AdvancedSurfacing(Surf::CreateSurfacePrimitiveKind(Prim::Cylinder))
        }
        "Surface.Primitive.Sphere" => {
            A::AdvancedSurfacing(Surf::CreateSurfacePrimitiveKind(Prim::Sphere))
        }
        "Surface.Primitive.Cone" => {
            A::AdvancedSurfacing(Surf::CreateSurfacePrimitiveKind(Prim::Cone))
        }
        "Surface.Primitive.Torus" => {
            A::AdvancedSurfacing(Surf::CreateSurfacePrimitiveKind(Prim::Torus))
        }
        "Surface.Primitive.Cube" => {
            A::AdvancedSurfacing(Surf::CreateSurfacePrimitiveKind(Prim::Cube))
        }
        "Surface.SubD" => A::AdvancedSurfacing(Surf::CreateSubdSurface),
        "Surface.Fillet" => A::AdvancedSurfacing(Surf::CreateSurfaceFillet),
        "Surface.Untrim" => A::AdvancedSurfacing(Surf::CreateUntrimSurface),
        "Surface.Align" => A::AdvancedSurfacing(Surf::CreateAlignSurface),
        "Surface.Rebuild" => A::AdvancedSurfacing(Surf::CreateRebuildSurface),
        "Surface.Fair" => A::AdvancedSurfacing(Surf::CreateFairSurface),
        "Surface.CvCurve" => A::AdvancedSurfacing(Surf::CreateCvCurve),
        "Surface.EditPointCurve" => A::AdvancedSurfacing(Surf::CreateEditPointCurve),
        "Surface.BlendCurve" => A::AdvancedSurfacing(Surf::CreateBlendCurve),
        "Surface.KeypointCurve" => A::AdvancedSurfacing(Surf::CreateKeypointCurve),
        "Surface.CurveFillet" => A::AdvancedSurfacing(Surf::CreateCurveFillet),
        "Surface.ReverseCurve" => A::AdvancedSurfacing(Surf::ReverseCurve),
        "Surface.RebuildCurve" => A::AdvancedSurfacing(Surf::RebuildCurve),
        "Surface.FairCurve" => A::AdvancedSurfacing(Surf::FairCurve),
        "Surface.PlanarizeCurve" => A::AdvancedSurfacing(Surf::PlanarizeCurve),
        "Surface.ProjectCos" => A::AdvancedSurfacing(Surf::ProjectCos),
        "Surface.OffsetCurve" => A::AdvancedSurfacing(Surf::OffsetCurve),
        "Surface.EditCvs" => A::AdvancedSurfacing(Surf::StartEditCvs),
        "Surface.LatticeFfd" => A::AdvancedSurfacing(Surf::DeformLatticeFfd),
        "Surface.BendDeform" => A::AdvancedSurfacing(Surf::DeformBend),
        "Surface.TwistDeform" => A::AdvancedSurfacing(Surf::DeformTwist),
        "Surface.TaperDeform" => A::AdvancedSurfacing(Surf::DeformTaper),
        "Surface.StretchDeform" => A::AdvancedSurfacing(Surf::DeformStretch),
        "Surface.NurbsToMesh" => A::AdvancedSurfacing(Surf::NurbsToMesh),
        "Surface.MeshSmooth" => A::AdvancedSurfacing(Surf::MeshSmooth),
        "Surface.MeshReduce" => A::AdvancedSurfacing(Surf::MeshReduce),
        "Surface.MeshHoleFill" => A::AdvancedSurfacing(Surf::MeshHoleFill),
        "Surface.MeshOffset" => A::AdvancedSurfacing(Surf::MeshOffset),
        "Surface.FitNurbsFromMesh" => A::AdvancedSurfacing(Surf::FitNurbsFromMesh),
        "Surface.CenterPivot" => A::AdvancedSurfacing(Surf::CenterPivot),
        "Surface.LocalAxes" => A::AdvancedSurfacing(Surf::ToggleLocalAxes),
        "Surface.ConstructionPlane" => A::AdvancedSurfacing(Surf::CreateConstructionPlane(
            GuiConstructionPlaneMode::World,
        )),
        "Surface.ToggleConstructionPlane" => A::AdvancedSurfacing(Surf::ToggleConstructionPlane),
        "Surface.Symmetry" => A::AdvancedSurfacing(Surf::ToggleSymmetry),
        "Surface.RealizeMirror" => A::AdvancedSurfacing(Surf::CreateSymmetricGeometry),
        _ => return None,
    })
}

fn resolve_env_and_view(id: &str) -> Option<GuiShellAction> {
    use GuiShellAction as A;
    Some(match id {
        "Assembly.Mate"
        | "Assembly.Flush"
        | "Assembly.Angle"
        | "Assembly.Tangent"
        | "Assembly.Insert"
        | "Assembly.Symmetry"
        | "Assembly.Transitional"
        | "Assembly.Custom" => A::AssemblyConstraint(GuiAssemblyConstraintAction::OpenPlace),
        "Assembly.JointRigid"
        | "Assembly.JointRotational"
        | "Assembly.JointSlider"
        | "Assembly.JointCylindrical"
        | "Assembly.JointPlanar"
        | "Assembly.JointBall" => A::AssemblyJoint(Box::new(GuiAssemblyJointAction::OpenPlace)),
        "Assembly.Copy" => A::CopyComponents(GuiCopyComponentsAction::Open),
        "Assembly.Mirror" => A::AssemblyMirror(GuiAssemblyMirrorAction::Open),
        "Assembly.RectangularPattern" | "Assembly.CircularPattern" => {
            A::AssemblyPattern(GuiAssemblyPatternAction::Open)
        }
        "Assembly.BOM" => A::OpenAssemblyBom,
        "Assemble.FreeMove" => A::AssemblyPlacement(GuiAssemblyPlacementAction::FreeMove(
            GuiAssemblyFreeMoveAction::Start,
        )),
        "View.Home" | "view.home" | "View.Orient.Iso" => A::Home,
        "View.ZoomAll" => A::ViewCommand(GuiViewCommand::FitAll),
        "View.Previous" | "view.previous" => A::ViewCommand(GuiViewCommand::Previous),
        "View.LookAt" => A::LookAtSelection,
        "View.CommandWindow" => A::CommandBar(GuiCommandBarAction::Toggle),
        "View.Orient.Front" => orient_face(GuiCubeFace::Front),
        "View.Orient.Back" => orient_face(GuiCubeFace::Back),
        "View.Orient.Top" => orient_face(GuiCubeFace::Top),
        "View.Orient.Bottom" => orient_face(GuiCubeFace::Bottom),
        "View.Orient.Left" => orient_face(GuiCubeFace::Left),
        "View.Orient.Right" => orient_face(GuiCubeFace::Right),
        "file.save" | "File.Save" => A::Save,
        "edit.undo" | "Edit.Undo" => A::Undo,
        "edit.redo" | "Edit.Redo" => A::Redo,
        "GetStarted.NewPart" => A::NewPart,
        "GetStarted.NewAssembly" => A::CreateDocument(GuiDocumentTemplate {
            kind: GuiTemplateKind::Assembly,
            units: GuiTemplateUnits::Metric,
        }),
        "GetStarted.NewDrawing" => A::CreateDocument(GuiDocumentTemplate {
            kind: GuiTemplateKind::Drawing,
            units: GuiTemplateUnits::Metric,
        }),
        "GetStarted.NewSheetMetalPart" => A::CreateDocument(GuiDocumentTemplate {
            kind: GuiTemplateKind::SheetMetal,
            units: GuiTemplateUnits::Metric,
        }),
        _ => return None,
    })
}

fn orient_face(face: GuiCubeFace) -> GuiShellAction {
    GuiShellAction::OrientView {
        command: GuiOrientCommand::Face(face),
        fit: true,
        animate: true,
    }
}
