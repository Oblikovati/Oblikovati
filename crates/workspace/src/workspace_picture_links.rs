// SPDX-License-Identifier: GPL-2.0-only
//! The files of the linked images: another program changes them, or they are not at their place
//! (#4430).

use crate::{types::WorkspaceError, workspace::Workspace};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::{DocumentSketches, SketchError, SketchImage};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

impl<F: DocumentFiles> Workspace<F> {
    /// Read the files of the linked images in the active document again. True when one of them has
    /// a new content, and then the view must show it. The document does not change.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.follow_picture_files().unwrap());
    /// ```
    pub fn follow_picture_files(&mut self) -> Result<bool, WorkspaceError> {
        match self.active_document_id() {
            Some(document) => self.read_linked_pictures(document),
            None => Ok(false),
        }
    }

    /// The references of the linked images in the active document whose files do not exist.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.missing_pictures().unwrap().is_empty());
    /// ```
    pub fn missing_pictures(&mut self) -> Result<Vec<String>, WorkspaceError> {
        let Some(document) = self.active_document_id() else {
            return Ok(Vec::new());
        };
        let linked = self.picture_files(document, |image| image.linked)?;
        let files = linked.into_iter();
        let missing = files.filter(|(_, path)| self.files.canonical_path(path).is_err());
        Ok(missing.map(|(reference, _)| reference).collect())
    }

    /// Give the linked images with `reference` a different file, as one step of Undo.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let file = std::path::Path::new("/none.png");
    /// assert!(ws.relink_pictures("/old.png", file).is_err());
    /// ```
    pub fn relink_pictures(&mut self, reference: &str, path: &Path) -> Result<(), WorkspaceError> {
        let file = self.read_sketch_picture(path)?;
        let document = self.active_document_id().ok_or_else(|| {
            WorkspaceError::Invalid(format!("link {reference:?}: expected an open document"))
        })?;
        let change = |image: &mut SketchImage| {
            image.reference.clone_from(&file.reference);
            image.embedded_bytes_base64 = Some(file.bytes.clone());
        };
        let relinked = self.state.edit_part(document, "Resolve Link", |part| {
            part.edit_sketches_and_parameters(|sketches, _, _, _| {
                change_linked(sketches, reference, change)
            })
        });
        relinked.map(drop)
    }
}

fn change_linked(
    sketches: &mut DocumentSketches,
    reference: &str,
    change: impl Fn(&mut SketchImage),
) -> Result<(), DomainError> {
    let placed = sketches.sketches().iter();
    let images = placed.flat_map(|sketch| sketch.images().iter().map(|image| (sketch.id(), image)));
    let linked = images.filter(|(_, image)| image.linked && image.reference == reference);
    let linked: Vec<_> = linked.map(|(sketch, image)| (sketch, image.id)).collect();
    linked.into_iter().try_for_each(|(sketch, image)| {
        let done = sketches.update_image(sketch, image, &change);
        done.map_err(SketchError::into_domain_error)
    })
}
