// SPDX-License-Identifier: GPL-2.0-only
//! Work features and outlines of selected items that a window draws over the active part (#4308).

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_command_core::OriginItem;
use oblikovati_foundation::DocumentId;
use oblikovati_part::PartDocument;

/// The name of the edit in the Undo list.
const AUTO_RESIZE: &str = "Auto-Resize";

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

    /// The visible points of the front part that are past the end of their curve or surface.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.points_out_of_range().unwrap().is_empty());
    /// ```
    pub fn points_out_of_range(&mut self) -> Result<Vec<[f64; 3]>, WorkspaceError> {
        let front = self.active_document();
        let part = front.filter(|document| document.as_part().is_some());
        let Some(id) = part.map(|document| document.id()) else {
            return Ok(Vec::new());
        };
        let (evaluated, part) = self.part_with_result(id)?;
        Ok(evaluated.points_out_of_range(part))
    }

    /// Half the size of an origin plane or an origin axis around a model with these lowest and
    /// highest corners, in centimeters. A click in the view uses the same size.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.origin_item_reach(Some([[0.0; 3], [20.0; 3]])) > 20.0);
    /// ```
    pub fn origin_item_reach(&self, model: Option<[[f64; 3]; 2]>) -> f64 {
        PartDocument::origin_item_reach(model)
    }

    /// Let an origin plane or an origin axis of the active document follow the size of the model,
    /// or keep a constant size. The API has this setting only for a plane.
    ///
    /// # Example
    /// ```
    /// use oblikovati_command_core::OriginItem;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.set_origin_auto_resize(OriginItem::XAxis, false).is_err(), "no part is open");
    /// ```
    pub fn set_origin_auto_resize(
        &mut self,
        item: OriginItem,
        automatic: bool,
    ) -> Result<(), WorkspaceError> {
        let change = |part: &mut PartDocument| {
            part.set_origin_auto_resize(item, automatic);
            Ok(())
        };
        if let Some(id) = self.active_assembly() {
            let changed = self.edit_assembly(id, AUTO_RESIZE, |own| {
                let mut part = own.lend_part()?;
                change(&mut part)?;
                own.take_back(&part)
            });
            return changed.map(|_| ());
        }
        let id = self.picked_part()?;
        self.edit_part(id, AUTO_RESIZE, change).map(|_| ())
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
