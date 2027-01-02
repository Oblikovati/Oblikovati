// SPDX-License-Identifier: GPL-2.0-only
//! Compare the linked images of the sketches with their files (#4405).

use crate::{types::WorkspaceError, workspace::Workspace};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_sketch::{DocumentSketchId, SketchImage};
use oblikovati_storage::DocumentFiles;
use std::collections::BTreeMap;

/// What the file of a linked image has now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureFileState {
    /// The file has the picture that the document keeps.
    Current,
    /// The file has a different content than the picture that the document keeps.
    Outdated,
    /// The file is not at its place, or the application cannot read it.
    Missing,
}

impl PictureFileState {
    /// Example: `if state.is_missing() { ask_for_the_file(); }`.
    pub fn is_missing(self) -> bool {
        self == Self::Missing
    }

    /// Example: `if state.is_outdated() { offer_reload(); }`.
    pub fn is_outdated(self) -> bool {
        self == Self::Outdated
    }
}

/// A linked image, by its sketch and its number, and the state of its file.
type ImageFileState = ((DocumentSketchId, u64), PictureFileState);
type FileContents = BTreeMap<String, Option<String>>;

impl<F: DocumentFiles> Workspace<F> {
    /// The state of each linked image in the active document, by its sketch and its number. Each
    /// call reads each file one time, thus do not call it for each frame.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.linked_picture_states().unwrap().is_empty());
    /// ```
    pub fn linked_picture_states(&mut self) -> Result<Vec<ImageFileState>, WorkspaceError> {
        let Some(document) = self.active_document_id() else {
            return Ok(Vec::new());
        };
        let mut contents = FileContents::new();
        for (reference, path) in self.picture_files(document, |image| image.linked)? {
            let read = self.files.read(&path).ok();
            contents.insert(reference, read.map(|bytes| STANDARD.encode(bytes)));
        }
        let images = self.sketch_images().into_iter();
        let linked = images.filter(|(_, image)| image.linked);
        Ok(linked
            .map(|(sketch, image)| ((sketch, image.id.0), state_of(image, &contents)))
            .collect())
    }
}

fn state_of(image: &SketchImage, contents: &FileContents) -> PictureFileState {
    let file = contents.get(&image.reference).cloned().flatten();
    match file {
        None => PictureFileState::Missing,
        Some(_) if file == image.embedded_bytes_base64 => PictureFileState::Current,
        Some(_) => PictureFileState::Outdated,
    }
}

#[cfg(test)]
#[path = "outdated_pictures_tests.rs"]
mod tests;
