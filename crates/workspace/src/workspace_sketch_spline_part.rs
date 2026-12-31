// SPDX-License-Identifier: GPL-2.0-only
//! Selection of the control polygon segments and the tangent handles of splines (#4430). They are
//! no entities of the sketch, thus an entity number cannot name them.

use crate::{workspace::Workspace, workspace_sketch_selection::sketch_prefix};
use oblikovati_foundation::DocumentSketchId;
use oblikovati_sketch::{Sketch2D, SketchEntityId};
use oblikovati_storage::DocumentFiles;

/// The spline, and the number of the segment or of the fit point with the handle.
pub(crate) type SplinePart = (SketchEntityId, usize);

const POLYGON: &str = "polygon";
const HANDLE: &str = "handle";

impl<F: DocumentFiles> Workspace<F> {
    /// The polygon segments and the handles of the open sketch at most `radius` from `point`, in
    /// centimeters, the nearest one first.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.spline_parts_near([0.0; 2], 0.1).is_empty());
    /// ```
    pub fn spline_parts_near(&self, point: [f64; 2], radius: f64) -> Vec<SplinePart> {
        let sketch = self.edited_geometry();
        let mut near = sketch.map_or_else(Vec::new, |it| it.spline_parts_near(point, radius));
        if self.spline_handles_hidden() {
            near.retain(|part| !self.is_spline_handle(*part));
        }
        near
    }

    /// A selected dimension hides the handles, thus the view does not show them and a click does
    /// not find them. A handle that is selected too stays visible.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).spline_handles_hidden());
    /// ```
    pub fn spline_handles_hidden(&self) -> bool {
        let Some(sketch) = self.edited_geometry() else {
            return false;
        };
        let selected = self.selected_sketch_constraints();
        let mut dimensions = sketch.dimensional_constraints();
        dimensions.any(|(row, _)| selected.contains(&row.id.0))
            && self.selected_spline_parts().is_empty()
    }

    /// True for a tangent handle, and false for a segment of a control polygon.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchEntityId;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.is_spline_handle((SketchEntityId(4), 0)));
    /// ```
    pub fn is_spline_handle(&self, (spline, _): SplinePart) -> bool {
        let sketch = self.edited_geometry();
        sketch.is_some_and(|sketch| sketch.fit_spline_info(spline).is_some())
    }

    /// True when the entity of the open sketch is a spline.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).is_sketch_spline(4));
    /// ```
    pub fn is_sketch_spline(&self, entity: u64) -> bool {
        let sketch = self.edited_geometry();
        sketch.is_some_and(|sketch| sketch.spline(SketchEntityId(entity)).is_ok())
    }

    /// Select the polygon segment or the handle at `point` for a menu. A selected one keeps the
    /// full selection. False when there is none.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.select_spline_part_for_menu([0.0; 2], 0.1));
    /// ```
    pub fn select_spline_part_for_menu(&mut self, point: [f64; 2], radius: f64) -> bool {
        let near = self.spline_parts_near(point, radius);
        let Some(part) = near.first() else {
            return false;
        };
        self.selected_spline_parts().contains(part) || self.select_spline_part(*part, false)
    }

    /// Select a polygon segment or a handle. `extend` adds it to the selection or takes it away.
    /// False when the open sketch does not show it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_sketch::SketchEntityId;
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.select_spline_part((SketchEntityId(4), 0), false));
    /// ```
    pub fn select_spline_part(&mut self, part: SplinePart, extend: bool) -> bool {
        let sketch = self.edited_geometry();
        let word = sketch.and_then(|sketch| part_word(sketch, part));
        let Some((word, (document, sketch))) = word.zip(self.open_sketch()) else {
            return false;
        };
        self.choose_sketch_item(document, part_key(sketch, word, part), extend);
        true
    }

    /// The selected polygon segments and handles that the open sketch still shows.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selected_spline_parts().is_empty());
    /// ```
    pub fn selected_spline_parts(&self) -> Vec<SplinePart> {
        let Some(((document, sketch), geometry)) = self.open_sketch().zip(self.edited_geometry())
        else {
            return Vec::new();
        };
        let items = self.state.selection.items().iter();
        items
            .filter(|item| item.document == document)
            .filter_map(|item| part_of_key(sketch, &item.reference_key))
            .filter(|(word, part)| part_word(geometry, *part) == Some(word))
            .map(|(_, part)| part)
            .collect()
    }
}

/// The word for a part that the sketch shows. A spline that changes its kind has other parts.
fn part_word(sketch: &Sketch2D, part: SplinePart) -> Option<&'static str> {
    sketch.spline_part_line(part)?;
    Some(match sketch.fit_spline_info(part.0) {
        Some(_) => HANDLE,
        None => POLYGON,
    })
}

fn part_key(sketch: DocumentSketchId, word: &str, (spline, index): SplinePart) -> String {
    format!("{}{word}/{}:{index}", sketch_prefix(sketch), spline.0)
}

fn part_of_key(sketch: DocumentSketchId, key: &str) -> Option<(&str, SplinePart)> {
    let (word, place) = key.strip_prefix(&sketch_prefix(sketch))?.split_once('/')?;
    let (spline, index) = place.split_once(':')?;
    let part = (SketchEntityId(spline.parse().ok()?), index.parse().ok()?);
    Some((word, part))
}

#[cfg(test)]
#[path = "workspace_sketch_spline_part_tests.rs"]
mod tests;
