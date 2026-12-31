// SPDX-License-Identifier: GPL-2.0-only
//! The picture of the open Helical Curve command (#4430).

use crate::{DocumentFiles, Workspace, WorkspaceError};
use oblikovati_api::wire::AddSketch3DEntityArgs;
use oblikovati_sketch::Sketch3D;

impl<F: DocumentFiles> Workspace<F> {
    /// The curve and the axis that the active document makes for this helix, in centimeters. The
    /// sizes can use the parameters of the document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.helix_preview(&Default::default()).is_err());
    /// ```
    pub fn helix_preview(
        &self,
        request: &AddSketch3DEntityArgs,
    ) -> Result<[Vec<[f64; 3]>; 2], WorkspaceError> {
        let document = self.active_document_id();
        let sheet = document.and_then(|it| self.state.sketch_parameters(it));
        let sheet = sheet.ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "helix preview: expected an open part or assembly, got {document:?}"
            ))
        })?;
        Sketch3D::helix_preview(sheet, request).map_err(|e| WorkspaceError::Invalid(e.0))
    }
}
