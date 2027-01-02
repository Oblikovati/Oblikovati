// SPDX-License-Identifier: GPL-2.0-only
//! The plane whose axes the typed coordinates and the grid use (#4405).

use super::{PartDocument, old_attributes::OLD_CONSTRUCTION_PLANE};

impl PartDocument {
    /// The reference of the construction plane, such as `plane/4`; nothing for the axes of the
    /// part. The plane can be a deleted one.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// assert!(doc.construction_plane().is_none());
    /// ```
    pub fn construction_plane(&self) -> Option<&str> {
        self.extras.construction_plane.as_deref()
    }

    /// Use the axes of a different plane. The caller makes sure that the reference is a plane.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::PartDocument;
    /// let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// doc.set_construction_plane(Some("origin/plane/xz"));
    /// assert_eq!(doc.construction_plane(), Some("origin/plane/xz"));
    /// ```
    pub fn set_construction_plane(&mut self, plane: Option<&str>) {
        if self.construction_plane() == plane {
            return;
        }
        self.forget_old_text(OLD_CONSTRUCTION_PLANE);
        self.extras.construction_plane = plane.map(Into::into);
        self.bump_generation();
    }
}
