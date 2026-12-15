// SPDX-License-Identifier: GPL-2.0-only
//! Command requests and actions for creating, editing, and deleting drawing view breaks.
use crate::declarative::view_models::drawing::{
    GuiDrawingBreakOrientation as DrawingBreakOrientation,
    GuiDrawingBreakStyle as DrawingBreakStyle,
};

/// Request to add a break operation to a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBreakCreateRequest {
    pub drawing: u64,
    pub view_name: String,
    pub style: DrawingBreakStyle,
    pub orientation: DrawingBreakOrientation,
    pub start_offset_mm: f64,
    pub end_offset_mm: f64,
    pub gap_mm: f64,
    pub display_amplitude: f64,
    pub symbols: u8,
    pub propagate_to_parent: bool,
}

/// Request to update an existing break operation on a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBreakEditRequest {
    pub drawing: u64,
    pub view_name: String,
    pub break_name: String,
    pub style: DrawingBreakStyle,
    pub orientation: DrawingBreakOrientation,
    pub gap_mm: f64,
    pub display_amplitude: f64,
    pub symbols: u8,
}

/// Request to remove a break operation from a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBreakDeleteRequest {
    pub drawing: u64,
    pub view_name: String,
    pub break_name: String,
}

/// Actions dispatched by the drawing Break UI.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingBreakAction {
    Create(GuiDrawingBreakCreateRequest),
    Edit(GuiDrawingBreakEditRequest),
    Delete(GuiDrawingBreakDeleteRequest),
}

pub(super) fn drawing_view_action_ready(
    state: &crate::GuiCommandState,
    drawing: u64,
    view_name: &str,
) -> bool {
    state.document == Some(drawing)
        && !state.drawing_updates_deferred
        && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
        && !state.transaction_open
        && !view_name.trim().is_empty()
}

impl GuiDrawingBreakAction {
    pub(crate) fn enabled(&self, state: &crate::GuiCommandState) -> bool {
        match self {
            Self::Create(req) => {
                drawing_view_action_ready(state, req.drawing, &req.view_name)
                    && req.start_offset_mm.is_finite()
                    && req.end_offset_mm.is_finite()
                    && (req.end_offset_mm - req.start_offset_mm).abs() >= 0.5
                    && req.gap_mm.is_finite()
                    && req.gap_mm > 0.0
            }
            Self::Edit(req) => {
                drawing_view_action_ready(state, req.drawing, &req.view_name)
                    && !req.break_name.trim().is_empty()
                    && req.gap_mm.is_finite()
                    && req.gap_mm > 0.0
            }
            Self::Delete(req) => {
                drawing_view_action_ready(state, req.drawing, &req.view_name)
                    && !req.break_name.trim().is_empty()
            }
        }
    }
}
