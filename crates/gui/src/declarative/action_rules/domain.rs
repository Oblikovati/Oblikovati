// SPDX-License-Identifier: GPL-2.0-only
//! The domain of each action.

use crate::GuiShellAction as Action;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum ActionDomain {
    /// Commands by name, menus, and the history.
    Commands,
    /// Options and themes.
    Settings,
    /// Documents, their files, and their properties.
    Document,
    Windows,
    /// The camera, the selection, and what the view shows.
    View,
    Part,
    Sketch,
    Assembly,
    Drawing,
}

impl ActionDomain {
    /// The match has no default arm, thus a new action does not compile without a domain.
    pub(super) fn of(action: &Action) -> Self {
        match action {
            Action::Command(_)
            | Action::RunCommand(_)
            | Action::RunAddInRow(_)
            | Action::Undo
            | Action::Redo
            | Action::Home
            | Action::OpenHistoryBrowser
            | Action::JumpHistoryTo { .. } => Self::Commands,
            Action::SetMarkingMenu(_)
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
            | Action::SetColorScheme(_) => Self::Settings,
            Action::OpenTeamWebInBrowser(_)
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
            | Action::ReadProjectTemplates
            | Action::Recent(_)
            | Action::Save => Self::Document,
            Action::CaptureWindowPreview
            | Action::CaptureIsometricPreview { .. }
            | Action::Exit
            | Action::ShowHome
            | Action::ActivateWindow(_)
            | Action::NewDocumentWindow
            | Action::CloseDocumentWindow(_)
            | Action::ArrangeWindows(_) => Self::Windows,
            Action::SetOverlayVisibility(..)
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
            | Action::ResetSelectionFilter => Self::View,
            Action::SelectBrowserFeature { .. }
            | Action::EditFeature { .. }
            | Action::BrowserChoice { .. }
            | Action::UpdateBodyProperties { .. }
            | Action::AssignPartAsset { .. }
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
            | Action::UpdatePart => Self::Part,
            Action::OpenInferenceScope
            | Action::OpenPreciseInput
            | Action::EnterPrecisePoint(_)
            | Action::PreciseTriad(_)
            | Action::SetInferenceScope(_)
            | Action::SetDocumentSketchSettings { .. }
            | Action::ToggleCenterPointFormat
            | Action::DismissConstraintDialog
            | Action::MakeRefusedDimensionDriven
            | Action::Line(_)
            | Action::HideSketchConstraint(_)
            | Action::RemoveSpatialRelations(_)
            | Action::RemoveSketchRelations(_)
            | Action::SketchPickCue(_)
            | Action::Measure(_)
            | Action::SetSketchConstraintMarks(_)
            | Action::SetConstraintFilters(_)
            | Action::CloseConstraintFilters
            | Action::CurvatureSettings(_)
            | Action::EditDimensionValue(_)
            | Action::SetSketchLineStyle { .. }
            | Action::SelectBrowserSketch { .. }
            | Action::SetSketchVisibility { .. }
            | Action::EditSketch { .. }
            | Action::ChooseSketchPlane
            | Action::ChooseSketchPlaneForExtrude
            | Action::StartSketchOn(_)
            | Action::StartSketchAt { .. }
            | Action::FinishSketch
            | Action::DeleteSketchSelection
            | Action::ToggleSketchFormat(_)
            | Action::PlaceSketchTool(_)
            | Action::ConstrainSketch(_)
            | Action::SketchMove(_)
            | Action::Dimension(_) => Self::Sketch,
            Action::OpenAssemblyBom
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
            | Action::SimplifyAssembly(_) => Self::Assembly,
            Action::DrawingSheet(_)
            | Action::PickSheet(_)
            | Action::OpenSheetMenu(_)
            | Action::AnswerDrawingPrompt(_)
            | Action::EditText(_)
            | Action::CancelModelFile
            | Action::PointAtSheet(..)
            | Action::CloseSheetNotice
            | Action::StyleEditor(_)
            | Action::Table(_) => Self::Drawing,
        }
    }
}
