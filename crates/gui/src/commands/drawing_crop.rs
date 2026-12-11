// SPDX-License-Identifier: GPL-2.0-only
//! Command requests and actions for drawing view crops and view-owned drawing sketches.
use crate::declarative::view_models::drawing::{
    GuiDrawingCropBoundary as DrawingCropBoundary,
    GuiDrawingViewSketchEntity as DrawingViewSketchEntity,
};

/// Request to attach or replace a crop boundary on a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingCropCreateRequest {
    pub drawing: u64,
    pub view_name: String,
    pub boundary: DrawingCropBoundary,
    pub source_sketch: Option<String>,
    pub display_cut_lines: bool,
}

/// Request to toggle crop cut-line display on a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingCropCutLinesRequest {
    pub drawing: u64,
    pub view_name: String,
    pub display_cut_lines: bool,
}

/// Request to delete the crop operation on a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingCropDeleteRequest {
    pub drawing: u64,
    pub view_name: String,
}

/// Request to create or update a view-owned sketch on a drawing view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingViewSketchSaveRequest {
    pub drawing: u64,
    pub view_name: String,
    pub sketch_name: Option<String>,
    pub entities: Vec<DrawingViewSketchEntity>,
}

/// Actions dispatched by the drawing Crop and view-sketch UI.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingCropAction {
    Create(GuiDrawingCropCreateRequest),
    SetCutLines(GuiDrawingCropCutLinesRequest),
    Delete(GuiDrawingCropDeleteRequest),
    SaveSketch(GuiDrawingViewSketchSaveRequest),
}

impl GuiDrawingCropAction {
    pub(crate) fn enabled(&self, state: &crate::GuiCommandState) -> bool {
        use super::drawing_break::drawing_view_action_ready as ready;
        match self {
            Self::Create(req) => {
                ready(state, req.drawing, &req.view_name)
                    && req.boundary.clone().normalized().is_ok()
            }
            Self::SetCutLines(req) => ready(state, req.drawing, &req.view_name),
            Self::Delete(req) => ready(state, req.drawing, &req.view_name),
            Self::SaveSketch(req) => ready(state, req.drawing, &req.view_name),
        }
    }
}
