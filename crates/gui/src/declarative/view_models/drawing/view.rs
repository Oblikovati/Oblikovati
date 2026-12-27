// SPDX-License-Identifier: GPL-2.0-only
//! Minimal drawing base view and annotation view-model snapshots (#4308).

use super::GuiDrawingGeneralTableDefinition;
use oblikovati_api::types::{DRAWING_VIEW_BASE, DRAWING_VIEW_SECTION, DrawingViewType};
use oblikovati_foundation::SheetItem;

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
    /// The changes of the view, for example its breaks.
    pub items: Vec<SheetItem>,
    pub section_sketch_label: Option<String>,
}

impl GuiDrawingBaseViewDefinition {
    /// Creates a new base drawing view definition with the given name, scale, and center in millimeters.
    pub fn new(name: &str, scale: f64, center_mm: [f64; 2]) -> Result<Self, String> {
        Ok(Self {
            name: name.into(),
            identifier: name.into(),
            kind: DRAWING_VIEW_BASE,
            scale,
            center_x_mm: center_mm[0],
            center_y_mm: center_mm[1],
            parent_view: None,
            items: Vec::new(),
            section_sketch_label: None,
        })
    }

    /// Returns the drawing view's display identifier.
    pub fn display_identifier(&self) -> &str {
        &self.identifier
    }

    /// The label of the sketch of a cutting line; a view that is not a section has none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::DRAWING_VIEW_SECTION;
    /// use oblikovati_gui::declarative::view_models::drawing::GuiDrawingBaseViewDefinition;
    /// let mut view = GuiDrawingBaseViewDefinition::new("A", 1., [100., 100.]).unwrap();
    /// assert_eq!(view.section_sketch(), None);
    /// view.kind = DRAWING_VIEW_SECTION;
    /// assert_eq!(view.section_sketch().as_deref(), Some("Sketch A"));
    /// ```
    pub fn section_sketch(&self) -> Option<String> {
        let label = self
            .section_sketch_label
            .clone()
            .filter(|label| !label.is_empty());
        let label = label.unwrap_or_else(|| format!("Sketch {}", self.identifier));
        (self.kind == DRAWING_VIEW_SECTION).then_some(label)
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum GuiDrawingAnnotationDefinition {
    GeneralTable(Box<GuiDrawingGeneralTableDefinition>),
    Other(String),
}

impl GuiDrawingAnnotationDefinition {
    /// Returns the display label for this drawing annotation in the browser.
    pub fn display_label(&self) -> String {
        match self {
            Self::GeneralTable(table) => table.title.clone(),
            Self::Other(label) => label.clone(),
        }
    }
}
