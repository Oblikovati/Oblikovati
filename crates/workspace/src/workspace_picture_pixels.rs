// SPDX-License-Identifier: GPL-2.0-only
//! The pixels of a picture file for a window that only shows the picture (#4405).

use crate::{sketch_picture_file::decode_picture, types::WorkspaceError, workspace::Workspace};
use image::GenericImageView;
use oblikovati_storage::DocumentFiles;
use std::path::Path;

/// The pixels, then the width and the height of these rows, and of the picture in the file.
type PictureRows = (Vec<[u8; 4]>, [[u32; 2]; 2]);

impl<F: DocumentFiles> Workspace<F> {
    /// Read a picture file: its rows from the top with red, green, blue, and alpha, the width and
    /// the height of these rows, and the width and the height in the file. A picture with a side longer than `largest_side` becomes smaller.
    ///
    /// # Errors
    /// Returns the cause when the file is not there or is not a picture.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.picture_pixels(std::path::Path::new("/none.png"), 2048).is_err());
    /// ```
    pub fn picture_pixels(
        &mut self,
        path: &Path,
        largest_side: u32,
    ) -> Result<PictureRows, WorkspaceError> {
        let (_, bytes) = self.read_canonical(path)?;
        let mut picture = decode_picture(&bytes)
            .map_err(|cause| WorkspaceError::Invalid(format!("{}: {cause}", path.display())))?;
        let (width, height) = picture.dimensions();
        if width.max(height) > largest_side {
            picture = picture.thumbnail(largest_side, largest_side);
        }
        let extents = [[picture.width(), picture.height()], [width, height]];
        let pixels = picture.to_rgba8().pixels().map(|pixel| pixel.0).collect();
        Ok((pixels, extents))
    }
}

#[cfg(test)]
#[path = "workspace_picture_pixels_tests.rs"]
mod tests;
