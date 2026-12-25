// SPDX-License-Identifier: GPL-2.0-only
//! Admission for sketch authoring actions (#4050).
use super::*;

pub(super) fn delete_selection(state: &GuiCommandState) -> bool {
    state.authoring == GuiAuthoringContext::Sketch
        && state.sketch_delete_available
        && !state.transaction_open
}

pub(super) fn dimension_action(
    state: &GuiCommandState,
    action: &crate::GuiDimensionAction,
) -> bool {
    match action {
        crate::GuiDimensionAction::Start => {
            state.authoring == GuiAuthoringContext::Sketch && !state.transaction_open
        }
        crate::GuiDimensionAction::SetMeasure(_) => {
            state.dimension_tool_active && !state.transaction_open
        }
        crate::GuiDimensionAction::CloseProperties | crate::GuiDimensionAction::DismissRefusal => {
            state.dimension_properties.is_some()
        }
        crate::GuiDimensionAction::ApplyProperties(_) => {
            state.dimension_properties.is_some() && !state.transaction_open
        }
        crate::GuiDimensionAction::ToggleSelectedDriven
        | crate::GuiDimensionAction::OpenProperties
        | crate::GuiDimensionAction::SetDisplay(_)
        | crate::GuiDimensionAction::SetSelectionPriority(_) => {
            state.sketch_at_ready && !state.transaction_open
        }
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
        // A block takes the geometry of the sketch that is open (#4429).
        GuiShellAction::Command("Sketch.CreateBlock") => {
            state.active_sketch.is_some() && !state.transaction_open
        }
        GuiShellAction::OpenInferenceScope => {
            state.sketch_at_ready
                && state.sketch_inference_scope.is_some()
                && !state.transaction_open
        }
        // A typed position needs a tool that takes it (#4429).
        GuiShellAction::OpenPreciseInput => {
            state.active_sketch.is_some() && !state.sketch_at_ready && !state.transaction_open
        }
        GuiShellAction::Line(_)
        | GuiShellAction::EnterPrecisePoint(_)
        | GuiShellAction::PreciseTriad(_) => {
            state.active_sketch.is_some() && !state.transaction_open
        }
        GuiShellAction::SetInferenceScope(_) => state.sketch_at_ready && !state.transaction_open,
        _ => return None,
    })
}
