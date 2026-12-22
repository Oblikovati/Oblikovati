// SPDX-License-Identifier: GPL-2.0-only
//! Pick the visible surface point of the active Part under a view line.

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_part::{SurfacePick, VisibleSpan};

impl<F: DocumentFiles> Workspace<F> {
    /// Return the nearest exact surface point on `line` (point, direction) inside the visible
    /// `spans`, or `None` when the line meets no model face.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// assert!(ws.pick_active_surface(line, &[]).is_err());
    /// ```
    pub fn pick_active_surface(
        &mut self,
        line: [[f64; 3]; 2],
        spans: &[VisibleSpan],
    ) -> Result<Option<SurfacePick>, WorkspaceError> {
        let document = self.active_document();
        let part = document.filter(|doc| doc.as_part().is_some());
        let id = part.map(|doc| doc.id()).ok_or_else(|| {
            let kind = document.map(|doc| doc.kind());
            WorkspaceError::Invalid(format!(
                "surface pick in active document {kind:?}: expected a Part"
            ))
        })?;
        Ok(self.evaluate_part(id)?.pick_surface(line, spans)?)
    }
}
