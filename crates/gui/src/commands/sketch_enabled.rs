// SPDX-License-Identifier: GPL-2.0-only
//! Admission for a sketch attached to one current face (#4050).
use super::*;

pub(super) fn explode_context(
    state: &GuiCommandState,
    token: u64,
    instance: oblikovati_model::sketch::SketchEntityId,
) -> bool {
    state.sketch_at_ready
        && !state.transaction_open
        && state
            .sketch_context
            .as_ref()
            .is_some_and(|context| context.token == token && context.block == Some(instance))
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
    sketch: oblikovati_model::document_sketch::DocumentSketchId,
    instance: oblikovati_model::sketch::SketchEntityId,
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
    state: &GuiCommandState,
    token: u64,
    expected: Option<oblikovati_model::sketch::SketchConstraintId>,
) -> bool {
    state.sketch_at_ready
        && state.sketch_context.as_ref().is_some_and(|context| {
            context.token == token
                && (context.glyph.is_some()
                    || !context.glyph_candidates.is_empty()
                    || !context.constraint_candidates.is_empty())
                && expected.is_none_or(|glyph| {
                    context.glyph == Some(glyph)
                        || context.constraint_candidates.contains(&glyph)
                        || context
                            .glyph_candidates
                            .iter()
                            .any(|candidate| candidate.constraint == glyph)
                })
        })
}

pub(super) fn context_candidate(
    state: &GuiCommandState,
    token: u64,
    entity: oblikovati_model::sketch::SketchEntityId,
) -> bool {
    state.sketch_at_ready
        && state.sketch_context.as_ref().is_some_and(|context| {
            context.token == token && context.candidates.iter().any(|item| item.entity == entity)
        })
}

pub(super) fn context_dimension(
    state: &GuiCommandState,
    token: u64,
    dimension: oblikovati_model::sketch::SketchConstraintId,
) -> bool {
    state.sketch_at_ready
        && state.sketch_context.as_ref().is_some_and(|context| {
            context.token == token && context.dimension_candidates.contains(&dimension)
        })
}

pub(super) fn dimension_action(
    state: &GuiCommandState,
    action: &crate::GuiDimensionAction,
) -> bool {
    match action {
        crate::GuiDimensionAction::Start => {
            state.authoring == GuiAuthoringContext::Sketch && !state.transaction_open
        }
        crate::GuiDimensionAction::AutoDimension(sub) => match sub {
            crate::GuiAutoDimensionAction::Start => {
                state.authoring == GuiAuthoringContext::Sketch && !state.transaction_open
            }
            crate::GuiAutoDimensionAction::Done => state.auto_dimension.is_some(),
            _ => state.auto_dimension.is_some() && !state.transaction_open,
        },
        crate::GuiDimensionAction::SetOrientation(_) => {
            !state.transaction_open && state.dimension_orientation.is_some()
        }
        crate::GuiDimensionAction::SetType(_) => {
            !state.transaction_open && state.dimension_type.is_some()
        }
        crate::GuiDimensionAction::ToggleSelectedDriven
        | crate::GuiDimensionAction::OpenProperties => {
            state.sketch_at_ready
                && !state.transaction_open
                && state.sketch_context.as_ref().is_some_and(|context| {
                    context.selection_kind == Some(crate::GuiSketchSelectionContext::Dimension)
                })
        }
        crate::GuiDimensionAction::DismissStyleError => state.driven_style_error.is_some(),
        crate::GuiDimensionAction::SetSelectionPriority(_) => {
            state.sketch_at_ready && !state.transaction_open
        }
        crate::GuiDimensionAction::CloseProperties => state.dimension_properties.is_some(),
        crate::GuiDimensionAction::ApplyProperties(_)
        | crate::GuiDimensionAction::ApplyDocumentSettings(_) => {
            !state.transaction_open && state.dimension_properties.is_some()
        }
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

pub(super) fn open_pattern(
    state: &GuiCommandState,
    sketch: oblikovati_model::document_sketch::DocumentSketchId,
    pattern: oblikovati_model::sketch::SketchEntityId,
) -> bool {
    state.sketch_pattern_available
        && state.sketch_at_ready
        && !state.transaction_open
        && state.active_sketch == Some(sketch)
        && state.browser.as_ref().is_some_and(|browser| {
            browser.rectangular_patterns.iter().any(|row| {
                row.sketch == sketch
                    && row.pattern.id == pattern
                    && row.spacing.is_ok()
                    && row
                        .pattern
                        .definition
                        .counts
                        .iter()
                        .all(|count| i32::try_from(*count).is_ok())
            })
        })
}

pub(super) fn sketch_move(state: &GuiCommandState, action: crate::GuiSketchMoveAction) -> bool {
    match action {
        crate::GuiSketchMoveAction::Start => state.sketch_at_ready && !state.transaction_open,
        crate::GuiSketchMoveAction::Done => state.sketch_move.is_some(),
        crate::GuiSketchMoveAction::SetOptimizeSingle(_)
        | crate::GuiSketchMoveAction::SetCopy(_) => state
            .sketch_move
            .is_some_and(|status| status.stage == crate::GuiSketchMoveStage::Geometry),
        crate::GuiSketchMoveAction::CancelRejection => state.sketch_move.is_some_and(|status| {
            matches!(
                status.stage,
                crate::GuiSketchMoveStage::ZeroDisplacement
                    | crate::GuiSketchMoveStage::ConstrainedRejection
            )
        }),
        crate::GuiSketchMoveAction::RespondConstraintRemoval(_) => {
            state.sketch_move.is_some_and(|status| {
                status.stage == crate::GuiSketchMoveStage::ConfirmConstraintRemoval
            })
        }
        crate::GuiSketchMoveAction::ChooseBase => {
            state.sketch_move.is_some_and(|status| {
                status.stage == crate::GuiSketchMoveStage::Geometry && status.selection_count > 0
            }) && !state.transaction_open
        }
    }
}

pub(super) fn sketch_copy(state: &GuiCommandState, action: crate::GuiSketchCopyAction) -> bool {
    match action {
        crate::GuiSketchCopyAction::Start => state.sketch_at_ready && !state.transaction_open,
        crate::GuiSketchCopyAction::Done
        | crate::GuiSketchCopyAction::Select
        | crate::GuiSketchCopyAction::SetOptimizeSingle(_)
        | crate::GuiSketchCopyAction::SetClipboard(_) => state.sketch_copy.is_some(),
        crate::GuiSketchCopyAction::ChooseBase => {
            state.sketch_copy.is_some_and(|status| {
                status.selection_count > 0 && status.stage != crate::GuiSketchCopyStage::Base
            }) && !state.transaction_open
        }
    }
}

pub(super) fn sketch_rotate(
    state: &GuiCommandState,
    action: &crate::GuiSketchRotateAction,
) -> bool {
    use crate::{GuiSketchRotateAction as Action, GuiSketchRotateStage as Stage};
    match action {
        Action::Start => state.sketch_at_ready && !state.transaction_open,
        Action::Done
        | Action::Select
        | Action::SetOptimizeSingle(_)
        | Action::SetCopy(_)
        | Action::SetDimPolicy(_)
        | Action::SetGeomPolicy(_)
        | Action::SelectFeatureDimension
        | Action::OpenParameters
        | Action::SelectRecentAngle(_)
        | Action::ConfirmPreciseCenter => state.sketch_rotate.is_some(),
        Action::ChooseCenter => {
            state
                .sketch_rotate
                .as_ref()
                .is_some_and(|status| status.selection_count > 0 && status.stage != Stage::Center)
                && !state.transaction_open
        }
        Action::SetAngle(_) | Action::SetAngleSelectedAll(_) => state
            .sketch_rotate
            .as_ref()
            .is_some_and(|status| status.stage == Stage::Angle),
        Action::RespondConstraintRemoval(_) => state
            .sketch_rotate
            .as_ref()
            .is_some_and(|status| status.stage == Stage::ConfirmConstraintRemoval),
        Action::Apply => {
            state
                .sketch_rotate
                .as_ref()
                .is_some_and(|status| status.stage == Stage::Angle && status.apply_enabled)
                && !state.transaction_open
        }
        Action::CancelRejection => state
            .sketch_rotate
            .as_ref()
            .is_some_and(|status| status.stage == Stage::ConstrainedRejection),
    }
}

pub(super) fn sketch_circular_pattern(
    state: &GuiCommandState,
    action: &crate::GuiSketchCircularPatternAction,
) -> bool {
    use crate::GuiSketchCircularPatternAction as Action;
    match action {
        Action::Start => state.sketch_at_ready && !state.transaction_open,
        Action::Edit { sketch, .. } => {
            state.sketch_at_ready && !state.transaction_open && state.active_sketch == Some(*sketch)
        }
        Action::SelectBrowserEntry { sketch, .. } => {
            state.active_sketch == Some(*sketch) && !state.transaction_open
        }
        Action::Ok => {
            state
                .sketch_circular_pattern
                .as_ref()
                .is_some_and(|status| status.ok_enabled)
                && !state.transaction_open
        }
        _ => state.sketch_circular_pattern.is_some(),
    }
}

pub(super) fn sketch_scale(state: &GuiCommandState, action: &crate::GuiSketchScaleAction) -> bool {
    use crate::{GuiSketchScaleAction as Action, GuiSketchScaleStage as Stage};
    match action {
        Action::Start => state.sketch_at_ready && !state.transaction_open,
        Action::Done
        | Action::Select
        | Action::SetOptimizeSingle(_)
        | Action::SetDimPolicy(_)
        | Action::SetGeomPolicy(_)
        | Action::StartMeasure
        | Action::SelectFeatureDimension
        | Action::OpenParameters
        | Action::DismissFactorMenu
        | Action::SelectRecentFactor(_)
        | Action::SetPromptFrequency(_) => state.sketch_scale.is_some(),
        Action::ChooseBasePoint => {
            state.sketch_scale.as_ref().is_some_and(|status| {
                status.selection_count > 0 && status.stage != Stage::BasePoint
            }) && !state.transaction_open
        }
        Action::SetFactor(_) | Action::SetFactorSelectedAll(_) => state.sketch_scale.is_some(),
        Action::RespondDimRelax(_) => state
            .sketch_scale
            .as_ref()
            .is_some_and(|status| status.stage == Stage::ConfirmDimRelax),
        Action::RespondGeomRemove(_) => state
            .sketch_scale
            .as_ref()
            .is_some_and(|status| status.stage == Stage::ConfirmGeomRemove),
        Action::Apply => {
            state
                .sketch_scale
                .as_ref()
                .is_some_and(|status| status.stage == Stage::Factor && status.apply_enabled)
                && !state.transaction_open
        }
        Action::CancelRejection => state
            .sketch_scale
            .as_ref()
            .is_some_and(|status| status.stage == Stage::ConstrainedRejection),
    }
}

pub(super) fn sketch_stretch(
    state: &GuiCommandState,
    action: &crate::GuiSketchStretchAction,
) -> bool {
    use crate::{GuiSketchStretchAction as Action, GuiSketchStretchStage as Stage};
    match action {
        Action::Start => state.sketch_at_ready && !state.transaction_open,
        Action::Done
        | Action::Select
        | Action::SelectAll
        | Action::SetOptimizeSingle(_)
        | Action::SetDimPolicy(_)
        | Action::SetGeomPolicy(_)
        | Action::SetPromptFrequency(_) => state.sketch_stretch.is_some(),
        Action::ChooseBasePoint => {
            state
                .sketch_stretch
                .is_some_and(|status| status.stage != Stage::BasePoint)
                && !state.transaction_open
        }
        Action::RespondDimRelax(_) => state
            .sketch_stretch
            .is_some_and(|status| status.stage == Stage::ConfirmDimRelax),
        Action::RespondGeomRemove(_) => state
            .sketch_stretch
            .is_some_and(|status| status.stage == Stage::ConfirmGeomRemove),
        Action::CancelRejection => state
            .sketch_stretch
            .is_some_and(|status| status.stage == Stage::ConstrainedRejection),
    }
}

pub(super) fn sketch_mirror(
    state: &GuiCommandState,
    action: &crate::GuiSketchMirrorAction,
) -> bool {
    use crate::GuiSketchMirrorAction as Action;
    match action {
        Action::Start => state.sketch_at_ready && !state.transaction_open,
        Action::Select | Action::ChooseMirrorLine | Action::Done => state.sketch_mirror.is_some(),
        Action::SetSelfSymmetric(_) => state
            .sketch_mirror
            .is_some_and(|status| status.self_symmetric_available),
        Action::Apply => {
            state
                .sketch_mirror
                .is_some_and(|status| status.apply_enabled)
                && !state.transaction_open
        }
    }
}

pub(super) fn enabled(action: &GuiShellAction, state: &GuiCommandState) -> Option<bool> {
    Some(match action {
        GuiShellAction::SketchCurvature(action) => action.enabled(state),
        GuiShellAction::SketchSpline(action) => action.enabled(state),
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
        GuiShellAction::PreviewSketchPattern(None) => true,
        GuiShellAction::OpenSketchPattern { sketch, pattern } => {
            open_pattern(state, *sketch, *pattern)
        }
        GuiShellAction::PreviewSketchPattern(Some(_))
        | GuiShellAction::CreateSketchPattern(_)
        | GuiShellAction::PreviewSketchPatternEdit { .. }
        | GuiShellAction::EditSketchPattern { .. } => {
            state.sketch_pattern_available && state.sketch_at_ready && !state.transaction_open
        }
        GuiShellAction::SketchText(action) => action.enabled(state),
        GuiShellAction::SketchGeometryText(action) => action.enabled(state),
        GuiShellAction::SketchTrim(action) => action.enabled(state),
        GuiShellAction::SketchExtend(action) => action.enabled(state),
        GuiShellAction::SketchSplit(action) => action.enabled(state),
        GuiShellAction::SketchOffset(action) => action.enabled(state),
        GuiShellAction::SketchProjectGeometry(action) => action.enabled(state),
        GuiShellAction::SketchMove(action) => sketch_move(state, *action),
        GuiShellAction::SketchCopy(action) => sketch_copy(state, *action),
        GuiShellAction::SketchRotate(action) => sketch_rotate(state, action),
        GuiShellAction::SketchCircularPattern(action) => sketch_circular_pattern(state, action),
        GuiShellAction::SketchScale(action) => sketch_scale(state, action),
        GuiShellAction::SketchStretch(action) => sketch_stretch(state, action),
        GuiShellAction::SketchMirror(action) => sketch_mirror(state, action),
        GuiShellAction::SketchChamfer(_) => state.sketch_chamfer.is_some(),
        GuiShellAction::SketchFillet(_) => state.sketch_fillet.is_some(),
        GuiShellAction::SketchPolygon(_) => state.sketch_polygon.is_some(),
        GuiShellAction::SketchBlock(action) => action.enabled(state),
        GuiShellAction::SketchImage(action) => {
            crate::sketch::image_state::action_enabled(state, action)
        }
        GuiShellAction::SketchEquationCurve(_) => crate::sketch::equation_curve::enabled(state),
        GuiShellAction::DismissSketchPlacementFailure => state.sketch_placement_failure.is_some(),
        GuiShellAction::SelectSketchHudField(_) => state.sketch_hud.is_some(),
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
        GuiShellAction::SelectInferenceGeometry(None) => true,
        GuiShellAction::SelectInferenceGeometry(Some(_)) | GuiShellAction::SetInferenceScope(_) => {
            state.sketch_at_ready && !state.transaction_open
        }
        GuiShellAction::SelectBlockGeometry(false) => true,
        GuiShellAction::SelectBlockGeometry(true) => {
            state.sketch_at_ready && !state.transaction_open
        }
        GuiShellAction::CreateSketchBlock(name) => create_block(state, name),
        GuiShellAction::SketchDoctor(action) => action.enabled(state),
        GuiShellAction::SketchAcadImport(action) => action.enabled(state),
        _ => return None,
    })
}
