// SPDX-License-Identifier: GPL-2.0-only
//! Command requests and actions for creating, editing, and deleting drawing Break Out operations.
use crate::declarative::view_models::drawing::{
    GuiDrawingBreakOutDepthMode as DrawingBreakOutDepthMode,
    GuiDrawingCropBoundary as DrawingCropBoundary,
};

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
        use super::drawing_break::drawing_view_action_ready as ready;
        match self {
            Self::Create(req) => {
                ready(state, req.drawing, &req.view_name)
                    && !req.source_sketch.trim().is_empty()
                    && req.depth_mm.is_finite()
                    && req.boundary.clone().normalized().is_ok()
            }
            Self::Edit(req) => {
                ready(state, req.drawing, &req.view_name)
                    && !req.break_out_name.trim().is_empty()
                    && req.depth_mm.is_finite()
            }
            Self::Delete(req) => {
                ready(state, req.drawing, &req.view_name) && !req.break_out_name.trim().is_empty()
            }
        }
    }
}
