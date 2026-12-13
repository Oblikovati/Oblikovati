// SPDX-License-Identifier: GPL-2.0-only
//! Delegates `displaySettings.camera` storage to `oblikovati_storage`.

use super::{DocumentPackage, PackageCodecError};
pub use oblikovati_storage::SavedDocumentCamera;

impl DocumentPackage {
    /// Read the persisted viewport camera from `displaySettings.camera`, if present.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::DOCUMENT_PART;
    /// use oblikovati_persistence::package::DocumentPackage;
    /// let pkg = DocumentPackage::empty(DOCUMENT_PART, "Part1");
    /// assert_eq!(pkg.restore_saved_camera().unwrap(), None);
    /// ```
    pub fn restore_saved_camera(&self) -> Result<Option<SavedDocumentCamera>, PackageCodecError> {
        self.raw.restore_saved_camera()
    }

    /// Store or remove `displaySettings.camera` while preserving sibling display settings.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::{DOCUMENT_PART, ORTHOGRAPHIC_PROJECTION};
    /// use oblikovati_persistence::package::{DocumentPackage, SavedDocumentCamera};
    /// let cam = SavedDocumentCamera {
    ///     eye: [10.0, 10.0, 10.0], target: [0.0, 0.0, 0.0], up: [0.0, 1.0, 0.0],
    ///     scale: 15.0, near: 0.1, far: 100.0, projection: ORTHOGRAPHIC_PROJECTION.0,
    /// };
    /// let pkg = DocumentPackage::empty(DOCUMENT_PART, "Part1")
    ///     .with_saved_camera(Some(&cam)).unwrap();
    /// assert_eq!(pkg.restore_saved_camera().unwrap(), Some(cam));
    /// ```
    pub fn with_saved_camera(
        &self,
        camera: Option<&SavedDocumentCamera>,
    ) -> Result<Self, PackageCodecError> {
        Ok(Self {
            raw: self.raw.with_saved_camera(camera)?,
            resources: self.resources.clone(),
        })
    }
}
