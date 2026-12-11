// SPDX-License-Identifier: GPL-2.0-only
//! Mapping from shell actions, sketch tools, and constraints to ribbon icon glyphs.
use super::IconGlyph;
use crate::{GuiShellAction, GuiSketchConstraint, GuiSketchTool};

pub(crate) fn action_glyph(action: &GuiShellAction) -> Option<IconGlyph> {
    Some(match action {
        GuiShellAction::NewPart => IconGlyph::NewPart,
        GuiShellAction::NewDocumentWindow => IconGlyph::NewWindow,
        GuiShellAction::DeleteSketchSelection => IconGlyph::Delete,
        GuiShellAction::SketchMove(crate::GuiSketchMoveAction::Start)
        | GuiShellAction::SpatialSketch(
            crate::GuiSpatialSketchAction::StartTransform
            | crate::GuiSpatialSketchAction::RepeatTransform,
        ) => IconGlyph::Move,
        GuiShellAction::SketchCopy(crate::GuiSketchCopyAction::Start) => IconGlyph::Copy,
        GuiShellAction::SketchRotate(crate::GuiSketchRotateAction::Start) => IconGlyph::Rotate,
        GuiShellAction::SketchCircularPattern(crate::GuiSketchCircularPatternAction::Start) => {
            IconGlyph::CircularPattern
        }
        GuiShellAction::SketchScale(crate::GuiSketchScaleAction::Start) => IconGlyph::Scale,
        GuiShellAction::SketchStretch(crate::GuiSketchStretchAction::Start) => IconGlyph::Stretch,
        GuiShellAction::SketchOffset(crate::GuiSketchOffsetAction::Start) => IconGlyph::Offset,
        GuiShellAction::SketchProjectGeometry(
            crate::GuiSketchProjectGeometryAction::Start
            | crate::GuiSketchProjectGeometryAction::ProjectCutEdges
            | crate::GuiSketchProjectGeometryAction::ProjectDwgGeometry,
        ) => IconGlyph::ProjectGeometry,
        GuiShellAction::AssemblyPlacement(crate::GuiAssemblyPlacementAction::FreeMove(_)) => {
            IconGlyph::FreeMove
        }
        GuiShellAction::AssemblyInPlace(crate::GuiAssemblyInPlaceAction::Open) => {
            IconGlyph::CreateInPlaceComponent
        }
        GuiShellAction::AssemblyInPlace(
            crate::GuiAssemblyInPlaceAction::ReturnToParent
            | crate::GuiAssemblyInPlaceAction::ReturnToTop,
        ) => IconGlyph::FinishSketch,
        GuiShellAction::SketchTrim(crate::GuiSketchTrimAction::Start)
        | GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartTrim) => {
            IconGlyph::Trim
        }
        GuiShellAction::ChooseSketchPlane => IconGlyph::CreateSketch,
        GuiShellAction::FinishSketch => IconGlyph::FinishSketch,
        GuiShellAction::PlaceSketchTool(tool) => tool_glyph(*tool),
        GuiShellAction::ConstrainSketch(constraint) => constraint_glyph(*constraint),
        GuiShellAction::Dimension(crate::GuiDimensionAction::Start)
        | GuiShellAction::SpatialSketch(
            crate::GuiSpatialSketchAction::StartDimension
            | crate::GuiSpatialSketchAction::ToggleDrivenDimension,
        ) => IconGlyph::Dimension,
        GuiShellAction::Dimension(crate::GuiDimensionAction::AutoDimension(
            crate::GuiAutoDimensionAction::Start,
        )) => IconGlyph::AutoDimension,
        GuiShellAction::Inspect(crate::GuiInspectAction::StartMeasure) => IconGlyph::Measure,
        GuiShellAction::Home => IconGlyph::Home,
        GuiShellAction::Save => IconGlyph::Save,
        GuiShellAction::UpdatePart => IconGlyph::Update,
        GuiShellAction::OpenIProperties => IconGlyph::Preferences,
        GuiShellAction::Undo => IconGlyph::Undo,
        GuiShellAction::Redo => IconGlyph::Redo,
        GuiShellAction::OpenShellFeature => IconGlyph::Shell,
        GuiShellAction::Split(crate::GuiSplitAction::Open)
        | GuiShellAction::SketchSplit(crate::GuiSketchSplitAction::Start)
        | GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartSplit) => {
            IconGlyph::Split
        }
        GuiShellAction::Revolve(crate::GuiRevolveAction::Open) => IconGlyph::Revolve,
        GuiShellAction::Sweep(crate::GuiSweepAction::Open) => IconGlyph::Sweep,
        GuiShellAction::Loft(crate::GuiLoftAction::Open) => IconGlyph::Loft,
        GuiShellAction::Coil(crate::GuiCoilAction::Open) => IconGlyph::Coil,
        GuiShellAction::Emboss(crate::GuiEmbossAction::Open) => IconGlyph::Emboss,
        GuiShellAction::Rib(crate::GuiRibAction::Open) => IconGlyph::Rib,
        GuiShellAction::Decal(crate::GuiDecalAction::Open) => IconGlyph::Decal,
        GuiShellAction::Import(crate::GuiImportAction::Open) => IconGlyph::Import,
        GuiShellAction::Unwrap(crate::GuiUnwrapAction::Open) => IconGlyph::Unwrap,
        GuiShellAction::BoundaryPatch(crate::GuiBoundaryPatchAction::Open) => {
            IconGlyph::BoundaryPatch
        }
        GuiShellAction::RectangularPattern(crate::GuiRectangularPatternAction::Open)
        | GuiShellAction::AssemblyPattern(crate::GuiAssemblyPatternAction::Open) => {
            IconGlyph::RectangularPattern
        }
        GuiShellAction::ContentCenterFeature(crate::GuiContentCenterAction::Open) => {
            IconGlyph::Feature
        }
        GuiShellAction::Derive(crate::GuiDeriveAction::Open) => IconGlyph::Derive,
        GuiShellAction::ExtendSurface(crate::GuiExtendSurfaceAction::Open)
        | GuiShellAction::SketchExtend(crate::GuiSketchExtendAction::Start)
        | GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartExtend) => {
            IconGlyph::ExtendSurface
        }
        GuiShellAction::RuledSurface(crate::GuiRuledSurfaceAction::Open) => IconGlyph::RuledSurface,
        GuiShellAction::Stitch(crate::GuiStitchAction::Open) => IconGlyph::Stitch,
        GuiShellAction::ThickenOffset(crate::GuiThickenOffsetAction::Open) => {
            IconGlyph::FreeformThicken
        }
        GuiShellAction::Sculpt(crate::GuiSculptAction::Open) => IconGlyph::Sculpt,
        GuiShellAction::CircularPattern(crate::GuiCircularPatternAction::Open) => {
            IconGlyph::CircularPattern
        }
        GuiShellAction::Mirror(crate::GuiMirrorAction::Open)
        | GuiShellAction::AssemblyMirror(crate::GuiAssemblyMirrorAction::Open)
        | GuiShellAction::SketchMirror(crate::GuiSketchMirrorAction::Start)
        | GuiShellAction::SpatialSketch(
            crate::GuiSpatialSketchAction::StartMirror
            | crate::GuiSpatialSketchAction::RepeatMirror,
        ) => IconGlyph::Mirror,
        GuiShellAction::FitMeshFace(crate::GuiFitMeshFaceAction::Open) => IconGlyph::FitMeshFace,
        GuiShellAction::SketchDrivenPattern(crate::GuiSketchDrivenPatternAction::Open) => {
            IconGlyph::SketchDrivenPattern
        }
        GuiShellAction::FreeformBox(crate::GuiFreeformBoxAction::Open) => IconGlyph::FreeformBox,
        GuiShellAction::FreeformSphere(crate::GuiFreeformSphereAction::Open) => {
            IconGlyph::FreeformSphere
        }
        GuiShellAction::FreeformCylinder(crate::GuiFreeformCylinderAction::Open) => {
            IconGlyph::FreeformCylinder
        }
        GuiShellAction::FreeformTorus(crate::GuiFreeformTorusAction::Open) => {
            IconGlyph::FreeformTorus
        }
        GuiShellAction::FreeformQuadball(crate::GuiFreeformQuadballAction::Open) => {
            IconGlyph::FreeformQuadball
        }
        GuiShellAction::FreeformPlane(crate::GuiFreeformPlaneAction::Open) => {
            IconGlyph::FreeformPlane
        }
        GuiShellAction::FreeformFace(crate::GuiFreeformFaceAction::Open) => IconGlyph::FreeformFace,
        GuiShellAction::FreeformFlatten(crate::GuiFreeformFlattenAction::Open) => {
            IconGlyph::FreeformFlatten
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::ToggleSmooth) => {
            IconGlyph::FreeformToggleSmooth
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::ToggleTranslucent) => {
            IconGlyph::FreeformToggleTranslucent
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::ToggleSelectThrough) => {
            IconGlyph::FreeformSelectThrough
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenEditForm) => {
            IconGlyph::FreeformEditForm
        }
        GuiShellAction::Freeform(
            crate::GuiFreeformAction::OpenCrease | crate::GuiFreeformAction::OpenUncrease,
        ) => IconGlyph::FreeformCreaseEdges,
        GuiShellAction::FreeformThicken(crate::GuiFreeformThickenAction::Open) => {
            IconGlyph::FreeformThicken
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenBridge) => IconGlyph::FreeformBridge,
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenMergeEdges) => {
            IconGlyph::FreeformMergeEdges
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenSymmetry) => {
            IconGlyph::FreeformSymmetry
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::Subdivide(
            crate::GuiFreeformSubdivideAction::Open,
        )) => IconGlyph::FreeformSubdivide,
        GuiShellAction::Freeform(crate::GuiFreeformAction::MatchEdge(
            crate::GuiFreeformMatchEdgeAction::Open,
        )) => IconGlyph::FreeformMatchEdge,
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenWeldVertices) => {
            IconGlyph::FreeformWeldVertices
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenMakeUniform) => {
            IconGlyph::FreeformMakeUniform
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::OpenAlignForm) => {
            IconGlyph::FreeformAlignForm
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::Mirror(
            crate::GuiFreeformMirrorAction::Open,
        )) => IconGlyph::FreeformMirror,
        GuiShellAction::Freeform(crate::GuiFreeformAction::Finish) => IconGlyph::FinishSketch,
        GuiShellAction::Freeform(crate::GuiFreeformAction::AddDistance(
            crate::GuiFreeformAddDistanceAction::Open,
        )) => IconGlyph::FreeformAddDistance,
        GuiShellAction::Freeform(crate::GuiFreeformAction::Convert(
            crate::GuiFreeformConvertAction::Open,
        ))
        | GuiShellAction::Freeform(crate::GuiFreeformAction::ConvertToNurbs) => {
            IconGlyph::FreeformConvert
        }
        GuiShellAction::Freeform(crate::GuiFreeformAction::InsertEdge(
            crate::GuiFreeformInsertEdgeAction::Open,
        )) => IconGlyph::FreeformInsertEdge,
        GuiShellAction::IMate(crate::GuiIMateAction::Open) => IconGlyph::IMate,
        GuiShellAction::RepairBodies(crate::GuiRepairBodiesAction::Open) => IconGlyph::RepairBodies,
        GuiShellAction::RepairBodies(crate::GuiRepairBodiesAction::FinishRepair) => {
            IconGlyph::FinishSketch
        }
        GuiShellAction::Finish(crate::GuiFinishAction::Open) => IconGlyph::Finish,
        GuiShellAction::Simplify(crate::GuiSimplifyAction::Open) => IconGlyph::Simplify,
        GuiShellAction::ExportObjects(crate::GuiExportObjectsAction::Open) => {
            IconGlyph::ExportObjects
        }
        GuiShellAction::ExtractIFeature(crate::GuiExtractIFeatureAction::Open) => {
            IconGlyph::ExtractIFeature
        }
        GuiShellAction::InsertIFeature(crate::GuiInsertIFeatureAction::Open) => {
            IconGlyph::InsertIFeature
        }
        GuiShellAction::ShapeGenerator(crate::GuiShapeGeneratorAction::EnterEnvironment) => {
            IconGlyph::ShapeGenerator
        }
        GuiShellAction::ShapeGenerator(crate::GuiShapeGeneratorAction::FinishAnalysis) => {
            IconGlyph::FinishSketch
        }
        GuiShellAction::ShapeGenerator(
            crate::GuiShapeGeneratorAction::OpenSettings
            | crate::GuiShapeGeneratorAction::OpenMeshSettings,
        ) => IconGlyph::Preferences,
        GuiShellAction::ShapeGenerator(
            crate::GuiShapeGeneratorAction::OpenPreserveRegion
            | crate::GuiShapeGeneratorAction::OpenSymmetryPlane,
        ) => IconGlyph::WorkPlane,
        GuiShellAction::ShapeGenerator(
            crate::GuiShapeGeneratorAction::OpenFixedConstraint
            | crate::GuiShapeGeneratorAction::OpenFrictionlessConstraint
            | crate::GuiShapeGeneratorAction::OpenPinConstraint,
        ) => IconGlyph::Fix,
        GuiShellAction::ShapeGenerator(
            crate::GuiShapeGeneratorAction::OpenForce
            | crate::GuiShapeGeneratorAction::OpenPressure
            | crate::GuiShapeGeneratorAction::OpenGravity
            | crate::GuiShapeGeneratorAction::OpenMoment
            | crate::GuiShapeGeneratorAction::OpenBearingLoad,
        ) => IconGlyph::Move,
        GuiShellAction::ShapeGenerator(
            crate::GuiShapeGeneratorAction::ToggleMeshView
            | crate::GuiShapeGeneratorAction::OpenGenerateShape,
        ) => IconGlyph::ShapeGenerator,
        GuiShellAction::ShapeGenerator(crate::GuiShapeGeneratorAction::OpenPromoteShape) => {
            IconGlyph::InsertModel
        }
        GuiShellAction::ShapeGenerator(crate::GuiShapeGeneratorAction::OpenReport) => {
            IconGlyph::Annotation
        }
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartLine) => IconGlyph::Line,
        GuiShellAction::SpatialSketch(
            crate::GuiSpatialSketchAction::StartPoint
            | crate::GuiSpatialSketchAction::RepeatPoint
            | crate::GuiSpatialSketchAction::OpenInsertPoints,
        )
        | GuiShellAction::SketchPointsImport(crate::GuiSketchPointsImportAction::Open) => {
            IconGlyph::Point
        }
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::ToggleCenterPointMode) => {
            IconGlyph::CenterPoint
        }
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartArcThreePoint) => {
            IconGlyph::Arc
        }
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartArcCenterPoint) => {
            IconGlyph::CenterPointArc
        }
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartBend) => {
            IconGlyph::SketchFillet
        }
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::OpenHelicalCurve) => {
            IconGlyph::Coil
        }
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartInsertAcad)
        | GuiShellAction::SketchAcadImport(_)
        | GuiShellAction::SketchImage(_) => IconGlyph::InsertImage,
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::Finish) => {
            IconGlyph::FinishSketch
        }
        GuiShellAction::SpatialSketch(
            crate::GuiSpatialSketchAction::ToggleConstruction
            | crate::GuiSpatialSketchAction::ToggleSelectedArcConstruction,
        ) => IconGlyph::Construction,
        GuiShellAction::SpatialSketch(
            crate::GuiSpatialSketchAction::StartCoincident
            | crate::GuiSpatialSketchAction::StartShowConstraints
            | crate::GuiSpatialSketchAction::ToggleSnapObject(_)
            | crate::GuiSpatialSketchAction::ToggleInferConstraints(_)
            | crate::GuiSpatialSketchAction::ToggleShowConstraints(_),
        ) => IconGlyph::Coincident,
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartColinear) => {
            IconGlyph::Collinear
        }
        GuiShellAction::SpatialSketch(
            crate::GuiSpatialSketchAction::StartEqual
            | crate::GuiSpatialSketchAction::StartEqualFromSearch,
        ) => IconGlyph::Equal,
        GuiShellAction::SpatialSketch(
            crate::GuiSpatialSketchAction::StartFix
            | crate::GuiSpatialSketchAction::ApplyFixToSelected,
        ) => IconGlyph::Fix,
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallel) => {
            IconGlyph::Parallel
        }
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
            crate::declarative::view_models::GuiSpatialAxis::X,
        )) => IconGlyph::ParallelX,
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
            crate::declarative::view_models::GuiSpatialAxis::Y,
        )) => IconGlyph::ParallelY,
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
            crate::declarative::view_models::GuiSpatialAxis::Z,
        )) => IconGlyph::ParallelZ,
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
            crate::declarative::view_models::GuiSpatialAxis::Xy,
        )) => IconGlyph::ParallelXy,
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
            crate::declarative::view_models::GuiSpatialAxis::Xz,
        )) => IconGlyph::ParallelXz,
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartParallelAxis(
            crate::declarative::view_models::GuiSpatialAxis::Yz,
        )) => IconGlyph::ParallelYz,
        GuiShellAction::SpatialSketch(
            crate::GuiSpatialSketchAction::StartPerpendicular
            | crate::GuiSpatialSketchAction::StartPerpendicularFromSearch,
        ) => IconGlyph::Perpendicular,
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartTangent) => {
            IconGlyph::Tangent
        }
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartSmooth) => {
            IconGlyph::Smooth
        }
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartOnFace) => {
            IconGlyph::OnFace
        }
        GuiShellAction::SpatialSketch(
            crate::GuiSpatialSketchAction::StartCurveOnFace
            | crate::GuiSpatialSketchAction::StartIntersectionCurve
            | crate::GuiSpatialSketchAction::OpenSilhouetteCurve,
        ) => IconGlyph::OnCurve,
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartProjectToSurface) => {
            IconGlyph::ProjectGeometry
        }
        GuiShellAction::SpatialSketch(crate::GuiSpatialSketchAction::StartEquationCurve) => {
            IconGlyph::OnCurve
        }
        GuiShellAction::SpatialSketch(
            crate::GuiSpatialSketchAction::StartSpline
            | crate::GuiSpatialSketchAction::StartInterpolationSpline,
        ) => IconGlyph::SplineInterpolation,
        GuiShellAction::AdvancedSurfacing(action) => match action {
            crate::GuiAdvancedSurfacingAction::SetPickFilter(_)
            | crate::GuiAdvancedSurfacingAction::ClearSelection
            | crate::GuiAdvancedSurfacingAction::SetSurfacingPickMode(_)
            | crate::GuiAdvancedSurfacingAction::AddSurfacingPickCandidate(_)
            | crate::GuiAdvancedSurfacingAction::ClearSurfacingPicks => IconGlyph::Select,
            crate::GuiAdvancedSurfacingAction::CreateConstructionPlane(_)
            | crate::GuiAdvancedSurfacingAction::CreateConstructionPoint
            | crate::GuiAdvancedSurfacingAction::CreateConstructionVector
            | crate::GuiAdvancedSurfacingAction::ToggleConstructionPlane
            | crate::GuiAdvancedSurfacingAction::PromoteConstructionPlane => IconGlyph::WorkPlane,
            crate::GuiAdvancedSurfacingAction::SetWorkspaceEnabled(_)
            | crate::GuiAdvancedSurfacingAction::CreateSkin
            | crate::GuiAdvancedSurfacingAction::CreateRail
            | crate::GuiAdvancedSurfacingAction::CreateSquare
            | crate::GuiAdvancedSurfacingAction::CreateSurfaceRevolve
            | crate::GuiAdvancedSurfacingAction::CreateSurfacePrimitive
            | crate::GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(_)
            | crate::GuiAdvancedSurfacingAction::CreateSurfaceFillet
            | crate::GuiAdvancedSurfacingAction::CreateTrimSurface
            | crate::GuiAdvancedSurfacingAction::CreateUntrimSurface
            | crate::GuiAdvancedSurfacingAction::CreateExtendSurface
            | crate::GuiAdvancedSurfacingAction::CreateAlignSurface
            | crate::GuiAdvancedSurfacingAction::CreateRebuildSurface
            | crate::GuiAdvancedSurfacingAction::CreateFairSurface
            | crate::GuiAdvancedSurfacingAction::CreateSubdSurface
            | crate::GuiAdvancedSurfacingAction::StartEditCvs
            | crate::GuiAdvancedSurfacingAction::CommitCvSculpt { .. }
            | crate::GuiAdvancedSurfacingAction::DragSelectedCv { .. }
            | crate::GuiAdvancedSurfacingAction::EditSurfacingFeature(_)
            | crate::GuiAdvancedSurfacingAction::SetSurfacingToolParam { .. }
            | crate::GuiAdvancedSurfacingAction::SetSurfacingParamExpression { .. }
            | crate::GuiAdvancedSurfacingAction::AcceptSurfacingTool
            | crate::GuiAdvancedSurfacingAction::ApplyAndNewSurfacingTool
            | crate::GuiAdvancedSurfacingAction::CancelSurfacingTool
            | crate::GuiAdvancedSurfacingAction::ToggleBrowserLayerVisibility(_)
            | crate::GuiAdvancedSurfacingAction::CycleBrowserLayerLock(_)
            | crate::GuiAdvancedSurfacingAction::CenterPivot
            | crate::GuiAdvancedSurfacingAction::SetPivot(_)
            | crate::GuiAdvancedSurfacingAction::ToggleLocalAxes => IconGlyph::RuledSurface,
            crate::GuiAdvancedSurfacingAction::ToggleSymmetry
            | crate::GuiAdvancedSurfacingAction::SetSymmetryOptionsOpen(_)
            | crate::GuiAdvancedSurfacingAction::ToggleSuspendSymmetryDisplay
            | crate::GuiAdvancedSurfacingAction::SetSymmetryPlane(_)
            | crate::GuiAdvancedSurfacingAction::CreateSymmetricGeometry => IconGlyph::Mirror,
            crate::GuiAdvancedSurfacingAction::ToggleIsoparmDisplay
            | crate::GuiAdvancedSurfacingAction::SetIsoparmDisplaySpans(_)
            | crate::GuiAdvancedSurfacingAction::ToggleSurfacingControlPanel
            | crate::GuiAdvancedSurfacingAction::SetSurfacingControlPanelOpen(_)
            | crate::GuiAdvancedSurfacingAction::ToggleCvDisplay
            | crate::GuiAdvancedSurfacingAction::ToggleHullDisplay
            | crate::GuiAdvancedSurfacingAction::CreateCvCurve
            | crate::GuiAdvancedSurfacingAction::CreateEditPointCurve
            | crate::GuiAdvancedSurfacingAction::AddCurvePointCoordinate { .. }
            | crate::GuiAdvancedSurfacingAction::UndoLastCurvePoint
            | crate::GuiAdvancedSurfacingAction::CreateBlendCurve
            | crate::GuiAdvancedSurfacingAction::CreateKeypointCurve
            | crate::GuiAdvancedSurfacingAction::CreateCurveFillet
            | crate::GuiAdvancedSurfacingAction::ReverseCurve
            | crate::GuiAdvancedSurfacingAction::RebuildCurve
            | crate::GuiAdvancedSurfacingAction::FairCurve
            | crate::GuiAdvancedSurfacingAction::PlanarizeCurve
            | crate::GuiAdvancedSurfacingAction::ProjectCos
            | crate::GuiAdvancedSurfacingAction::OffsetCurve => IconGlyph::SplineInterpolation,
            crate::GuiAdvancedSurfacingAction::DeformLatticeFfd
            | crate::GuiAdvancedSurfacingAction::DeformBend
            | crate::GuiAdvancedSurfacingAction::DeformTwist
            | crate::GuiAdvancedSurfacingAction::DeformTaper
            | crate::GuiAdvancedSurfacingAction::DeformStretch
            | crate::GuiAdvancedSurfacingAction::NurbsToMesh
            | crate::GuiAdvancedSurfacingAction::MeshSmooth
            | crate::GuiAdvancedSurfacingAction::MeshReduce
            | crate::GuiAdvancedSurfacingAction::MeshHoleFill
            | crate::GuiAdvancedSurfacingAction::MeshOffset
            | crate::GuiAdvancedSurfacingAction::FitNurbsFromMesh => IconGlyph::RuledSurface,
            crate::GuiAdvancedSurfacingAction::SetDiagnosticShader(Some(
                crate::GuiDiagnosticShaderMode::Zebra,
            ))
            | crate::GuiAdvancedSurfacingAction::SetDiagnosticShaderParams(_)
            | crate::GuiAdvancedSurfacingAction::ApplyDiagnosticShaderPreset(_) => IconGlyph::Zebra,
            crate::GuiAdvancedSurfacingAction::SetDiagnosticShader(_)
            | crate::GuiAdvancedSurfacingAction::ToggleCurvatureComb => IconGlyph::SurfaceAnalysis,
        },
        _ => return None,
    })
}

fn tool_glyph(tool: GuiSketchTool) -> IconGlyph {
    match tool {
        GuiSketchTool::Line => IconGlyph::Line,
        GuiSketchTool::MidpointLine => IconGlyph::MidpointLine,
        GuiSketchTool::Rectangle => IconGlyph::Rectangle,
        GuiSketchTool::CenterRectangle => IconGlyph::CenterRectangle,
        GuiSketchTool::ThreePointRectangle => IconGlyph::ThreePointRectangle,
        GuiSketchTool::ThreePointCenterRectangle => IconGlyph::ThreePointCenterRectangle,
        GuiSketchTool::Circle | GuiSketchTool::ThreePointCircle | GuiSketchTool::TangentCircle => {
            IconGlyph::Circle
        }
        GuiSketchTool::CenterPointArc => IconGlyph::CenterPointArc,
        GuiSketchTool::ThreePointArc | GuiSketchTool::TangentArc => IconGlyph::Arc,
        GuiSketchTool::Point => IconGlyph::Point,
        GuiSketchTool::Ellipse => IconGlyph::Ellipse,
        GuiSketchTool::Polygon => IconGlyph::Polygon,
        GuiSketchTool::SlotCenterToCenter => IconGlyph::SlotCenterToCenter,
        GuiSketchTool::SlotOverall => IconGlyph::SlotOverall,
        GuiSketchTool::SlotCenterPoint => IconGlyph::SlotCenterPoint,
        GuiSketchTool::SlotArc => IconGlyph::SlotArc,
        GuiSketchTool::SlotCenterPointArc => IconGlyph::SlotCenterPointArc,
        GuiSketchTool::SplineInterpolation | GuiSketchTool::SplineControlVertex => {
            IconGlyph::SplineInterpolation
        }
        GuiSketchTool::BridgeCurve => IconGlyph::BridgeCurve,
        GuiSketchTool::Fillet => IconGlyph::SketchFillet,
        GuiSketchTool::Chamfer => IconGlyph::SketchChamfer,
        GuiSketchTool::Text | GuiSketchTool::GeometryText => IconGlyph::SketchText,
        GuiSketchTool::EquationCurve => IconGlyph::OnCurve,
    }
}

fn constraint_glyph(constraint: GuiSketchConstraint) -> IconGlyph {
    match constraint {
        GuiSketchConstraint::Horizontal => IconGlyph::Horizontal,
        GuiSketchConstraint::Vertical => IconGlyph::Vertical,
        GuiSketchConstraint::Coincident => IconGlyph::Coincident,
        GuiSketchConstraint::Fix => IconGlyph::Fix,
        GuiSketchConstraint::Parallel => IconGlyph::Parallel,
        GuiSketchConstraint::Perpendicular => IconGlyph::Perpendicular,
        GuiSketchConstraint::Collinear => IconGlyph::Collinear,
        GuiSketchConstraint::Equal => IconGlyph::Equal,
        GuiSketchConstraint::Concentric => IconGlyph::Concentric,
        GuiSketchConstraint::Tangent => IconGlyph::Tangent,
        GuiSketchConstraint::Symmetric => IconGlyph::Symmetric,
        GuiSketchConstraint::Smooth => IconGlyph::Smooth,
    }
}
