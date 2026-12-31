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
    /// Classify an action into its owning domain; exhaustiveness is enforced by the test guard.
    pub(super) fn of(action: &Action) -> Self {
        app_domain(action)
            .or_else(|| model_domain(action))
            .or_else(|| sketch_domain(action))
            .expect("every GuiShellAction variant belongs to an ActionDomain")
    }
}

fn app_domain(action: &Action) -> Option<ActionDomain> {
    if is_command_action(action) {
        Some(ActionDomain::Commands)
    } else if is_settings_action(action) {
        Some(ActionDomain::Settings)
    } else if is_document_action(action) {
        Some(ActionDomain::Document)
    } else if is_window_action(action) {
        Some(ActionDomain::Windows)
    } else {
        None
    }
}

fn model_domain(action: &Action) -> Option<ActionDomain> {
    if is_view_action(action) {
        Some(ActionDomain::View)
    } else if is_part_action(action) {
        Some(ActionDomain::Part)
    } else if is_assembly_action(action) {
        Some(ActionDomain::Assembly)
    } else if is_drawing_action(action) {
        Some(ActionDomain::Drawing)
    } else {
        None
    }
}

fn sketch_domain(action: &Action) -> Option<ActionDomain> {
    (is_sketch_input_action(action)
        || is_sketch_constraint_action(action)
        || is_sketch_window_action(action)
        || is_sketch_geometry_action(action))
    .then_some(ActionDomain::Sketch)
}

fn is_command_action(action: &Action) -> bool {
    matches!(
        action,
        Action::Command(_)
            | Action::RunCommand(_)
            | Action::RunAddInRow(_)
            | Action::Undo
            | Action::Redo
            | Action::Home
            | Action::OpenHistoryBrowser
            | Action::JumpHistoryTo { .. }
    )
}

fn is_settings_action(action: &Action) -> bool {
    matches!(
        action,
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
            | Action::SetColorScheme(_)
    )
}

fn is_document_action(action: &Action) -> bool {
    is_document_file_action(action) || is_document_meta_action(action)
}

fn is_document_file_action(action: &Action) -> bool {
    matches!(
        action,
        Action::OpenTeamWebInBrowser(_)
            | Action::OpenDocumentFolder(_)
            | Action::ActivateDocument(_)
            | Action::CloseDocument(_)
            | Action::OpenDocument(_)
            | Action::LoadFullDocument(_)
            | Action::OpenDeferredDrawing(_)
            | Action::SaveDocumentAs(_)
            | Action::InspectFile(_)
            | Action::Save
    )
}

fn is_document_meta_action(action: &Action) -> bool {
    matches!(
        action,
        Action::KeepDocumentPicture { .. }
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
    )
}

fn is_window_action(action: &Action) -> bool {
    matches!(
        action,
        Action::CaptureWindowPreview
            | Action::CaptureIsometricPreview { .. }
            | Action::Exit
            | Action::ShowHome
            | Action::ActivateWindow(_)
            | Action::NewDocumentWindow
            | Action::CloseDocumentWindow(_)
            | Action::ArrangeWindows(_)
    )
}

fn is_view_action(action: &Action) -> bool {
    matches!(
        action,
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
            | Action::ResetSelectionFilter
    )
}

fn is_part_action(action: &Action) -> bool {
    is_part_browser_action(action) || is_part_feature_action(action)
}

fn is_part_browser_action(action: &Action) -> bool {
    matches!(
        action,
        Action::SelectBrowserFeature { .. }
            | Action::EditFeature { .. }
            | Action::BrowserChoice { .. }
            | Action::UpdateBodyProperties { .. }
            | Action::AssignPartAsset { .. }
            | Action::ModelStateTable { .. }
            | Action::OpenClearBodyAppearance { .. }
            | Action::SetBodyAppearance { .. }
            | Action::Appearance(_)
            | Action::Material(_)
            | Action::UpdatePart
    )
}

fn is_part_feature_action(action: &Action) -> bool {
    matches!(
        action,
        Action::OpenOffsetPlane
            | Action::OpenExtrude
            | Action::OpenFillet
            | Action::OpenMoveBody
            | Action::OpenShellFeature
            | Action::OpenChamfer
            | Action::OpenFeatureEdit(_)
    )
}

fn is_sketch_input_action(action: &Action) -> bool {
    is_precise_input_action(action)
        || is_sketch_file_action(action)
        || matches!(
            action,
            Action::OpenInferenceScope
                | Action::SetInferenceScope(_)
                | Action::SetDocumentSketchSettings { .. }
                | Action::ToggleCenterPointFormat
                | Action::DismissConstraintDialog
                | Action::MakeRefusedDimensionDriven
                | Action::Line(_)
                | Action::SketchPattern(_)
                | Action::Offset(_)
                | Action::SketchPickCue(_)
                | Action::Measure(_)
        )
}

/// The user brings a file into the sketch.
fn is_sketch_file_action(action: &Action) -> bool {
    matches!(action, Action::SketchImage(_) | Action::SketchImport(_))
}

fn is_precise_input_action(action: &Action) -> bool {
    matches!(
        action,
        Action::OpenPreciseInput
            | Action::ClosePreciseInput
            | Action::EnterPrecisePoint(_)
            | Action::PreviewPrecisePoint(_)
            | Action::PreciseTriad(_)
    )
}

fn is_sketch_constraint_action(action: &Action) -> bool {
    matches!(
        action,
        Action::HideSketchConstraint(_)
            | Action::RemoveSpatialRelations(_)
            | Action::RemoveSketchRelations(_)
            | Action::SetSketchConstraintMarks(_)
            | Action::SetConstraintFilters(_)
            | Action::CloseConstraintFilters
            | Action::EditDimensionValue(_)
            | Action::SetSketchLineStyle { .. }
            | Action::SetBlockStyle { .. }
            | Action::ToggleSketchFormat(_)
            | Action::ConstrainSketch(_)
            | Action::Dimension(_)
    )
}

/// The windows of the open sketch, and what the view shows around it.
fn is_sketch_window_action(action: &Action) -> bool {
    matches!(
        action,
        Action::CurvatureSettings(_)
            | Action::SplineTension(_)
            | Action::AnswerCloseLoop(_)
            | Action::SketchDoctor(_)
            | Action::SketchImage(_)
            | Action::SketchImport(_)
            | Action::CurveFormat(_)
            | Action::PathText(_)
            | Action::ShowOnlySketch(_)
    )
}

fn is_sketch_geometry_action(action: &Action) -> bool {
    matches!(
        action,
        Action::SelectBrowserSketch { .. }
            | Action::SetSketchVisibility { .. }
            | Action::EditSketch { .. }
            | Action::ChooseSketchPlane
            | Action::ChooseSketchPlaneForExtrude
            | Action::StartSketchOn(_)
            | Action::StartSketchOnDatum(_)
            | Action::StartSketchAt { .. }
            | Action::FinishSketch
            | Action::DeleteSketchSelection
            | Action::PlaceSketchTool(_)
            | Action::SketchMove(_)
    )
}

fn is_assembly_action(action: &Action) -> bool {
    matches!(
        action,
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
            | Action::SimplifyAssembly(_)
    )
}

fn is_drawing_action(action: &Action) -> bool {
    matches!(
        action,
        Action::DrawingSheet(_)
            | Action::PickSheet(_)
            | Action::OpenSheetMenu(_)
            | Action::AnswerDrawingPrompt(_)
            | Action::EditText(_)
            | Action::CancelModelFile
            | Action::PointAtSheet(..)
            | Action::CloseSheetNotice
            | Action::StyleEditor(_)
            | Action::Table(_)
    )
}

#[cfg(test)]
#[path = "domain_tests.rs"]
mod tests;
