// SPDX-License-Identifier: GPL-2.0-only
//! Command requests and actions for creating, editing, and deleting drawing Break Out operations.
use oblikovati_model::drawing::{DrawingBreakOutDepthMode, DrawingCropBoundary};

/// Request to add a Break Out operation to a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBreakOutCreateRequest {
    pub drawing: u64,
    pub view_name: String,
    pub boundary: DrawingCropBoundary,
    pub source_sketch: String,
    pub depth_mode: DrawingBreakOutDepthMode,
    pub depth_mm: f64,
    pub depth_point_mm: Option<[f64; 2]>,
    pub target_part: Option<String>,
    pub section_all_parts: bool,
    pub components_within_section_cut: bool,
}

/// Request to update an existing Break Out operation on a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBreakOutEditRequest {
    pub drawing: u64,
    pub view_name: String,
    pub break_out_name: String,
    pub depth_mode: DrawingBreakOutDepthMode,
    pub depth_mm: f64,
    pub depth_point_mm: Option<[f64; 2]>,
    pub target_part: Option<String>,
    pub section_all_parts: bool,
    pub components_within_section_cut: bool,
}

/// Request to remove a Break Out operation from a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBreakOutDeleteRequest {
    pub drawing: u64,
    pub view_name: String,
    pub break_out_name: String,
}

/// Actions dispatched by the drawing Break Out UI.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingBreakOutAction {
    Create(GuiDrawingBreakOutCreateRequest),
    Edit(GuiDrawingBreakOutEditRequest),
    Delete(GuiDrawingBreakOutDeleteRequest),
}

impl GuiDrawingBreakOutAction {
    pub(crate) fn enabled(&self, state: &crate::GuiCommandState) -> bool {
        let base_ok = |drawing: u64, view_name: &str| {
            state.document == Some(drawing)
                && !state.drawing_updates_deferred
                && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                && !state.transaction_open
                && !view_name.trim().is_empty()
        };
        match self {
            Self::Create(req) => {
                base_ok(req.drawing, &req.view_name)
                    && !req.source_sketch.trim().is_empty()
                    && req.depth_mm.is_finite()
                    && req.boundary.clone().normalized().is_ok()
            }
            Self::Edit(req) => {
                base_ok(req.drawing, &req.view_name)
                    && !req.break_out_name.trim().is_empty()
                    && req.depth_mm.is_finite()
            }
            Self::Delete(req) => {
                base_ok(req.drawing, &req.view_name) && !req.break_out_name.trim().is_empty()
            }
        }
    }
}
