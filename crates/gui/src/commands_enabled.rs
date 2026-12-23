// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[path = "commands/dispatchable.rs"]
mod dispatchable;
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
            Self::Command(_) => state.document.is_some() && !state.transaction_open,
            Self::OpenTeamWebInBrowser(_) | Self::ProjectFile(_) => true,
            Self::OpenDocumentFolder(document) => state
                .document_storage
                .get(document)
                .and_then(|storage| storage.path.as_deref())
                .is_some_and(|path| std::path::Path::new(path).is_absolute()),
            Self::DismissConstraintDialog
            | Self::MakeRefusedDimensionDriven
            | Self::SetPromptMode { .. } => true,
            Self::SetDocumentUnits { document, .. } => {
                state.document == Some(*document)
                    && state.document_units.is_some()
                    && !state.transaction_open
            }
            Self::PreviewDrawingBaseView(None) | Self::PreviewDrawingAuxiliaryView(None) => true,
            Self::PlaceComponent { assembly, request } => {
                state.document == Some(*assembly)
                    && !state.active_express()
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
                    && !state.transaction_open
                    && request.document != *assembly
                    && state.documents.iter().any(|row| {
                        row.id == request.document
                            && matches!(row.type_.as_str(), "part" | "assembly")
                    })
                    && state
                        .document_storage
                        .get(&request.document)
                        .is_some_and(|file| file.path.is_some())
                    && !request.name.trim().is_empty()
            }
            Self::PlaceComponentFile {
                assembly,
                path,
                name,
            } => {
                state.document == Some(*assembly)
                    && !state.active_express()
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
                    && !state.transaction_open
                    && !path.trim().is_empty()
                    && !name.trim().is_empty()
            }
            Self::OpenAssemblyBom => {
                state.document.is_some()
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
                    && !state.transaction_open
            }
            Self::PreviewComponent(None) => true,
            Self::PreviewComponentFile { assembly, path } => {
                state.document == Some(*assembly)
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
                    && !path.is_empty()
            }
            Self::PreviewComponent(Some((assembly, source))) => {
                state.document == Some(*assembly)
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
                    && *source != *assembly
                    && state.documents.iter().any(|row| {
                        row.id == *source && matches!(row.type_.as_str(), "part" | "assembly")
                    })
            }
            Self::SetUiScale(_) => state.ui_scale.is_some(),
            Self::ShowHome | Self::Recent(_) => true,
            Self::ActivateWindow(_) | Self::CloseDocumentWindow(_) | Self::NewDocumentWindow => {
                !state.transaction_open
            }
            Self::SetSketchOptions(_) => state.sketch_options.is_some(),
            Self::SetOverlayVisibility(..) => state.document.is_some(),
            Self::SetDocumentSketchSettings { document, .. } => {
                sketch_enabled::settings_available(state, *document)
            }
            Self::SetSketchIsolation(isolated) => {
                state.sketch_at_ready
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_PART)
                    && if *isolated {
                        !state.sketch_isolated
                            && state.browser.as_ref().is_some_and(|browser| {
                                browser.bodies.iter().any(|body| body.visible)
                            })
                    } else {
                        state.sketch_isolated
                    }
            }
            Self::SetPartOptions(_) => state.part_options.is_some(),
            Self::ToggleCenterPointFormat => state.authoring == GuiAuthoringContext::Sketch,
            Self::SetCenterPoint { .. } | Self::DeleteSketchRelation(_) => {
                state.sketch_at_ready && !state.transaction_open
            }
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
            | Self::CreateProjectTemplate(_)
            | Self::DrawingLayout(_) => !state.transaction_open,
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
            Self::AssignPartAsset { document, .. }
            | Self::OpenClearBodyAppearance { document }
            | Self::ClearSelectedFaceAppearance { document, .. }
            | Self::ClearSelectedMixedAppearance { document, .. } => {
                state.document == Some(*document)
                    && state.authoring == GuiAuthoringContext::Part
                    && !state.transaction_open
            }
            Self::ClearSelectedBodyAppearance { document, keys } => {
                state.document == Some(*document)
                    && state.authoring == GuiAuthoringContext::Part
                    && !state.transaction_open
                    && !keys.is_empty()
                    && keys == &state.selected_body_keys
                    && state.browser.as_ref().is_some_and(|browser| {
                        keys.iter().any(|key| {
                            browser
                                .bodies
                                .iter()
                                .any(|body| body.key == *key && !body.appearance.is_empty())
                        })
                    })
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
            Self::CreateFillet(_) | Self::CreateChamfer(_) => {
                state.document.is_some() && !state.transaction_open
            }
            Self::OpenExtrude => extrude_enabled::open(state),
            Self::Extrude {
                document,
                sketch,
                profile,
                distance,
                ..
            } => extrude_enabled::numeric(state, *document, *sketch, *profile, distance),
            Self::OpenExtrudeEdit(feature) => extrude_enabled::open_edit(state, *feature),
            Self::Parameter { .. } | Self::OpenIProperties => state.document.is_some(),
            Self::SetDocumentProperty(request) => {
                state.document == Some(request.document) && !state.transaction_open
            }
            Self::UpdatePart => {
                state.document_type == Some(oblikovati_api::types::DOCUMENT_PART)
                    && !state.transaction_open
            }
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
                use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART};
                state.document.is_some()
                    && !state.transaction_open
                    && state.authoring != crate::GuiAuthoringContext::Sketch
                    && matches!(state.document_type, Some(DOCUMENT_PART | DOCUMENT_ASSEMBLY))
            }
            Self::Undo => state.undo_label.is_some() && !state.active_express(),
            Self::Redo => state.redo_label.is_some() && !state.active_express(),
            Self::Save => !state.active_express(),
            Self::OpenFaceProperties { document, key }
            | Self::MeasureSelectedFace { document, key }
            | Self::StartSketchOnSelectedFace { document, key } => {
                sketch_enabled::selected_face(state, *document, key)
            }
            Self::ChooseSketchPlane
            | Self::ChooseSketchPlaneForExtrude
            | Self::StartSketchOn(_)
            | Self::StartSketchOnWorkPlane(_)
            | Self::StartSketchAt { .. } => {
                state.authoring == GuiAuthoringContext::Part
                    && state.active_spatial_sketch.is_none()
            }
            Self::DeleteSketchSelection => sketch_enabled::delete_selection(state),
            Self::Dimension(action) => sketch_enabled::dimension_action(state, action),
            Self::ToggleSketchFormat(_) | Self::SetSketchEntityFormat(_) => {
                sketch_enabled::format_available(state)
            }
            Self::PlaceSketchTool(tool) => sketch_enabled::placement_available(state, *tool),
            Self::ConstrainSketch(_)
            | Self::FinishSketch
            | Self::HideSketchConstraint(_)
            | Self::SetSketchConstraintMarks(_) => {
                state.authoring == GuiAuthoringContext::Sketch && !state.transaction_open
            }
            Self::SetMarkingMenu(_)
            | Self::SetMarkingMenuPreferences(..)
            | Self::SetKeymap(_)
            | Self::CommandBar(_)
            | Self::NewPart
            | Self::Home => true,
            _ => false,
        }
    }
}
