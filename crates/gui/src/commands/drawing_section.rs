// SPDX-License-Identifier: GPL-2.0-only
//! Command requests and actions for creating, previewing, and editing drawing section views.
use crate::declarative::view_models::drawing::{
    GuiSectionArrowheadStyle as SectionArrowheadStyle, GuiSectionCutEdges as SectionCutEdges,
    GuiSectionDepthMode as SectionDepthMode, GuiSectionMethod as SectionMethod,
};

/// A section drawing view derived from a cutting line on a parent view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingSectionViewRequest {
    pub drawing: u64,
    pub parent_view: String,
    pub identifier: String,
    pub scale: f64,
    pub style: String,
    pub show_label: bool,
    pub line_points_mm: Vec<[f64; 2]>,
    pub center: [f64; 2],
    pub reversed: bool,
    pub show_entire_line: bool,
    pub depth_mode: SectionDepthMode,
    pub depth_distance_mm: f64,
    pub include_slice: bool,
    pub slice_whole_part: bool,
    pub method: SectionMethod,
    pub cut_edges: SectionCutEdges,
    pub view_projection: SectionMethod,
    pub first_arrowhead: SectionArrowheadStyle,
    pub second_arrowhead: SectionArrowheadStyle,
    pub scale_from_base: bool,
}

/// Partial update to section-specific properties of an existing drawing section view.
#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingSectionPropertiesEditRequest {
    pub drawing: u64,
    pub view_name: String,
    pub reversed: Option<bool>,
    pub show_entire_line: Option<bool>,
    pub depth_mode: Option<SectionDepthMode>,
    pub depth_distance_mm: Option<f64>,
    pub include_slice: Option<bool>,
    pub slice_whole_part: Option<bool>,
    pub method: Option<SectionMethod>,
    pub cut_edges: Option<SectionCutEdges>,
    pub view_projection: Option<SectionMethod>,
    pub first_arrowhead: Option<SectionArrowheadStyle>,
    pub second_arrowhead: Option<SectionArrowheadStyle>,
    pub line_points_mm: Option<Vec<[f64; 2]>>,
}

/// Actions dispatched by the drawing section view UI.
#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingSectionAction {
    Create(Box<GuiDrawingSectionViewRequest>),
    Preview(Option<Box<GuiDrawingSectionViewRequest>>),
    EditProperties(GuiDrawingSectionPropertiesEditRequest),
}

impl GuiDrawingSectionAction {
    pub(crate) fn enabled(&self, state: &crate::GuiCommandState) -> bool {
        match self {
            Self::Preview(None) => true,
            Self::Create(req) | Self::Preview(Some(req)) => {
                state.document == Some(req.drawing)
                    && !state.drawing_updates_deferred
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                    && !state.transaction_open
                    && !req.parent_view.trim().is_empty()
                    && !req.identifier.trim().is_empty()
                    && req.scale.is_finite()
                    && req.scale > 0.
                    && req.center.iter().all(|v| v.is_finite())
                    && req.line_points_mm.len() >= 2
                    && req
                        .line_points_mm
                        .iter()
                        .all(|p| p[0].is_finite() && p[1].is_finite())
                    && req.depth_distance_mm.is_finite()
                    && req.depth_distance_mm > 0.
            }
            Self::EditProperties(req) => {
                state.document == Some(req.drawing)
                    && !state.drawing_updates_deferred
                    && state.document_type == Some(oblikovati_api::types::DOCUMENT_DRAWING)
                    && !state.transaction_open
                    && !req.view_name.trim().is_empty()
            }
        }
    }
}
