// SPDX-License-Identifier: GPL-2.0-only
//! Admission for sketch authoring actions (#4050).
use super::*;

pub(super) fn explode_context(
    _state: &GuiCommandState,
    _token: u64,
    _instance: oblikovati_foundation::SketchLocalEntityId,
) -> bool {
    false
}

pub(super) fn selected_face(state: &GuiCommandState, document: u64, key: &str) -> bool {
    state.document == Some(document)
        && state.authoring == GuiAuthoringContext::Part
        && !state.transaction_open
        && !state.active_express()
        && state.model_face_chosen
        && state.selected_edge_count == 0
        && state.selected_body_keys.is_empty()
        && matches!(state.selected_face_appearances.as_slice(), [(selected, _)] if selected == key)
}

pub(super) fn delete_selection(state: &GuiCommandState) -> bool {
    state.authoring == GuiAuthoringContext::Sketch
        && state.sketch_delete_available
        && !state.transaction_open
}

pub(super) fn create_block(state: &GuiCommandState, name: &str) -> bool {
    state.sketch_at_ready
        && !state.transaction_open
        && !name.contains('\0')
        && !state.sketch_selection.entities.is_empty()
}

pub(super) fn select_browser_block(
    state: &GuiCommandState,
    document: u64,
    sketch: oblikovati_foundation::DocumentSketchId,
    instance: oblikovati_foundation::SketchLocalEntityId,
) -> bool {
    state.document == Some(document)
        && state.authoring == GuiAuthoringContext::Sketch
        && state.sketch_at_ready
        && !state.transaction_open
        && state.browser.as_ref().is_some_and(|browser| {
            browser
                .block_instances
                .iter()
                .any(|row| row.sketch == sketch && row.id == instance)
        })
}

pub(super) fn glyph_context(
    _state: &GuiCommandState,
    _token: u64,
    _expected: Option<oblikovati_foundation::SketchConstraintId>,
) -> bool {
    false
}

pub(super) fn context_candidate(
    _state: &GuiCommandState,
    _token: u64,
    _entity: oblikovati_foundation::SketchLocalEntityId,
) -> bool {
    false
}

pub(super) fn context_dimension(
    _state: &GuiCommandState,
    _token: u64,
    _dimension: oblikovati_foundation::SketchConstraintId,
) -> bool {
    false
}

pub(super) fn dimension_action(
    state: &GuiCommandState,
    action: &crate::GuiDimensionAction,
) -> bool {
    match action {
        crate::GuiDimensionAction::Start => {
            state.authoring == GuiAuthoringContext::Sketch && !state.transaction_open
        }
        crate::GuiDimensionAction::SetOrientation(_) => {
            !state.transaction_open && state.dimension_orientation.is_some()
        }
        crate::GuiDimensionAction::SetType(_) => {
            !state.transaction_open && state.dimension_type.is_some()
        }
        crate::GuiDimensionAction::ToggleSelectedDriven
        | crate::GuiDimensionAction::OpenProperties => {
            state.sketch_at_ready && !state.transaction_open
        }
        crate::GuiDimensionAction::DismissStyleError => state.driven_style_error.is_some(),
        crate::GuiDimensionAction::SetSelectionPriority(_) => {
            state.sketch_at_ready && !state.transaction_open
        }
        crate::GuiDimensionAction::CloseProperties => false,
        crate::GuiDimensionAction::SetDisplayType(_) => {
            state.authoring == GuiAuthoringContext::Sketch && !state.transaction_open
        }
        crate::GuiDimensionAction::Apply { id, .. } => {
            !state.transaction_open
                && state
                    .dimension_draft
                    .as_ref()
                    .is_some_and(|draft| draft.id == *id)
        }
        crate::GuiDimensionAction::Cancel { id } => state
            .dimension_draft
            .as_ref()
            .is_some_and(|draft| draft.id == *id),
    }
}

pub(super) fn format_available(state: &GuiCommandState) -> bool {
    state.authoring == GuiAuthoringContext::Sketch
        && state.sketch_format_available
        && !state.transaction_open
}

pub(super) fn placement_available(state: &GuiCommandState, tool: crate::GuiSketchTool) -> bool {
    (tool != crate::GuiSketchTool::Point || !state.sketch_formats.construction)
        && !state.transaction_open
        && (state.authoring == GuiAuthoringContext::Sketch
            || state.placement_sketch_entry().is_some())
}

pub(super) fn settings_available(state: &GuiCommandState, document: u64) -> bool {
    state.document == Some(document)
        && state.document_sketch_settings.is_some()
        && !state.transaction_open
}

pub(super) fn enabled(action: &GuiShellAction, state: &GuiCommandState) -> Option<bool> {
    Some(match action {
        GuiShellAction::SectionView(_) => state.document.is_some(),
        GuiShellAction::SketchMove(action) => {
            crate::declarative::operation_dialogs::sketch_move::sketch_move_enabled(state, *action)
        }
        GuiShellAction::SelectContextConstraintGlyph { token, glyph }
        | GuiShellAction::HideContextConstraintGlyph { token, glyph }
        | GuiShellAction::DeleteContextConstraintGlyph { token, glyph } => {
            glyph_context(state, *token, Some(*glyph))
        }
        GuiShellAction::SetContextConstraintGlyphs { token, .. } => {
            glyph_context(state, *token, None)
        }
        GuiShellAction::ExplodeSketchContext { token, instance } => {
            explode_context(state, *token, *instance)
        }
        GuiShellAction::SelectSketchContextCandidate { token, entity } => {
            context_candidate(state, *token, *entity)
        }
        GuiShellAction::SelectSketchContextDimension { token, dimension } => {
            context_dimension(state, *token, *dimension)
        }
        GuiShellAction::DismissSketchPlacementFailure | GuiShellAction::SelectSketchHudField(_) => {
            false
        }
        GuiShellAction::PlaceSketchBlock(name) => {
            state.authoring == GuiAuthoringContext::Sketch
                && !state.transaction_open
                && state.sketch_block_names.contains(name)
        }
        GuiShellAction::SelectBrowserBlock {
            document,
            sketch,
            instance,
            ..
        }
        | GuiShellAction::ExplodeSketchBlock {
            document,
            sketch,
            instance,
        } => select_browser_block(state, *document, *sketch, *instance),
        GuiShellAction::OpenInferenceScope => {
            state.sketch_at_ready
                && state.sketch_inference_scope.is_some()
                && !state.transaction_open
        }
        GuiShellAction::SelectInferenceGeometry(None)
        | GuiShellAction::SelectBlockGeometry(false) => true,
        GuiShellAction::SelectInferenceGeometry(Some(_))
        | GuiShellAction::SetInferenceScope(_)
        | GuiShellAction::SelectBlockGeometry(true) => {
            state.sketch_at_ready && !state.transaction_open
        }
        GuiShellAction::CreateSketchBlock(name) => create_block(state, name),
        _ => return None,
    })
}
