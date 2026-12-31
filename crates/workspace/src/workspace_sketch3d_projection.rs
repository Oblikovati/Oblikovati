// SPDX-License-Identifier: GPL-2.0-only
//! `Project to 3D Sketch`: the curves of the open 2D sketch on faces, in a new 3D sketch (#4430).

use crate::{host::sketch3d::projection_geometry, types::WorkspaceError, workspace::Workspace};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::SketchError;
use oblikovati_storage::DocumentFiles;

const LABEL: &str = "Project to 3D Sketch";

impl<F: DocumentFiles> Workspace<F> {
    /// Project the open 2D sketch onto faces, work planes, or origin planes, as one Undo entry.
    /// The new 3D sketch has a link to the 2D sketch, which stays open.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let refused = ws.project_open_sketch_to_spatial(&["origin/plane/xy".into()]);
    /// assert!(refused.is_err(), "no sketch is open");
    /// ```
    pub fn project_open_sketch_to_spatial(
        &mut self,
        targets: &[String],
    ) -> Result<(), WorkspaceError> {
        let open = self.open_sketch();
        let (document, source) =
            open.ok_or_else(|| refused("expected an open 2D sketch, found none"))?;
        let evaluated = self.state.evaluate_part(document)?;
        let part = self.state.require_part(document)?.document();
        let plane = evaluated.sketch_plane(part, source).map_err(refused)?;
        let host = projection_geometry(&mut self.state, document);
        let edited = self.state.edit_part(document, LABEL, |part| {
            part.edit_spatial_sketches(|sketches, _, ids| {
                let made = sketches.project_to_spatial((source, plane), (&host, targets), ids);
                made.map(drop).map_err(not_projected)
            })
        });
        edited.map(drop)
    }
}

fn refused(cause: impl std::fmt::Display) -> WorkspaceError {
    WorkspaceError::Invalid(format!("{LABEL}: {cause}"))
}

fn not_projected(cause: SketchError) -> DomainError {
    DomainError::Validation {
        subject: LABEL.into(),
        expected: cause.to_string(),
    }
}
