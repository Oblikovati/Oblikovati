// SPDX-License-Identifier: GPL-2.0-only
//! What Project Geometry finds at the pointer: a vertex, a curve of another sketch, or an edge.

use crate::{DocumentFiles, Workspace, WorkspaceError, workspace_sketch_selection::sketch_prefix};
use oblikovati_command_core::SelectorKind;

impl<F: DocumentFiles> Workspace<F> {
    /// The source for `sketch.project` under a view line, the smallest item first. The curves of
    /// the open sketch are not a source. The arguments are as in [`Self::pick_active_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// assert!(ws.pick_projection_source(line, &[], [0.1, 0.0]).is_err(), "no part is open");
    /// ```
    pub fn pick_projection_source(
        &mut self,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Result<Option<String>, WorkspaceError> {
        let id = self.picked_part()?;
        let own = self.open_sketch().map(|(_, sketch)| sketch_prefix(sketch));
        let (shape, part) = self.state.pickable_part(id)?;
        if let Some((key, _)) = shape.pick_vertex(part, line, spans, aperture)? {
            return Ok(Some(format!("vertex:{key}")));
        }
        let curve = shape.pick_item(part, SelectorKind::SketchEntity, line, spans, aperture)?;
        let is_own = |curve: &String| own.as_ref().is_some_and(|own| curve.starts_with(own));
        match curve.filter(|curve| !is_own(curve)) {
            Some(curve) => Ok(Some(curve)),
            None => Ok(shape.pick_item(part, SelectorKind::Edge, line, spans, aperture)?),
        }
    }

    /// True when the open sketch has a linked projection of `source`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.open_sketch_projects("sketch:1/entity/4"));
    /// ```
    pub fn open_sketch_projects(&self, source: &str) -> bool {
        let Some((document, sketch)) = self.open_sketch() else {
            return false;
        };
        let sketches = self.state.sketches_of(document);
        let placed = sketches.and_then(|sketches| sketches.get(sketch).ok());
        placed.is_some_and(|placed| placed.projects(source))
    }
}
