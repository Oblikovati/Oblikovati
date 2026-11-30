// SPDX-License-Identifier: GPL-2.0-only
//! Command requests and actions for creating, editing, and deleting drawing Slice operations.

/// Request to add a Slice operation to a drawing view from a related view's sketch.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingSliceCreateRequest {
    pub drawing: u64,
    pub view_name: String,
    pub source_view: String,
    pub source_sketch: String,
    pub slice_line_mm: [[f64; 2]; 2],
    pub slice_whole_part: bool,
}

/// Request to update an existing Slice operation on a drawing view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDrawingSliceEditRequest {
    pub drawing: u64,
    pub view_name: String,
    pub slice_name: String,
    pub slice_whole_part: bool,
}

/// Request to remove a Slice operation from a drawing view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDrawingSliceDeleteRequest {
    pub drawing: u64,
    pub view_name: String,
    pub slice_name: String,
}

/// Actions dispatched by the drawing Slice UI.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingSliceAction {
    Create(GuiDrawingSliceCreateRequest),
    Edit(GuiDrawingSliceEditRequest),
    Delete(GuiDrawingSliceDeleteRequest),
}

impl GuiDrawingSliceAction {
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
                let [a, b] = req.slice_line_mm;
                let finite = [a, b].into_iter().flatten().all(f64::is_finite);
                let len = (b[0] - a[0]).hypot(b[1] - a[1]);
                base_ok(req.drawing, &req.view_name)
                    && !req.source_view.trim().is_empty()
                    && req.source_view != req.view_name
                    && !req.source_sketch.trim().is_empty()
                    && finite
                    && len >= 1e-4
            }
            Self::Edit(req) => {
                base_ok(req.drawing, &req.view_name) && !req.slice_name.trim().is_empty()
            }
            Self::Delete(req) => {
                base_ok(req.drawing, &req.view_name) && !req.slice_name.trim().is_empty()
            }
        }
    }
}
