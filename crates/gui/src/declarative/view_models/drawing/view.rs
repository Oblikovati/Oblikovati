// SPDX-License-Identifier: GPL-2.0-only
//! Minimal drawing base view and annotation view-model snapshots (#4308).

use super::GuiDrawingGeneralTableDefinition;
use oblikovati_api::types::{
    BaseViewOrientation, DRAWING_VIEW_BASE, DrawingViewStyle, DrawingViewType,
    HIDDEN_LINE_VIEW_STYLE,
};

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBaseViewDefinition {
    pub name: String,
    pub kind: DrawingViewType,
    pub orientation: BaseViewOrientation,
    pub scale: f64,
    pub style: DrawingViewStyle,
    pub center_x_mm: f64,
    pub center_y_mm: f64,
    pub parent_view: Option<String>,
    pub breaks: Vec<GuiDrawingBreakEntry>,
    pub section_sketch_label: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBreakEntry {
    pub name: String,
}

impl GuiDrawingBaseViewDefinition {
    pub fn new(
        name: &str,
        orientation: BaseViewOrientation,
        scale: f64,
        center_mm: [f64; 2],
    ) -> Result<Self, String> {
        Ok(Self {
            name: name.into(),
            kind: DRAWING_VIEW_BASE,
            orientation,
            scale,
            style: HIDDEN_LINE_VIEW_STYLE,
            center_x_mm: center_mm[0],
            center_y_mm: center_mm[1],
            parent_view: None,
            breaks: Vec::new(),
            section_sketch_label: None,
        })
    }

    pub fn display_identifier(&self) -> &str {
        &self.name
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingAnnotationDefinition {
    GeneralTable(Box<GuiDrawingGeneralTableDefinition>),
    Other(String),
}

impl GuiDrawingAnnotationDefinition {
    pub fn display_label(&self) -> String {
        match self {
            Self::GeneralTable(table) => table.title.clone(),
            Self::Other(label) => label.clone(),
        }
    }
}
