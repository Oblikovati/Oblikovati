// SPDX-License-Identifier: GPL-2.0-only
//! Admission for sketch authoring actions (#4050).

use super::{in_front, is_type, takes_edits};
use crate::{
    GuiAuthoringContext, GuiCommandState, GuiDimensionAction, GuiShellAction as Action,
    GuiSketchTool, declarative::operation_dialogs::sketch_move::sketch_move_enabled,
};
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_foundation::DocumentSketchId;

pub(super) fn offers(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let asks = [
        in_browser,
        styles,
        starts,
        edits,
        marks,
        tool_menu,
        typed_input,
    ];
    asks.iter().find_map(|ask| ask(action, state))
}

/// The rows of the sketches in the browser.
fn in_browser(action: &Action, state: &GuiCommandState) -> Option<bool> {
    Some(match action {
        Action::SelectBrowserSketch {
            document, sketch, ..
        }
        | Action::SetSketchVisibility {
            document, sketch, ..
        } => takes_edits(state, *document) && has_sketch(state, *sketch),
        Action::EditSketch { document, sketch } => can_open(state, *document, *sketch),
        Action::SetDocumentSketchSettings { document, .. } => {
            takes_edits(state, *document) && state.document_sketch_settings.is_some()
        }
        _ => return None,
    })
}

/// The Geometry Properties of a sketch, a block, or the curves of a 3D sketch.
fn styles(action: &Action, state: &GuiCommandState) -> Option<bool> {
    Some(match action {
        Action::SetSketchLineStyle { document, .. }
        | Action::SetBlockStyle { document, .. }
        | Action::SetSpatialCurveStyle { document, .. } => takes_edits(state, *document),
        Action::OpenSpatialCurveStyle(shown) => {
            state.document.is_some() && !shown.curves.is_empty()
        }
        _ => return None,
    })
}

fn can_open(state: &GuiCommandState, document: u64, sketch: DocumentSketchId) -> bool {
    in_front(state, document)
        && state.authoring != GuiAuthoringContext::Sketch
        && has_sketch(state, sketch)
}

fn has_sketch(state: &GuiCommandState, sketch: DocumentSketchId) -> bool {
    let browser = state.browser.as_ref();
    browser.is_some_and(|browser| browser.sketches.iter().any(|row| row.id == sketch))
}

/// A new sketch in a part, or in an assembly for its own features.
fn starts(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let is_start = matches!(
        action,
        Action::ChooseSketchPlane
            | Action::ChooseSketchPlaneForExtrude
            | Action::StartSketchOn(_)
            | Action::StartSketchOnDatum(_)
            | Action::StartSketchAt { .. }
    );
    let in_assembly =
        is_type(state, DOCUMENT_ASSEMBLY) && state.authoring == GuiAuthoringContext::OtherDocument;
    let takes_sketch = state.authoring == GuiAuthoringContext::Part || in_assembly;
    is_start.then_some(takes_sketch && state.active_spatial_sketch.is_none())
}

/// The tools of the open sketch.
fn edits(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let in_sketch = in_open_sketch(state);
    Some(match action {
        Action::ConstrainSketch(_)
        | Action::FinishSketch
        | Action::Measure(_)
        | Action::RemoveSketchRelations(_) => in_sketch,
        Action::DeleteSketchSelection => in_sketch && state.sketch_delete_available,
        Action::ToggleCenterPointFormat => {
            (in_sketch && state.sketch_format_available)
                || (state.active_spatial_sketch.is_some() && !state.transaction_open)
        }
        Action::ToggleSketchFormat(_) => in_sketch && state.sketch_format_available,
        Action::PlaceSketchTool(tool) => placement_available(state, *tool),
        Action::SketchMove(action) => sketch_move_enabled(state, *action),
        Action::Dimension(action) => dimension_action(state, action),
        _ => return None,
    })
}

fn in_open_sketch(state: &GuiCommandState) -> bool {
    state.authoring == GuiAuthoringContext::Sketch && !state.transaction_open
}

fn placement_available(state: &GuiCommandState, tool: GuiSketchTool) -> bool {
    (tool != GuiSketchTool::Point || !state.sketch_formats.construction)
        && !state.transaction_open
        && (state.authoring == GuiAuthoringContext::Sketch
            || state.placement_sketch_entry().is_some())
}

fn dimension_action(state: &GuiCommandState, action: &GuiDimensionAction) -> bool {
    let idle = !state.transaction_open;
    match action {
        GuiDimensionAction::Start => in_open_sketch(state),
        GuiDimensionAction::SetMeasure(_) => state.dimension_tool_active && idle,
        GuiDimensionAction::CloseProperties | GuiDimensionAction::DismissRefusal => {
            state.dimension_properties.is_some()
        }
        GuiDimensionAction::ApplyProperties(_) => state.dimension_properties.is_some() && idle,
        GuiDimensionAction::ToggleSelectedDriven
        | GuiDimensionAction::OpenProperties
        | GuiDimensionAction::SetDisplay(_)
        | GuiDimensionAction::SetSelectionPriority(_) => state.sketch_at_ready && idle,
    }
}

/// The marks of the relations, in a 2D and in a 3D sketch.
fn marks(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let in_spatial = state.active_spatial_sketch.is_some() && !state.transaction_open;
    Some(match action {
        Action::DismissConstraintDialog | Action::MakeRefusedDimensionDriven => true,
        Action::HideSketchConstraint(_)
        | Action::SketchPickCue(_)
        | Action::SetSketchConstraintMarks(_)
        | Action::SetConstraintFilters(_)
        | Action::CurvatureSettings(_)
        | Action::SplineTension(_)
        | Action::AnswerCloseLoop(_)
        | Action::SketchDoctor(_)
        | Action::ShowOnlySketch(_)
        | Action::CloseConstraintFilters => in_open_sketch(state) || in_spatial,
        Action::RemoveSpatialRelations(_) => in_spatial,
        _ => return None,
    })
}

/// The menus of the commands that draw in the open sketch.
fn tool_menu(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let is_menu = matches!(
        action,
        Action::Line(_)
            | Action::SketchPattern(_)
            | Action::Offset(_)
            | Action::SketchImage(_)
            | Action::SketchImport(_)
            | Action::CurveFormat(_)
            | Action::PathText(_)
    );
    is_menu.then(|| state.active_sketch.is_some() && !state.transaction_open)
}

/// Typed values and positions.
fn typed_input(action: &Action, state: &GuiCommandState) -> Option<bool> {
    let idle = !state.transaction_open;
    let ready = state.sketch_at_ready && idle;
    let is_open = state.active_sketch.is_some() && idle;
    Some(match action {
        Action::OpenInferenceScope => ready && state.sketch_inference_scope.is_some(),
        Action::SetInferenceScope(_) => ready,
        // A typed position needs a tool that takes it (#4429).
        Action::OpenPreciseInput => {
            is_open && (!state.sketch_at_ready || state.sketch_move.is_some())
        }
        Action::ClosePreciseInput | Action::PreviewPrecisePoint(_) => state.active_sketch.is_some(),
        Action::EnterPrecisePoint(_) | Action::PreciseTriad(_) => is_open,
        Action::EditDimensionValue(_) => {
            (state.sketch_at_ready || state.dimension_tool_active) && idle
        }
        _ => return None,
    })
}
