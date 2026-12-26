// SPDX-License-Identifier: GPL-2.0-only
//! Work features and outlines of selected items that a window draws over the active part (#4308).

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_foundation::DocumentId;

/// The objects of a selected node of an add-in pane; a color between the ones of the selection
/// and of a warning.
const NODE_COLOR: oblikovati_api::types::Rgba = oblikovati_api::types::Rgba {
    r: 1.0,
    g: 0.6,
    b: 0.1,
    a: 1.0,
};

/// The reference of a work feature, and its corners, its ends, or its position.
pub(crate) type DatumShape = (String, Vec<[f64; 3]>);

impl<F: DocumentFiles> Workspace<F> {
    /// The visible work planes (four corners), axes (two ends), and points (one position) of the
    /// active part, or of the active assembly without its origin, each with its reference. Another
    /// document kind has none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.shown_datums().unwrap().is_empty());
    /// ```
    pub fn shown_datums(&mut self) -> Result<Vec<DatumShape>, WorkspaceError> {
        match self.active_document_id() {
            Some(document) => self.datums_of(document),
            None => Ok(Vec::new()),
        }
    }

    pub(crate) fn datums_of(&mut self, id: DocumentId) -> Result<Vec<DatumShape>, WorkspaceError> {
        let document = self.document(id);
        if document.is_some_and(|document| document.as_assembly().is_some()) {
            let own = self
                .state
                .read_sketch_owner(id, |own, part| Ok(own.shown_datums(part)))?;
            let is_work = |(name, _): &DatumShape| !name.starts_with("origin/");
            return Ok(own.into_iter().filter(is_work).collect());
        }
        if document.is_none_or(|document| document.as_part().is_none()) {
            return Ok(Vec::new());
        }
        let (evaluated, part) = self.part_with_result(id)?;
        Ok(evaluated.shown_datums(part))
    }

    /// The color and the items of each highlight set, for the picture.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(Workspace::new(MemoryDocumentFiles::default()).highlighted_items().is_empty());
    /// ```
    pub fn highlighted_items(&self) -> Vec<(oblikovati_api::types::Rgba, Vec<String>)> {
        let styles = &self.state.wire_extensions.views_styles;
        let mut drawn = styles.highlight_sets.drawn();
        let lit = &self.state.wire_extensions.panels.lit_refs;
        if !lit.is_empty() {
            drawn.push((NODE_COLOR, lit.clone()));
        }
        drawn
    }

    /// The border of a selected item of the active part or assembly as line segments. A point gives one
    /// segment without length.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.item_outline("body/0").is_err(), "no part is open");
    /// ```
    pub fn item_outline(&mut self, item: &str) -> Result<Vec<[[f64; 3]; 2]>, WorkspaceError> {
        if self.active_assembly().is_some() {
            return self.component_outline(item);
        }
        let id = self.picked_part()?;
        let (evaluated, part) = self.part_with_result(id)?;
        Ok(evaluated.item_outline(part, item)?)
    }

    /// The origin and the two axes of a flat face, a work plane, or a sketch of the active part.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.item_axes("origin/plane/xy").is_err(), "no part is open");
    /// ```
    pub fn item_axes(&mut self, item: &str) -> Result<[[f64; 3]; 3], WorkspaceError> {
        let id = self.picked_part()?;
        let (evaluated, part) = self.part_with_result(id)?;
        Ok(evaluated.item_axes(part, item)?)
    }
}
