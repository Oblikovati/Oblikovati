// SPDX-License-Identifier: GPL-2.0-only
//! What the window needs to draw and to pick the attached scans of the active part (#4390).

use crate::{session::OpenDocument, workspace::Workspace};
use oblikovati_api::wire::ViewportPickedEvent;
use oblikovati_part::PartDocument;
use oblikovati_storage::DocumentFiles;
use std::sync::Arc;

impl<F: DocumentFiles> Workspace<F> {
    /// The identity of the scans that the active part shows, or `None` without a scan. The view
    /// draws them again only when it is another object.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.point_cloud_stamp().is_none());
    /// ```
    pub fn point_cloud_stamp(&self) -> Option<Arc<()>> {
        self.scanned_part()?.point_cloud_stamp()
    }

    /// Give the place and the sRGB color of each shown scan point of the active part to `draw`.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.draw_point_clouds(&mut |at, color| panic!("no scan has {at:?} {color:?}"));
    /// ```
    pub fn draw_point_clouds(&self, draw: &mut dyn FnMut([f64; 3], [u8; 3])) {
        if let Some(part) = self.scanned_part() {
            part.draw_point_clouds(draw);
        }
    }

    /// The scan point of the active part that the view line hits, and its distance. `line`,
    /// `spans`, and `aperture` are as in [`Self::pick_active_item`].
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// let line = [[0.0, 0.0, 10.0], [0.0, 0.0, -1.0]];
    /// assert!(ws.pick_point_cloud(line, &[([0.0, 100.0], false)], [0.1, 0.0]).is_none());
    /// ```
    pub fn pick_point_cloud(
        &self,
        line: [[f64; 3]; 2],
        spans: &[([f64; 2], bool)],
        aperture: [f64; 2],
    ) -> Option<(ViewportPickedEvent, f64)> {
        self.scanned_part()?.pick_point_cloud(line, spans, aperture)
    }

    fn scanned_part(&self) -> Option<&PartDocument> {
        let session = self.active_document().and_then(OpenDocument::as_part)?;
        Some(session.document())
    }
}
