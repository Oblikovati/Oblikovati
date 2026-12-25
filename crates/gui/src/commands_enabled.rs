// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[path = "commands/dispatchable.rs"]
mod dispatchable;
#[path = "commands/drawing_enabled.rs"]
pub(super) mod drawing_enabled;
#[path = "commands/extrude_enabled.rs"]
mod extrude_enabled;
#[path = "commands/sketch_enabled.rs"]
mod sketch_enabled;

impl GuiShellAction {
    /// Preserve Go empty-stack enablement; example: `GuiShellAction::Undo.enabled(&state)`.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        if let Some(enabled) = sketch_enabled::enabled(self, state) {
            return enabled;
        }
        match self {
            Self::Command(id) => {
                let target = crate::declarative::in_place_return::has_target(id, state);
                let held = state.drawing_updates_deferred
                    && drawing_enabled::drawing_command_needs_model(id);
                state.document.is_some()
                    && !held
                    && !state.transaction_open
                    && target.unwrap_or(true)
            }
            Self::OpenTeamWebInBrowser(_) => true,
            Self::OpenDocumentFolder(document) => state
                .document_storage
                .get(document)
                .and_then(|storage| storage.path.as_deref())
                .is_some_and(|path| std::path::Path::new(path).is_absolute()),
            Self::DismissConstraintDialog
            | Self::MakeRefusedDimensionDriven
            | Self::AnswerSuppression(_)
            | Self::CloseSheetNotice => true,
            Self::OpenAssemblyBom => {
                state.document.is_some()
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
                    && !state.transaction_open
            }
            Self::SetUiScale(_) => state.ui_scale.is_some(),
            Self::ShowHome | Self::Recent(_) => true,
            Self::ArrangeWindows(_) => {
                crate::application::document_tabs::windows::tab_rows(state).len() > 1
            }
            Self::ActivateWindow(_) | Self::CloseDocumentWindow(_) | Self::NewDocumentWindow => {
                !state.transaction_open
            }
            Self::SetSketchOptions(_) => state.sketch_options.is_some(),
            Self::SetOverlayVisibility(..) => state.document.is_some(),
            Self::SetDocumentSketchSettings { document, .. } => {
                sketch_enabled::settings_available(state, *document)
            }
            Self::SetPartOptions(_) => state.part_options.is_some(),
            Self::ToggleCenterPointFormat => sketch_enabled::format_available(state),
            Self::EditDimensionValue(_) => {
                (state.sketch_at_ready || state.dimension_tool_active) && !state.transaction_open
            }
            Self::SetPromptFrequency { .. } | Self::CaptureWindowPreview | Self::Exit => true,
            Self::CaptureIsometricPreview { document } => state.document == Some(*document),
            Self::ActivateDocument(request) => {
                !state.transaction_open
                    && state
                        .documents
                        .iter()
                        .any(|row| row.id == request.id && row.visible)
            }
            Self::EditThemeColor { name, .. } => state
                .theme
                .as_ref()
                .is_some_and(|theme| theme.editable() && theme.active_name() == name),
            Self::DuplicateTheme { base, .. } => state
                .theme
                .as_ref()
                .is_some_and(|theme| theme.creation_available() && theme.active_name() == base),
            Self::DeleteTheme { name } => state
                .theme
                .as_ref()
                .is_some_and(|theme| theme.deletion_available() && theme.active_name() == name),
            Self::SaveTheme { name } => state
                .theme
                .as_ref()
                .is_some_and(|theme| theme.save_available() && theme.active_name() == name),
            Self::SetColorScheme(request) => state
                .color_scheme
                .as_ref()
                .is_some_and(|palette| palette.contains(&request.name)),
            Self::SetTheme(name) => state
                .theme
                .as_ref()
                .is_some_and(|theme| theme.contains(name)),
            Self::OpenDocument(_)
            | Self::OpenDeferredDrawing(_)
            | Self::CreateDocument(_)
            | Self::CreateProjectTemplate(_) => !state.transaction_open,
            Self::LoadFullDocument(id) => {
                state.document == Some(*id) && state.active_express() && !state.transaction_open
            }
            Self::CloseDocument(request) => {
                (state.document == Some(request.id)
                    || state.documents.iter().any(|row| row.id == request.id))
                    && !state.transaction_open
            }
            Self::SaveDocumentAs(request) => {
                state.document == Some(request.document)
                    && !state.transaction_open
                    && !state.active_express()
            }
            Self::OrientView { .. }
            | Self::SetViewProjection(_)
            | Self::SetOrientationSelectionLock(_)
            | Self::ViewCommand(_) => state.document.is_some(),
            Self::InspectFile(_) | Self::KeepDocumentPicture { .. } => true,
            Self::ClickModel { document, .. }
            | Self::ContextClickModel { document, .. }
            | Self::UpdateBodyProperties { document, .. } => state.document == Some(*document),
            Self::AssignPartAsset { document, .. } | Self::OpenClearBodyAppearance { document } => {
                state.document == Some(*document)
                    && state.authoring == GuiAuthoringContext::Part
                    && !state.transaction_open
            }
            Self::SetBodyAppearance { document, .. } => {
                state.document == Some(*document) && !state.transaction_open
            }
            Self::EditFeature { document, .. }
            | Self::SetSketchLineStyle { document, .. }
            | Self::BrowserChoice { document, .. } => {
                state.document == Some(*document) && !state.transaction_open
            }
            Self::SelectBrowserFeature { document, feature } => {
                state.document == Some(*document)
                    && !state.transaction_open
                    && state.browser.as_ref().is_some_and(|browser| {
                        browser.features.iter().any(|row| row.id == *feature)
                    })
            }
            Self::SelectBrowserSketch {
                document, sketch, ..
            }
            | Self::SetSketchVisibility {
                document, sketch, ..
            } => {
                state.document == Some(*document)
                    && !state.transaction_open
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|browser| browser.sketches.iter().any(|row| row.id == *sketch))
            }
            Self::EditSketch { document, sketch } => {
                state.document == Some(*document)
                    && state.authoring != GuiAuthoringContext::Sketch
                    && state
                        .browser
                        .as_ref()
                        .is_some_and(|browser| browser.sketches.iter().any(|row| row.id == *sketch))
            }
            Self::OpenOffsetPlane => {
                state.authoring == GuiAuthoringContext::Part
                    && !state.transaction_open
                    && state.document.is_some()
                    && state.browser.is_some()
            }
            Self::LookAtSelection => state.look_at_available,
            Self::OpenMoveBody | Self::OpenShellFeature | Self::OpenFillet | Self::OpenChamfer => {
                state.authoring == GuiAuthoringContext::Part
                    && !state.transaction_open
                    && state.document.is_some()
            }
            Self::OpenExtrude => extrude_enabled::open(state),
            Self::OpenFeatureEdit(feature) => extrude_enabled::open_edit(state, *feature),
            Self::OpenIProperties => state.document.is_some(),
            Self::SetDocumentProperty(request) => {
                state.document == Some(request.document) && !state.transaction_open
            }
            Self::UpdatePart => {
                state.document_type == Some(oblikovati_api::types::DOCUMENT_PART)
                    && !state.transaction_open
            }
            Self::Motion(_) => state.motion_window.is_some(),
            Self::Appearance(crate::GuiAppearanceAction::OpenBrowser) => {
                state.authoring == crate::GuiAuthoringContext::Part
            }
            Self::Appearance(_) => state.appearance.is_some(),
            Self::Analysis(_) => state.conflict_analysis.is_some(),
            Self::Bill(_) => state.bill_window.is_some(),
            Self::Pattern(_) => state.pattern_window.is_some(),
            Self::CopyComponents(_) => state.copy_window.is_some(),
            Self::SimplifyAssembly(_) => {
                state.simplify_window.is_some() || state.simplify_needs_file
            }
            Self::Relationship(_) => state.relationship_window.is_some(),
            Self::StyleEditor(crate::GuiStyleEditorAction::Assign(_)) => {
                state.sheet_tool.styles.can_assign
            }
            Self::StyleEditor(_) => state.style_editor.is_some(),
            Self::Table(crate::GuiTableAction::Source(_)) => state.table_source_folder.is_some(),
            Self::Table(_) => state.table_editor.is_some(),
            Self::CloseComponentProperties => state.component_properties.is_some(),
            Self::Placement(_) => {
                state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
                    && !state.transaction_open
            }
            Self::ComponentCreation(_) => state.component_creation.is_some(),
            Self::OpenHistoryBrowser => !state.histories.is_empty(),
            Self::JumpHistoryTo { document, position } => {
                !state.transaction_open
                    && state
                        .histories
                        .iter()
                        .any(|h| h.document == *document && *position >= 0)
            }
            Self::SetSelectionMode(_)
            | Self::OpenSelectionFilter
            | Self::SetSelectionEnabled { .. }
            | Self::MoveSelectionKind { .. }
            | Self::ResetSelectionFilter => {
                // The click of an assembly selects only occurrences, thus there is no choice.
                state.document.is_some()
                    && !state.transaction_open
                    && state.authoring != crate::GuiAuthoringContext::Sketch
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_PART)
            }
            Self::Undo => state.undo_label.is_some() && !state.active_express(),
            Self::Redo => state.redo_label.is_some() && !state.active_express(),
            Self::Save => !state.active_express(),
            Self::ChooseSketchPlane
            | Self::ChooseSketchPlaneForExtrude
            | Self::StartSketchOn(_)
            | Self::StartSketchAt { .. } => {
                let is_assembly =
                    state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY);
                let takes_sketch = state.authoring == GuiAuthoringContext::Part
                    || is_assembly && state.authoring == GuiAuthoringContext::OtherDocument;
                takes_sketch && state.active_spatial_sketch.is_none()
            }
            Self::DeleteSketchSelection => sketch_enabled::delete_selection(state),
            Self::Dimension(action) => sketch_enabled::dimension_action(state, action),
            Self::ToggleSketchFormat(_) => sketch_enabled::format_available(state),
            Self::PlaceSketchTool(tool) => sketch_enabled::placement_available(state, *tool),
            Self::ConstrainSketch(_) | Self::FinishSketch | Self::Measure(_) => {
                state.authoring == GuiAuthoringContext::Sketch && !state.transaction_open
            }
            Self::HideSketchConstraint(_)
            | Self::SketchPickCue(_)
            | Self::SetSketchConstraintMarks(_)
            | Self::SetConstraintFilters(_)
            | Self::CurvatureSettings(_)
            | Self::CloseConstraintFilters => {
                let in_sketch = state.authoring == GuiAuthoringContext::Sketch;
                (in_sketch || state.active_spatial_sketch.is_some()) && !state.transaction_open
            }
            Self::RemoveSketchRelations(_) => {
                state.authoring == GuiAuthoringContext::Sketch && !state.transaction_open
            }
            Self::RemoveSpatialRelations(_) => {
                state.active_spatial_sketch.is_some() && !state.transaction_open
            }
            Self::SetMarkingMenu(_)
            | Self::SetMarkingMenuPreferences(..)
            | Self::SetKeymap(_)
            | Self::RunCommand(_)
            | Self::PickSheet(_)
            | Self::CancelModelFile
            | Self::OpenSheetMenu(_)
            | Self::DrawingSheet(_)
            | Self::AnswerDrawingPrompt(_)
            | Self::EditText(_)
            | Self::PointAtSheet(..)
            | Self::NewPart
            | Self::Home => true,
            _ => false,
        }
    }
}
