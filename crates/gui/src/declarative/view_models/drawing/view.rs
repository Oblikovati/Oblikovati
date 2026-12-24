// SPDX-License-Identifier: GPL-2.0-only
//! Minimal drawing base view and annotation view-model snapshots (#4308).

use super::GuiDrawingGeneralTableDefinition;
use oblikovati_api::types::{DRAWING_VIEW_BASE, DrawingViewType};

#[derive(Clone, Debug, PartialEq)]
pub struct GuiDrawingBaseViewDefinition {
    pub name: String,
    /// The letter of a section or a detail; the name of a different view.
    pub identifier: String,
    pub kind: DrawingViewType,
    pub scale: f64,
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
    pub fn new(name: &str, scale: f64, center_mm: [f64; 2]) -> Result<Self, String> {
        Ok(Self {
            name: name.into(),
            identifier: name.into(),
            kind: DRAWING_VIEW_BASE,
            scale,
            center_x_mm: center_mm[0],
            center_y_mm: center_mm[1],
            parent_view: None,
            breaks: Vec::new(),
            section_sketch_label: None,
        })
    }

    pub fn display_identifier(&self) -> &str {
        &self.identifier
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
