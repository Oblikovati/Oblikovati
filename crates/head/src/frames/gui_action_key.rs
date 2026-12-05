// SPDX-License-Identifier: GPL-2.0-only
//! Map GUI commands to viewport shortcuts.
use oblikovati_gui::GuiShellAction;
use oblikovati_viewport::ViewportKey;

pub(super) fn action_key(action: &GuiShellAction) -> Option<ViewportKey> {
    Some(match action {
        GuiShellAction::OpenInferenceScope
        | GuiShellAction::SelectInferenceGeometry(_)
        | GuiShellAction::SetInferenceScope(_)
        | GuiShellAction::SelectBlockGeometry(_)
        | GuiShellAction::CreateSketchBlock(_)
        | GuiShellAction::PlaceSketchBlock(_)
        | GuiShellAction::SketchBlock(_)
        | GuiShellAction::SketchImage(_) => {
            return None;
        }
        GuiShellAction::SetMarkingMenu(_)
        | GuiShellAction::SetMarkingMenuPreferences(..)
        | GuiShellAction::SetKeymap(_)
        | GuiShellAction::SetUiScale(_)
        | GuiShellAction::SetDocumentUnits { .. }
        | GuiShellAction::CreateDrawingBaseView(_)
        | GuiShellAction::CreateDrawingProjectedViews(_)
        | GuiShellAction::CreateDrawingAuxiliaryView(_)
        | GuiShellAction::CreateDrawingDetailView(_)
        | GuiShellAction::EditDrawingDetailProperties(_)
        | GuiShellAction::DrawingSection(_)
        | GuiShellAction::DrawingBreak(_)
        | GuiShellAction::DrawingBreakOut(_)
        | GuiShellAction::DrawingSlice(_)
        | GuiShellAction::DrawingOverlay(_)
        | GuiShellAction::DrawingCrop(_)
        | GuiShellAction::DrawingDimension(_)
        | GuiShellAction::DrawingSheet(_)
        | GuiShellAction::SetDrawingViewAlignment(_)
        | GuiShellAction::PlaceComponent { .. }
        | GuiShellAction::PlaceComponentFile { .. }
        | GuiShellAction::AssemblyPlacement(_)
        | GuiShellAction::OpenAssemblyBom
        | GuiShellAction::PreviewComponent(_)
        | GuiShellAction::PreviewComponentFile { .. }
        | GuiShellAction::PreviewDrawingBaseView(_)
        | GuiShellAction::PreviewDrawingProjectedViews(_)
        | GuiShellAction::PreviewDrawingAuxiliaryView(_)
        | GuiShellAction::SetSketchOptions(_)
        | GuiShellAction::SetDocumentSketchSettings { .. }
        | GuiShellAction::SetSketchIsolation(_)
        | GuiShellAction::SetOverlayVisibility(..)
        | GuiShellAction::ViewVisibility(..)
        | GuiShellAction::SectionView(..)
        | GuiShellAction::CopyComponents(..)
        | GuiShellAction::SetPartOptions(_)
        | GuiShellAction::LineCommand(_)
        | GuiShellAction::PrecisePoint(_)
        | GuiShellAction::PreciseTriad(_)
        | GuiShellAction::ToggleCenterPointFormat
        | GuiShellAction::SetCenterPoint { .. }
        | GuiShellAction::DeleteSketchRelation(_)
        | GuiShellAction::DismissConstraintDialog
        | GuiShellAction::DeleteContextConstraintGlyph { .. }
        | GuiShellAction::SelectSketchContextCandidate { .. }
        | GuiShellAction::SelectSketchContextDimension { .. }
        | GuiShellAction::DismissSketchContext { .. }
        | GuiShellAction::SelectContextConstraintGlyph { .. }
        | GuiShellAction::HideContextConstraintGlyph { .. }
        | GuiShellAction::SetContextConstraintGlyphs { .. }
        | GuiShellAction::ExplodeSketchContext { .. }
        | GuiShellAction::Inspect(_)
        | GuiShellAction::SketchDoctor(_)
        | GuiShellAction::SketchAcadImport(_)
        | GuiShellAction::MeasureSelectedFace { .. }
        | GuiShellAction::OpenFaceProperties { .. }
        | GuiShellAction::CloseFaceProperties
        | GuiShellAction::EditDimensionValue(_)
        | GuiShellAction::SetPromptFrequency { .. }
        | GuiShellAction::CaptureWindowPreview
        | GuiShellAction::CaptureIsometricPreview { .. }
        | GuiShellAction::Exit
        | GuiShellAction::OpenTeamWebInBrowser(_)
        | GuiShellAction::OpenDocumentFolder(_)
        | GuiShellAction::EditThemeColor { .. }
        | GuiShellAction::DuplicateTheme { .. }
        | GuiShellAction::DeleteTheme { .. }
        | GuiShellAction::SaveTheme { .. }
        | GuiShellAction::SetColorScheme(_)
        | GuiShellAction::SetTheme(_)
        | GuiShellAction::Parameter { .. }
        | GuiShellAction::SetDocumentProperty(_)
        | GuiShellAction::OpenIProperties
        | GuiShellAction::OpenModelStateTable
        | GuiShellAction::SetModelStateTable { .. }
        | GuiShellAction::VerifyModelStateTable { .. }
        | GuiShellAction::UpdatePart
        | GuiShellAction::SetSelectionMode(_)
        | GuiShellAction::OpenSelectionFilter
        | GuiShellAction::OpenHistoryBrowser
        | GuiShellAction::JumpHistoryTo { .. }
        | GuiShellAction::SetSelectionEnabled { .. }
        | GuiShellAction::MoveSelectionKind { .. }
        | GuiShellAction::ResetSelectionFilter
        | GuiShellAction::AdvancedSurfacing(_)
        | GuiShellAction::ActivateDocument(_)
        | GuiShellAction::OpenDocument(_)
        | GuiShellAction::LoadFullDocument(_)
        | GuiShellAction::OpenDeferredDrawing(_)
        | GuiShellAction::CloseDocument(_)
        | GuiShellAction::SaveDocumentAs(_)
        | GuiShellAction::SetSketchVisibility { .. }
        | GuiShellAction::SelectBrowserSketch { .. }
        | GuiShellAction::SelectBrowserBlock { .. }
        | GuiShellAction::ExplodeSketchBlock { .. }
        | GuiShellAction::SelectBrowserFeature { .. }
        | GuiShellAction::BrowserChoice { .. }
        | GuiShellAction::SetSketchLineStyle { .. }
        | GuiShellAction::EditFeature { .. }
        | GuiShellAction::OpenExtrudeEdit(_)
        | GuiShellAction::PreviewExtrudeEdit(_)
        | GuiShellAction::EditExtrudeDistance(_)
        | GuiShellAction::ClickModel { .. }
        | GuiShellAction::ContextClickModel { .. }
        | GuiShellAction::InspectFile(_)
        | GuiShellAction::KeepDocumentPicture { .. }
        | GuiShellAction::OrientView { .. }
        | GuiShellAction::SetViewProjection(_)
        | GuiShellAction::SetOrientationSelectionLock(_)
        | GuiShellAction::ViewCommand(_)
        | GuiShellAction::UpdateBodyProperties { .. }
        | GuiShellAction::AssignPartAsset { .. }
        | GuiShellAction::EditDocumentAppearance(_)
        | GuiShellAction::EditDocumentMaterial(_)
        | GuiShellAction::SetBodyAppearance { .. }
        | GuiShellAction::ClearSelectedFaceAppearance { .. }
        | GuiShellAction::ClearSelectedMixedAppearance { .. }
        | GuiShellAction::ClearSelectedBodyAppearance { .. }
        | GuiShellAction::OpenClearBodyAppearance { .. }
        | GuiShellAction::EditSketch { .. }
        | GuiShellAction::Dimension(_)
        | GuiShellAction::PreviewSketchPattern(_)
        | GuiShellAction::SketchPatternPickMode(_)
        | GuiShellAction::CreateSketchPattern(_)
        | GuiShellAction::OpenSketchPattern { .. }
        | GuiShellAction::PreviewSketchPatternEdit { .. }
        | GuiShellAction::EditSketchPattern { .. }
        | GuiShellAction::SketchMove(_)
        | GuiShellAction::SketchCopy(_)
        | GuiShellAction::SketchRotate(_)
        | GuiShellAction::SketchScale(_)
        | GuiShellAction::SketchStretch(_)
        | GuiShellAction::SetPromptMode { .. }
        | GuiShellAction::SketchChamfer(_)
        | GuiShellAction::SketchFillet(_)
        | GuiShellAction::SketchPolygon(_)
        | GuiShellAction::SketchEquationCurve(_)
        | GuiShellAction::SketchTrim(_)
        | GuiShellAction::SketchExtend(_)
        | GuiShellAction::SketchSplit(_)
        | GuiShellAction::SketchOffset(_)
        | GuiShellAction::SketchProjectGeometry(_)
        | GuiShellAction::SketchMirror(_)
        | GuiShellAction::SketchCircularPattern(_)
        | GuiShellAction::SketchCurvature(_)
        | GuiShellAction::SketchSpline(_)
        | GuiShellAction::SketchText(_)
        | GuiShellAction::SketchGeometryText(_)
        | GuiShellAction::ConstrainSketch(_)
        | GuiShellAction::PlaceSketchTool(_)
        | GuiShellAction::ToggleSketchFormat(_)
        | GuiShellAction::SketchGeometryFormat(_)
        | GuiShellAction::SketchPointsImport(_)
        | GuiShellAction::SetSketchEntityFormat(_)
        | GuiShellAction::DeleteSketchSelection
        | GuiShellAction::CreateDocument(_)
        | GuiShellAction::CreateProjectTemplate(_)
        | GuiShellAction::ProjectFile(_)
        | GuiShellAction::DrawingLayout(_)
        | GuiShellAction::NewPart
        | GuiShellAction::ChooseSketchPlane
        | GuiShellAction::ChooseSketchPlaneForExtrude
        | GuiShellAction::ShowHome
        | GuiShellAction::Recent(_)
        | GuiShellAction::ActivateWindow(_)
        | GuiShellAction::NewDocumentWindow
        | GuiShellAction::CloseDocumentWindow(_)
        | GuiShellAction::StartSketchOn(_)
        | GuiShellAction::StartSketchOnWorkPlane(_)
        | GuiShellAction::StartSketchOnSelectedFace { .. }
        | GuiShellAction::StartSketchAt { .. }
        | GuiShellAction::FinishSketch
        | GuiShellAction::OpenExtrude
        | GuiShellAction::Revolve(_)
        | GuiShellAction::Coil(_)
        | GuiShellAction::Emboss(_)
        | GuiShellAction::ContentCenterFeature(_)
        | GuiShellAction::Derive(_)
        | GuiShellAction::Rib(_)
        | GuiShellAction::Decal(_)
        | GuiShellAction::Import(_)
        | GuiShellAction::Unwrap(_)
        | GuiShellAction::Sweep(_)
        | GuiShellAction::Loft(_)
        | GuiShellAction::OpenMoveBody
        | GuiShellAction::OpenMoveBodyEdit(_)
        | GuiShellAction::SetMoveBodyPickTarget(_)
        | GuiShellAction::PreviewMoveBody(_)
        | GuiShellAction::CreateMoveBody(_)
        | GuiShellAction::OpenShellFeature
        | GuiShellAction::OpenShellEdit(_)
        | GuiShellAction::PreviewShellFeature(_)
        | GuiShellAction::CreateShellFeature(_)
        | GuiShellAction::Hole(_)
        | GuiShellAction::Slot(_)
        | GuiShellAction::Combine(_)
        | GuiShellAction::DirectEdit(_)
        | GuiShellAction::Draft(_)
        | GuiShellAction::Thread(_)
        | GuiShellAction::DeleteFace(_)
        | GuiShellAction::ReplaceFace(_)
        | GuiShellAction::ThickenOffset(_)
        | GuiShellAction::Stitch(_)
        | GuiShellAction::Split(_)
        | GuiShellAction::SurfaceTrim(_)
        | GuiShellAction::Sculpt(_)
        | GuiShellAction::Mark(_)
        | GuiShellAction::Finish(_)
        | GuiShellAction::IMate(_)
        | GuiShellAction::ExportObjects(_)
        | GuiShellAction::ExtractIFeature(_)
        | GuiShellAction::InsertIFeature(_)
        | GuiShellAction::RuledSurface(_)
        | GuiShellAction::WorkAxis(_)
        | GuiShellAction::Ucs(_)
        | GuiShellAction::SketchCoordinateSystem(_)
        | GuiShellAction::WorkPoint(_)
        | GuiShellAction::WorkPlane(_)
        | GuiShellAction::SpatialSketch(_)
        | GuiShellAction::ExtendSurface(_)
        | GuiShellAction::BoundaryPatch(_)
        | GuiShellAction::Mirror(_)
        | GuiShellAction::AssemblyConstraint(_)
        | GuiShellAction::AssemblyJoint(_)
        | GuiShellAction::AssemblyInPlace(_)
        | GuiShellAction::AssemblyMirror(_)
        | GuiShellAction::AssemblyPattern(_)
        | GuiShellAction::FitMeshFace(_)
        | GuiShellAction::Simplify(_)
        | GuiShellAction::RectangularPattern(_)
        | GuiShellAction::CircularPattern(_)
        | GuiShellAction::SketchDrivenPattern(_)
        | GuiShellAction::CopyObject(_)
        | GuiShellAction::BendPart(_)
        | GuiShellAction::FreeformBox(_)
        | GuiShellAction::FreeformSphere(_)
        | GuiShellAction::FreeformCylinder(_)
        | GuiShellAction::FreeformTorus(_)
        | GuiShellAction::FreeformQuadball(_)
        | GuiShellAction::FreeformPlane(_)
        | GuiShellAction::FreeformFace(_)
        | GuiShellAction::FreeformThicken(_)
        | GuiShellAction::FreeformFlatten(_)
        | GuiShellAction::Freeform(_)
        | GuiShellAction::RepairBodies(_)
        | GuiShellAction::Ipart(_)
        | GuiShellAction::ShapeGenerator(_)
        | GuiShellAction::FilletV2(_)
        | GuiShellAction::ChamferV2(_)
        | GuiShellAction::ShellV2(_)
        | GuiShellAction::OpenFillet
        | GuiShellAction::OpenChamfer
        | GuiShellAction::OpenFilletEdit(_)
        | GuiShellAction::OpenChamferEdit(_)
        | GuiShellAction::PreviewFilletEdit(_)
        | GuiShellAction::EditFilletRadius(_)
        | GuiShellAction::PreviewChamferEdit(_)
        | GuiShellAction::EditChamferDistance(_)
        | GuiShellAction::LookAtSelection
        | GuiShellAction::PreviewFillet(_)
        | GuiShellAction::CreateFillet(_)
        | GuiShellAction::PreviewChamfer(_)
        | GuiShellAction::CreateChamfer(_)
        | GuiShellAction::OpenOffsetPlane
        | GuiShellAction::ValidateOffsetPlane { .. }
        | GuiShellAction::CreateOffsetPlane { .. }
        | GuiShellAction::ValidateExtrudeDistance { .. }
        | GuiShellAction::PreviewExtrude(_)
        | GuiShellAction::CommitExtrudeDraft(..)
        | GuiShellAction::Extrude { .. }
        | GuiShellAction::DismissSketchPlacementFailure
        | GuiShellAction::SelectSketchHudField(_)
        | GuiShellAction::CommandBar(_)
        | GuiShellAction::Rule(_) => {
            return None;
        }
        GuiShellAction::Save => ViewportKey::Save,
        GuiShellAction::Undo => ViewportKey::Undo,
        GuiShellAction::Redo => ViewportKey::Redo,
        GuiShellAction::Home => ViewportKey::Home,
    })
}
