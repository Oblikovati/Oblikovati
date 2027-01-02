// SPDX-License-Identifier: GPL-2.0-only
//! Compile-time exhaustiveness guard for `ActionDomain::of`.

use super::*;

/// Compile-time exhaustiveness guard: adding a new `GuiShellAction` must update `ActionDomain`.
#[allow(dead_code)]
fn assert_exhaustive(action: &Action) {
    match action {
        Action::Command(_)
        | Action::RunCommand(_)
        | Action::RunAddInRow(_)
        | Action::Undo
        | Action::Redo
        | Action::Home
        | Action::OpenHistoryBrowser
        | Action::JumpHistoryTo { .. }
        | Action::SetMarkingMenu(_)
        | Action::SetMarkingMenuPreferences(..)
        | Action::SetKeymap(_)
        | Action::SetUiScale(_)
        | Action::SetPromptFrequency { .. }
        | Action::SetSketchOptions(_)
        | Action::SetPartOptions(_)
        | Action::SetTheme(_)
        | Action::EditThemeColor { .. }
        | Action::DuplicateTheme { .. }
        | Action::DeleteTheme { .. }
        | Action::SaveTheme { .. }
        | Action::SetColorScheme(_)
        | Action::OpenTeamWebInBrowser(_)
        | Action::OpenDocumentFolder(_)
        | Action::ActivateDocument(_)
        | Action::CloseDocument(_)
        | Action::OpenDocument(_)
        | Action::LoadFullDocument(_)
        | Action::OpenDeferredDrawing(_)
        | Action::SaveDocumentAs(_)
        | Action::InspectFile(_)
        | Action::KeepDocumentPicture { .. }
        | Action::SetDocumentProperty(_)
        | Action::OpenIProperties
        | Action::NewPart
        | Action::CreateDocument(_)
        | Action::CreateProjectTemplate(_)
        | Action::ChooseLayoutComponent(_)
        | Action::LayoutComponent(_)
        | Action::OpenProject(_)
        | Action::CreateProject(_)
        | Action::SaveProject(_)
        | Action::ReadProjectTemplates
        | Action::Recent(_)
        | Action::Save
        | Action::CaptureWindowPreview
        | Action::CaptureIsometricPreview { .. }
        | Action::Exit
        | Action::ShowHome
        | Action::ActivateWindow(_)
        | Action::NewDocumentWindow
        | Action::CloseDocumentWindow(_)
        | Action::ArrangeWindows(_)
        | Action::SetOverlayVisibility(..)
        | Action::OrientView { .. }
        | Action::SetViewProjection(_)
        | Action::SetOrientationSelectionLock(_)
        | Action::ViewCommand(_)
        | Action::ClickModel { .. }
        | Action::ContextClickModel { .. }
        | Action::LookAtSelection
        | Action::SectionView(_)
        | Action::SetSelectionMode(_)
        | Action::OpenSelectionFilter
        | Action::SetSelectionEnabled { .. }
        | Action::MoveSelectionKind { .. }
        | Action::ResetSelectionFilter
        | Action::SelectBrowserFeature { .. }
        | Action::EditFeature { .. }
        | Action::BrowserChoice { .. }
        | Action::UpdateBodyProperties { .. }
        | Action::AssignPartAsset { .. }
        | Action::ModelStateTable { .. }
        | Action::OpenClearBodyAppearance { .. }
        | Action::SetBodyAppearance { .. }
        | Action::OpenOffsetPlane
        | Action::OpenExtrude
        | Action::OpenFillet
        | Action::OpenMoveBody
        | Action::OpenShellFeature
        | Action::OpenChamfer
        | Action::OpenFeatureEdit(_)
        | Action::Appearance(_)
        | Action::Material(_)
        | Action::UpdatePart
        | Action::OpenInferenceScope
        | Action::OpenPreciseInput
        | Action::ClosePreciseInput
        | Action::EnterPrecisePoint(_)
        | Action::PreviewPrecisePoint(_)
        | Action::PreciseTriad(_)
        | Action::SetInferenceScope(_)
        | Action::SetDocumentSketchSettings { .. }
        | Action::ToggleCenterPointFormat
        | Action::DismissConstraintDialog
        | Action::MakeRefusedDimensionDriven
        | Action::Line(_)
        | Action::SketchPattern(_)
        | Action::Offset(_)
        | Action::SketchImage(_)
        | Action::SketchImport(_)
        | Action::CurveFormat(_)
        | Action::PathText(_)
        | Action::HideSketchConstraint(_)
        | Action::RemoveSpatialRelations(_)
        | Action::RemoveSketchRelations(_)
        | Action::SketchPickCue(_)
        | Action::Measure(_)
        | Action::SubdivCheck(_)
        | Action::SetSketchConstraintMarks(_)
        | Action::SetConstraintFilters(_)
        | Action::CloseConstraintFilters
        | Action::CurvatureSettings(_)
        | Action::SplineTension(_)
        | Action::AnswerCloseLoop(_)
        | Action::SketchDoctor(_)
        | Action::ShowOnlySketch(_)
        | Action::EditDimensionValue(_)
        | Action::SetSketchLineStyle { .. }
        | Action::SetBlockStyle { .. }
        | Action::SetSpatialCurveStyle { .. }
        | Action::OpenSpatialCurveStyle(_)
        | Action::SelectBrowserSketch { .. }
        | Action::SetSketchVisibility { .. }
        | Action::EditSketch { .. }
        | Action::ChooseSketchPlane
        | Action::ChooseSketchPlaneForExtrude
        | Action::StartSketchOn(_)
        | Action::StartSketchOnDatum(_)
        | Action::StartSketchAt { .. }
        | Action::FinishSketch
        | Action::DeleteSketchSelection
        | Action::ToggleSketchFormat(_)
        | Action::PlaceSketchTool(_)
        | Action::ConstrainSketch(_)
        | Action::SketchMove(_)
        | Action::Dimension(_)
        | Action::OpenAssemblyBom
        | Action::AnswerSuppression(_)
        | Action::ComponentCreation(_)
        | Action::Placement(_)
        | Action::CloseComponentProperties
        | Action::Relationship(_)
        | Action::Motion(_)
        | Action::Analysis(_)
        | Action::Bill(_)
        | Action::Pattern(_)
        | Action::CopyComponents(_)
        | Action::SimplifyAssembly(_)
        | Action::DrawingSheet(_)
        | Action::PickSheet(_)
        | Action::OpenSheetMenu(_)
        | Action::AnswerDrawingPrompt(_)
        | Action::EditText(_)
        | Action::CancelModelFile
        | Action::PointAtSheet(..)
        | Action::CloseSheetNotice
        | Action::StyleEditor(_)
        | Action::Table(_) => {
            let _ = ActionDomain::of(action);
        }
    }
}
