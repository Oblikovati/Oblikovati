// SPDX-License-Identifier: GPL-2.0-only
//! The work plane, axis, point, or coordinate system that OK in the open panel gives (#4432).

use crate::{DocumentFiles, Workspace, WorkspaceError, workspace_work_overlay::DatumShape};
use oblikovati_part::PartFeatureKind;

impl<F: DocumentFiles> Workspace<F> {
    /// Whether the open panel makes or changes a work feature, which has no body to show.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!workspace.panel_makes_datum(), "no panel is open");
    /// ```
    pub fn panel_makes_datum(&self) -> bool {
        let kind = self.panel_feature_kind();
        kind.is_some_and(|kind| kind.is_datum() || kind == PartFeatureKind::Ucs)
    }

    /// The shapes that the work feature of the open panel adds to [`Self::shown_datums`], or that
    /// it changes. There are none when the panel is not complete.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut workspace = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(workspace.datum_preview().unwrap().is_empty(), "no panel is open");
    /// ```
    pub fn datum_preview(&mut self) -> Result<Vec<DatumShape>, WorkspaceError> {
        let request = self.complete_request().filter(|_| self.panel_makes_datum());
        let Some(request) = request else {
            return Ok(Vec::new());
        };
        let accepted = self.datums_of(request.document)?;
        let (part, evaluated) = self.previewed_part(&request)?;
        let mut shapes = evaluated.shown_datums(&part);
        shapes.retain(|shape| !accepted.contains(shape));
        Ok(shapes)
    }
}
