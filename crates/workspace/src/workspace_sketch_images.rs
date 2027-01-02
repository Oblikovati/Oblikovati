// SPDX-License-Identifier: GPL-2.0-only
//! The pictures of the open sketch: insert, show, and change them, each as one step of Undo (#4430).

use crate::{
    sketch_picture_file::{decode_picture, picture_size_cm},
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::edited_sketch,
};
use base64::{Engine, engine::general_purpose::STANDARD};
use image::GenericImageView;
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{DocumentSketchId, SketchEntityId, SketchError, SketchImage};
use oblikovati_storage::DocumentFiles;
use std::path::Path;

/// A picture file with its size and the content that a document keeps.
pub(crate) struct PictureFile {
    /// The complete path of the file.
    pub(crate) reference: String,
    /// The width and the height in centimeters.
    size: [f64; 2],
    pub(crate) bytes: String,
    /// The color of the last pixel. It is the first color that the mask hides.
    key: [u8; 3],
}

impl<F: DocumentFiles> Workspace<F> {
    /// The images of all sketches of the active part, each with its sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_images().is_empty());
    /// ```
    pub fn sketch_images(&self) -> Vec<(DocumentSketchId, &SketchImage)> {
        let part = self.active_document().and_then(|open| open.as_part());
        let Some(part) = part else {
            return Vec::new();
        };
        let sketches = part.document().sketches().sketches().iter();
        let images = sketches.flat_map(|sketch| {
            let images = sketch.images().iter();
            images.map(|image| (sketch.id(), image))
        });
        images.collect()
    }

    /// The width and the height of a picture file in centimeters.
    ///
    /// # Errors
    /// Refuses a file that is not a bitmap, GIF, JPEG, or PNG picture.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.sketch_picture_size(std::path::Path::new("/none.png")).is_err());
    /// ```
    pub fn sketch_picture_size(&mut self, path: &Path) -> Result<[f64; 2], WorkspaceError> {
        self.read_sketch_picture(path).map(|file| file.size)
    }

    pub(crate) fn read_sketch_picture(
        &mut self,
        path: &Path,
    ) -> Result<PictureFile, WorkspaceError> {
        let (canonical, bytes) = self.read_canonical(path)?;
        let picture = decode_picture(&bytes)
            .map_err(|cause| WorkspaceError::Invalid(format!("{}: {cause}", path.display())))?;
        let (width, height) = picture.dimensions();
        let [red, green, blue, _] = picture.get_pixel(width - 1, height - 1).0;
        Ok(PictureFile {
            reference: canonical.to_string_lossy().into_owned(),
            size: picture_size_cm(&bytes, &picture),
            bytes: STANDARD.encode(&bytes),
            key: [red, green, blue],
        })
    }

    /// Put a picture into the open sketch with its upper left corner at `place`, in centimeters.
    /// The document keeps the picture, thus it stays visible without its file.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let file = std::path::Path::new("/none.png");
    /// assert!(ws.insert_sketch_image(file, false, [0.0, 0.0]).is_err());
    /// ```
    pub fn insert_sketch_image(
        &mut self,
        path: &Path,
        linked: bool,
        place: [f64; 2],
    ) -> Result<(), WorkspaceError> {
        let file = self.read_sketch_picture(path)?;
        let (document, sketch) = self.sketch_with_images()?;
        let inserted = self.state.edit_part(document, "Insert Image", |part| {
            part.edit_sketches_and_parameters(|sketches, _, ids, _| {
                let id = SketchEntityId(ids.allocate()?);
                let added = sketches.add_image(sketch, placed_image(id, &file, linked, place));
                added.map_err(SketchError::into_domain_error)
            })
        });
        inserted.map(drop)
    }

    /// Show or hide one image of the open sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.show_sketch_image(4, true).is_err());
    /// ```
    pub fn show_sketch_image(&mut self, image: u64, visible: bool) -> Result<(), WorkspaceError> {
        self.edit_sketch_image(image, "Image Visibility", |image| image.visible = visible)
    }

    /// Turn one image by a quarter, to the left or to the right.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.turn_sketch_image(4, true).is_err());
    /// ```
    pub fn turn_sketch_image(&mut self, image: u64, left: bool) -> Result<(), WorkspaceError> {
        self.edit_sketch_image(image, "Image Orientation", |image| {
            let now = image.orientation;
            image.orientation = if left {
                now.rotate_ccw()
            } else {
                now.rotate_cw()
            };
        })
    }

    /// Mirror one image: top and bottom, or left and right.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.flip_sketch_image(4, true).is_err());
    /// ```
    pub fn flip_sketch_image(&mut self, image: u64, vertical: bool) -> Result<(), WorkspaceError> {
        self.edit_sketch_image(image, "Image Orientation", |image| {
            let now = image.orientation;
            let flipped = [now.flip_horizontal(), now.flip_vertical()];
            image.orientation = flipped[usize::from(vertical)];
        })
    }

    /// Hide the parts of an image that have the color of its key, or show them.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.mask_sketch_image(4, true).is_err());
    /// ```
    pub fn mask_sketch_image(&mut self, image: u64, use_mask: bool) -> Result<(), WorkspaceError> {
        self.edit_sketch_image(image, "Image Mask", |image| image.use_mask = use_mask)
    }

    /// Set the color that the mask of an image hides.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.key_sketch_image(4, [255, 0, 0]).is_err());
    /// ```
    pub fn key_sketch_image(&mut self, image: u64, key: [u8; 3]) -> Result<(), WorkspaceError> {
        self.edit_sketch_image(image, "Image Chroma Key", |image| {
            image.chroma_key = Some(key)
        })
    }

    /// Read the file of a linked picture again.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.update_linked_image(4).is_err());
    /// ```
    pub fn update_linked_image(&mut self, image: u64) -> Result<(), WorkspaceError> {
        let (document, sketch) = self.sketch_with_images()?;
        let part = self.state.require_part(document)?.document();
        let placed = part.sketches().get(sketch).map_err(invalid)?;
        let shown = placed.image(SketchEntityId(image));
        let shown = shown.filter(|shown| shown.linked).ok_or_else(|| {
            WorkspaceError::Invalid(format!("image {image}: expected a linked image"))
        })?;
        let (path, kept) = (shown.reference.clone(), shown.embedded_bytes_base64.clone());
        let file = self.read_sketch_picture(Path::new(&path))?;
        if kept.as_ref() == Some(&file.bytes) {
            return Ok(());
        }
        self.edit_sketch_image(image, "Update Image", |image| {
            image.embedded_bytes_base64 = Some(file.bytes);
        })
    }

    fn edit_sketch_image(
        &mut self,
        image: u64,
        step: &str,
        change: impl FnOnce(&mut SketchImage),
    ) -> Result<(), WorkspaceError> {
        let (document, sketch) = self.sketch_with_images()?;
        let edited = self.state.edit_part(document, step, |part| {
            part.edit_sketches_and_parameters(|sketches, _, _, _| {
                let done = sketches.update_image(sketch, SketchEntityId(image), change);
                done.map_err(SketchError::into_domain_error)
            })
        });
        edited.map(drop)
    }

    fn sketch_with_images(&self) -> Result<(DocumentId, DocumentSketchId), WorkspaceError> {
        let document = self.state.active_document_id();
        let document = document.ok_or_else(|| {
            WorkspaceError::Invalid("Image: expected an open document, found none".into())
        })?;
        Ok((document, edited_sketch(&self.state, document)?))
    }
}

fn invalid(cause: SketchError) -> WorkspaceError {
    WorkspaceError::Invalid(cause.to_string())
}

fn placed_image(
    id: SketchEntityId,
    file: &PictureFile,
    linked: bool,
    [x, y]: [f64; 2],
) -> SketchImage {
    let [width, height] = file.size;
    let anchor = [x, y - height];
    let reference = file.reference.clone();
    SketchImage {
        linked,
        chroma_key: Some(file.key),
        embedded_bytes_base64: Some(file.bytes.clone()),
        ..SketchImage::new(id, reference, anchor, width, height, 0.0, 1.0)
    }
}
