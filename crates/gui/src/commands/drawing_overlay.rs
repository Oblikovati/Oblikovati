// SPDX-License-Identifier: GPL-2.0-only
//! Command requests and actions for creating, editing, and deleting drawing Overlay views.
use crate::declarative::view_models::drawing::GuiDrawingOverlayLayer as DrawingOverlayLayer;
use oblikovati_api::types::DrawingViewStyle;

/// Request to add an Overlay view to a parent placed model view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDrawingOverlayCreateRequest {
    pub drawing: u64,
    pub parent_view: String,
    pub name: String,
    pub model_state: String,
    pub design_view: String,
    pub tangent_edges: bool,
    pub foreshortened: bool,
    pub user_work_features: bool,
    pub show_label: bool,
    pub label_format: String,
    pub style: DrawingViewStyle,
    pub layer: DrawingOverlayLayer,
}

/// Request to update an existing Overlay view on a parent placed model view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDrawingOverlayEditRequest {
    pub drawing: u64,
    pub parent_view: String,
    pub overlay_name: String,
    pub name: String,
    pub model_state: String,
    pub design_view: String,
    pub tangent_edges: bool,
    pub foreshortened: bool,
    pub user_work_features: bool,
    pub show_label: bool,
    pub label_format: String,
    pub style: DrawingViewStyle,
    pub layer: DrawingOverlayLayer,
}

/// Request to remove an Overlay view from a parent placed model view.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GuiDrawingOverlayDeleteRequest {
    pub drawing: u64,
    pub parent_view: String,
    pub overlay_name: String,
}

/// Actions dispatched by the drawing Overlay View UI.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum GuiDrawingOverlayAction {
    Create(Box<GuiDrawingOverlayCreateRequest>),
    Edit(Box<GuiDrawingOverlayEditRequest>),
    Delete(GuiDrawingOverlayDeleteRequest),
}

impl GuiDrawingOverlayAction {
    pub(crate) fn enabled(&self, state: &crate::GuiCommandState) -> bool {
        let base_ok = |drawing: u64, parent_view: &str| {
            state.document == Some(drawing)
                && !state.drawing_updates_deferred
                && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                && !state.transaction_open
                && !parent_view.trim().is_empty()
        };
        match self {
            Self::Create(req) => {
                base_ok(req.drawing, &req.parent_view)
                    && !req.model_state.trim().is_empty()
                    && !req.design_view.trim().is_empty()
            }
            Self::Edit(req) => {
                base_ok(req.drawing, &req.parent_view)
                    && !req.overlay_name.trim().is_empty()
                    && !req.model_state.trim().is_empty()
                    && !req.design_view.trim().is_empty()
            }
            Self::Delete(req) => {
                base_ok(req.drawing, &req.parent_view) && !req.overlay_name.trim().is_empty()
            }
        }
    }
}
