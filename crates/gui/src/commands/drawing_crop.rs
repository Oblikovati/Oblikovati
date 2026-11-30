// SPDX-License-Identifier: GPL-2.0-only
//! Command requests and actions for drawing view crops and view-owned drawing sketches.
use oblikovati_model::drawing::{DrawingCropBoundary, DrawingViewSketchEntity};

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
        let base_ok = |drawing: u64, view_name: &str| {
            state.document == Some(drawing)
                && !state.drawing_updates_deferred
                && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                && !state.transaction_open
                && !view_name.trim().is_empty()
        };
        match self {
            Self::Create(req) => {
                base_ok(req.drawing, &req.view_name) && req.boundary.clone().normalized().is_ok()
            }
            Self::SetCutLines(req) => base_ok(req.drawing, &req.view_name),
            Self::Delete(req) => base_ok(req.drawing, &req.view_name),
            Self::SaveSketch(req) => base_ok(req.drawing, &req.view_name),
        }
    }
}
