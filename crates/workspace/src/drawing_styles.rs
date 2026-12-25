// SPDX-License-Identifier: GPL-2.0-only
//! The dimension styles of the drawing in front (#4434).

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_command_core::{PanelSection, PanelValue};
use oblikovati_drawing::DrawingCommandSlice;
use std::collections::BTreeMap;

impl<F: DocumentFiles> Workspace<F> {
    /// The styles that the active standard offers; the first one is the style of the standard.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.dimension_style_names().is_empty(), "no drawing is open");
    /// ```
    pub fn dimension_style_names(&self) -> Vec<String> {
        let drawing = self.drawing_in_front().ok();
        drawing.map_or_else(Vec::new, DrawingCommandSlice::dimension_style_names)
    }

    /// All styles of the drawing, and if the active standard offers them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.dimension_styles().is_empty(), "no drawing is open");
    /// ```
    pub fn dimension_styles(&self) -> Vec<(String, bool)> {
        let styles = self
            .drawing_in_front()
            .map(|drawing| drawing.dimension_styles());
        let styles = styles.unwrap_or_default().into_iter();
        styles
            .map(|style| (style.name, style.in_standard))
            .collect()
    }

    /// The style that a dimension of the sheet has.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.style_of_dimension("DIM1").is_none(), "no drawing is open");
    /// ```
    pub fn style_of_dimension(&self, name: &str) -> Option<String> {
        DrawingCommandSlice::style_of_dimension(self.drawing_in_front().ok()?, name)
    }

    /// The pages of a style with values that are not saved.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.dimension_style_pages("Default (ISO)", &Default::default()).is_err());
    /// ```
    pub fn dimension_style_pages(
        &self,
        name: &str,
        edits: &BTreeMap<String, PanelValue>,
    ) -> Result<Vec<PanelSection>, WorkspaceError> {
        let drawing = self.drawing_in_front()?;
        Ok(DrawingCommandSlice::dimension_style_pages(
            drawing, name, edits,
        )?)
    }

    /// Give values to a style, as one step of the undo.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.save_dimension_style("Default (ISO)", &Default::default()).is_err());
    /// ```
    pub fn save_dimension_style(
        &mut self,
        name: &str,
        edits: &BTreeMap<String, PanelValue>,
    ) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Edit Dimension Style", |drawing| {
            DrawingCommandSlice::save_dimension_style(drawing, name, edits)
        })
    }

    /// Copy a style, and add the copy to the active standard if `in_standard` is set.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.copy_dimension_style("Default (ISO)", "Shop", true).is_err());
    /// ```
    pub fn copy_dimension_style(
        &mut self,
        source: &str,
        name: &str,
        in_standard: bool,
    ) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("New Dimension Style", |drawing| {
            DrawingCommandSlice::copy_dimension_style(drawing, source, name, in_standard)
        })
    }

    /// Give a style to a dimension; `None` is the style of the standard.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.assign_dimension_style("DIM1", None).is_err(), "no drawing is open");
    /// ```
    pub fn assign_dimension_style(
        &mut self,
        dimension: &str,
        style: Option<&str>,
    ) -> Result<(), WorkspaceError> {
        self.change_sheet_in_front("Dimension Style", |drawing| {
            DrawingCommandSlice::assign_dimension_style(drawing, dimension, style)
        })
    }
}
