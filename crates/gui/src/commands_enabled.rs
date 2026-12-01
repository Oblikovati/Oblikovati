// SPDX-License-Identifier: GPL-2.0-only
use super::*;
#[path = "commands/blend_enabled.rs"]
mod blend_enabled;
#[path = "commands/create_enabled.rs"]
mod create_enabled;
#[path = "commands/dispatchable.rs"]
mod dispatchable;
#[path = "commands/extrude_enabled.rs"]
mod extrude_enabled;
#[path = "commands/hole_enabled.rs"]
mod hole_enabled;
#[path = "commands/move_body_enabled.rs"]
mod motion;
#[path = "commands/offset_enabled.rs"]
mod offset_enabled;
#[path = "commands/shell_enabled.rs"]
mod shell_enabled;
#[path = "commands/sketch_enabled.rs"]
mod sketch_enabled;
impl GuiShellAction {
    /// Preserve Go empty-stack enablement; example: `GuiShellAction::Undo.enabled(&state)`.
    pub fn enabled(&self, state: &GuiCommandState) -> bool {
        if let Some(enabled) = create_enabled::enabled(self, state) {
            return enabled;
        }
        match self {
            Self::OpenTeamWebInBrowser(_) | Self::ProjectFile(_) => true,
            Self::OpenDocumentFolder(document) => state
                .document_storage
                .get(document)
                .and_then(|storage| storage.path.as_deref())
                .is_some_and(|path| std::path::Path::new(path).is_absolute()),
            Self::SketchCurvature(action) => action.enabled(state),
            Self::DismissConstraintDialog => true,
            Self::SketchSpline(action) => action.enabled(state),
            Self::SelectContextConstraintGlyph { token, glyph }
            | Self::HideContextConstraintGlyph { token, glyph }
            | Self::DeleteContextConstraintGlyph { token, glyph } => {
                sketch_enabled::glyph_context(state, *token, Some(*glyph))
            }
            Self::SetContextConstraintGlyphs { token, .. } => {
                sketch_enabled::glyph_context(state, *token, None)
            }
            Self::ExplodeSketchContext { token, instance } => {
                sketch_enabled::explode_context(state, *token, *instance)
            }
            Self::SelectSketchContextCandidate { token, entity } => {
                sketch_enabled::context_candidate(state, *token, *entity)
            }
            Self::SelectSketchContextDimension { token, dimension } => {
                sketch_enabled::context_dimension(state, *token, *dimension)
            }
            Self::PreviewSketchPattern(None) => true,
            Self::OpenSketchPattern { sketch, pattern } => {
                sketch_enabled::open_pattern(state, *sketch, *pattern)
            }
            Self::PreviewSketchPattern(Some(_))
            | Self::CreateSketchPattern(_)
            | Self::PreviewSketchPatternEdit { .. }
            | Self::EditSketchPattern { .. } => {
                state.sketch_pattern_available && state.sketch_at_ready && !state.transaction_open
            }
            Self::SketchText(action) => action.enabled(state),
            Self::SketchTrim(action) => action.enabled(state),
            Self::SketchExtend(action) => action.enabled(state),
            Self::SketchSplit(action) => action.enabled(state),
            Self::SketchOffset(action) => action.enabled(state),
            Self::SketchProjectGeometry(action) => action.enabled(state),
            Self::SketchMove(action) => sketch_enabled::sketch_move(state, *action),
            Self::SketchCopy(action) => sketch_enabled::sketch_copy(state, *action),
            Self::SketchRotate(action) => sketch_enabled::sketch_rotate(state, action),
            Self::SketchScale(action) => sketch_enabled::sketch_scale(state, action),
            Self::SketchStretch(action) => sketch_enabled::sketch_stretch(state, action),
            Self::SketchMirror(action) => sketch_enabled::sketch_mirror(state, action),
            Self::SetPromptMode { .. } => true,
            Self::SketchChamfer(_) => state.sketch_chamfer.is_some(),
            Self::SketchFillet(_) => state.sketch_fillet.is_some(),
            Self::SketchPolygon(_) => state.sketch_polygon.is_some(),
            Self::DismissSketchPlacementFailure => state.sketch_placement_failure.is_some(),
            Self::SelectSketchHudField(_) => state.sketch_hud.is_some(),
            Self::PlaceSketchBlock(name) => {
                state.authoring == GuiAuthoringContext::Sketch
                    && !state.transaction_open
                    && state.sketch_block_names.contains(name)
            }
            Self::SelectBrowserBlock {
                document,
                sketch,
                instance,
                ..
            }
            | Self::ExplodeSketchBlock {
                document,
                sketch,
                instance,
            } => sketch_enabled::select_browser_block(state, *document, *sketch, *instance),
            Self::OpenInferenceScope => {
                state.sketch_at_ready
                    && state.sketch_inference_scope.is_some()
                    && !state.transaction_open
            }
            Self::SelectInferenceGeometry(None) => true,
            Self::SelectInferenceGeometry(Some(_)) | Self::SetInferenceScope(_) => {
                state.sketch_at_ready && !state.transaction_open
            }
            Self::SelectBlockGeometry(false) => true,
            Self::SelectBlockGeometry(true) => state.sketch_at_ready && !state.transaction_open,
            Self::CreateSketchBlock(name) => sketch_enabled::create_block(state, name),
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
            Self::AssemblyPlacement(action) => action.enabled(state),
            Self::SketchCoordinateSystem(action) => action.enabled(state),
            Self::OpenAssemblyBom => {
                state.document.is_some()
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_ASSEMBLY)
                    && !state.transaction_open
            }
            Self::AssemblyInPlace(_) => {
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
            Self::PreviewDrawingAuxiliaryView(Some(request)) => {
                Self::CreateDrawingAuxiliaryView(request.clone()).enabled(state)
            }
            Self::CreateDrawingAuxiliaryView(request) => {
                let edge_ok = request.edge_dir.iter().all(|v| v.is_finite())
                    && request.edge_dir[0].hypot(request.edge_dir[1]) > 1e-9;
                state.document == Some(request.drawing)
                    && !state.drawing_updates_deferred
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                    && !state.transaction_open
                    && !request.parent_view.trim().is_empty()
                    && edge_ok
                    && request.scale.is_finite()
                    && request.scale > 0.
                    && request.center.iter().all(|value| value.is_finite())
            }
            Self::PreviewDrawingBaseView(Some(request)) => {
                Self::CreateDrawingBaseView(request.clone()).enabled(state)
            }
            Self::CreateDrawingBaseView(request) => {
                let has_source = request.editing_view.is_some()
                    || request
                        .source_path
                        .as_deref()
                        .is_some_and(|path| !path.trim().is_empty())
                    || state
                        .documents
                        .iter()
                        .any(|row| row.id == request.source && row.type_ == "part");
                state.document == Some(request.drawing)
                    && !state.drawing_updates_deferred
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                    && !state.transaction_open
                    && has_source
                    && request.scale.is_finite()
                    && request.scale > 0.
                    && request.center.iter().all(|value| value.is_finite())
            }
            Self::SetUiScale(_) => state.ui_scale.is_some(),
            Self::ShowHome | Self::Recent(_) => true,
            Self::ActivateWindow(_) | Self::CloseDocumentWindow(_) | Self::NewDocumentWindow => {
                !state.transaction_open
            }
            Self::SetSketchOptions(_) => state.sketch_options.is_some(),
            Self::SetOverlayVisibility(..) | Self::SectionView(..) => state.document.is_some(),
            Self::ViewVisibility(action) => match action {
                crate::GuiViewVisibilityAction::ToggleAnalysis => {
                    state.document.is_some() && state.view_visibility.analysis_available
                }
                crate::GuiViewVisibilityAction::ToggleSliceGraphics => {
                    state.authoring == GuiAuthoringContext::Sketch
                }
                _ => state.document.is_some(),
            },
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
            Self::LineCommand(_) => state.line_command.is_some(),
            Self::PrecisePoint(_) | Self::PreciseTriad(_) => state.precise_target.is_some(),
            Self::ToggleCenterPointFormat => state.authoring == GuiAuthoringContext::Sketch,
            Self::SetCenterPoint { .. } | Self::DeleteSketchRelation(_) => {
                state.sketch_at_ready && !state.transaction_open
            }
            Self::Inspect(crate::GuiInspectAction::StartMeasure) => {
                matches!(
                    state.authoring,
                    GuiAuthoringContext::Sketch | GuiAuthoringContext::Part
                ) && !state.transaction_open
            }
            Self::Inspect(crate::GuiInspectAction::FinishMeasure) => state.measure.is_some(),
            Self::Inspect(crate::GuiInspectAction::SetConstraintsShown(_)) => {
                state.authoring == GuiAuthoringContext::Sketch && !state.transaction_open
            }
            Self::Inspect(_) => state.authoring == GuiAuthoringContext::Sketch,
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
            | Self::EditDocumentAppearance(crate::GuiAppearanceEdit { document, .. }) => {
                state.document == Some(*document)
                    && state.authoring == GuiAuthoringContext::Part
                    && !state.transaction_open
            }
            Self::EditDocumentMaterial(edit) => {
                state.document == Some(edit.document)
                    && state.authoring == GuiAuthoringContext::Part
                    && !state.transaction_open
            }
            Self::OpenClearBodyAppearance { document } => {
                state.document == Some(*document)
                    && state.authoring == GuiAuthoringContext::Part
                    && !state.transaction_open
            }
            Self::ClearSelectedFaceAppearance { .. }
            | Self::ClearSelectedMixedAppearance { .. }
            | Self::ClearSelectedBodyAppearance { .. } => {
                crate::clear_appearance::clear_action_enabled(self, state)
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
            Self::ValidateOffsetPlane { document, .. } => {
                state.authoring == GuiAuthoringContext::Part
                    && !state.transaction_open
                    && state.document == Some(*document)
            }
            Self::CreateOffsetPlane {
                document,
                base,
                offset,
            } => offset_enabled::create(state, *document, base, offset),
            Self::LookAtSelection => state.look_at_available,
            Self::OpenMoveBody => hole_enabled::open(state),
            Self::OpenMoveBodyEdit(feature) => state
                .browser
                .as_ref()
                .is_some_and(|browser| browser.move_body_edits.contains_key(feature)),
            Self::SetMoveBodyPickTarget(_) => hole_enabled::open(state),
            Self::OpenShellFeature => shell_enabled::open(state),
            Self::OpenShellEdit(feature) => shell_enabled::open_edit(state, *feature),
            Self::PreviewMoveBody(None) | Self::PreviewShellFeature(None) => true,
            Self::PreviewMoveBody(Some(r)) | Self::CreateMoveBody(r) => motion::request(state, r),
            Self::PreviewShellFeature(Some(r)) | Self::CreateShellFeature(r) => {
                shell_enabled::request(state, r)
            }
            Self::OpenFillet | Self::OpenChamfer => blend_enabled::create(state),
            Self::PreviewFillet(None) | Self::PreviewChamfer(None) => true,
            Self::OpenFilletEdit(feature) => blend_enabled::open(state, *feature),
            Self::OpenChamferEdit(feature) => blend_enabled::open_chamfer(state, *feature),
            Self::PreviewFilletEdit(r) | Self::EditFilletRadius(r) => blend_enabled::edit(state, r),
            Self::PreviewChamferEdit(request) | Self::EditChamferDistance(request) => {
                blend_enabled::edit_chamfer(state, request)
            }
            Self::PreviewFillet(Some(request))
            | Self::CreateFillet(request)
            | Self::PreviewChamfer(Some(request))
            | Self::CreateChamfer(request) => blend_enabled::request(state, request),
            Self::OpenExtrude => extrude_enabled::open(state),
            Self::Extrude {
                document,
                sketch,
                profile,
                distance,
                ..
            } => extrude_enabled::numeric(state, *document, *sketch, *profile, distance),
            Self::CommitExtrudeDraft(draft, name, _) => {
                extrude_enabled::commit_draft(state, draft, name.as_deref())
            }
            Self::PreviewExtrude(None) => true,
            Self::OpenExtrudeEdit(feature) => extrude_enabled::open_edit(state, *feature),
            Self::EditExtrudeDistance(request) | Self::PreviewExtrudeEdit(request) => {
                extrude_enabled::edit_distance(state, request)
            }
            Self::ValidateExtrudeDistance { document, .. } => {
                state.document == Some(*document) && state.extrude_available
            }
            Self::PreviewExtrude(Some(preview)) => extrude_enabled::preview(state, preview),
            Self::Parameter { .. } | Self::OpenIProperties => state.document.is_some(),
            Self::OpenModelStateTable => state.model_state_table.is_some(),
            Self::SetModelStateTable { document, .. }
            | Self::VerifyModelStateTable { document, .. } => {
                state.document == Some(*document) && !state.transaction_open
            }
            Self::SetDocumentProperty(request) => {
                state.document == Some(request.document) && !state.transaction_open
            }
            Self::UpdatePart => {
                state.document_type == Some(oblikovati_api::types::DOCUMENT_PART)
                    && !state.transaction_open
            }
            Self::OpenHistoryBrowser => !state.histories.is_empty(),
            Self::JumpHistoryTo { document, position } => {
                create_enabled::jump_history_enabled(state, *document, *position)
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
            Self::CloseFaceProperties => state.face_properties.is_some(),
            Self::SpatialSketch(action) => action.enabled(state),
            Self::ChooseSketchPlane
            | Self::ChooseSketchPlaneForExtrude
            | Self::StartSketchOn(_)
            | Self::StartSketchOnWorkPlane(_)
            | Self::StartSketchAt { .. } => state.authoring == GuiAuthoringContext::Part,
            Self::DeleteSketchSelection => sketch_enabled::delete_selection(state),
            Self::Dimension(action) => sketch_enabled::dimension_action(state, action),
            Self::ToggleSketchFormat(_) | Self::SetSketchEntityFormat(_) => {
                sketch_enabled::format_available(state)
            }
            Self::SketchGeometryFormat(_) => state.authoring == GuiAuthoringContext::Sketch,
            Self::PlaceSketchTool(tool) => sketch_enabled::placement_available(state, *tool),
            Self::ConstrainSketch(_) | Self::FinishSketch => {
                state.authoring == GuiAuthoringContext::Sketch && !state.transaction_open
            }
            Self::DismissSketchContext { .. }
            | Self::SetMarkingMenu(_)
            | Self::SetMarkingMenuPreferences(..)
            | Self::SetKeymap(_)
            | Self::NewPart
            | Self::Home => true,
            _ => false,
        }
    }
}
