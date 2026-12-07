// SPDX-License-Identifier: GPL-2.0-only
//! Delegates `previewPicture` storage to `oblikovati_storage` (`#4288`, `ADR-0028`).

use super::{DocumentPackage, PackageCodecError};
pub use oblikovati_storage::{SavedPicture, preview_picture_of_file};
use oblikovati_storage::{decode_preview_section, encode_preview_section};

const SECTION: &str = "previewPicture";

impl DocumentPackage {
    /// Read the stored picture; a file saved without one has none.
    /// Example: `let picture = package.restore_preview_picture()?;`.
    pub fn restore_preview_picture(&self) -> Result<Option<SavedPicture>, PackageCodecError> {
        self.root()
            .get(SECTION)
            .map(decode_preview_section)
            .transpose()
    }

    /// Store this picture, or leave the file without one.
    /// Example: `let saved = package.with_preview_picture(Some(&picture));`.
    pub fn with_preview_picture(&self, picture: Option<&SavedPicture>) -> Self {
        let mut candidate = self.clone();
        match picture {
            Some(picture) => {
                candidate
                    .root_mut()
                    .insert(SECTION.into(), encode_preview_section(picture));
            }
            None => {
                candidate.root_mut().remove(SECTION);
            }
        }
        candidate
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use oblikovati_storage::encode_preview_section_rgb;

    fn package() -> DocumentPackage {
        DocumentPackage::empty(oblikovati_api::types::DOCUMENT_PART, "Part1")
    }

    fn picture() -> SavedPicture {
        SavedPicture {
            extent: [2, 1],
            rgb: vec![[1, 2, 3], [250, 251, 252]],
        }
    }

    #[test]
    fn a_stored_picture_survives_the_file_encoding() {
        let package = package().with_preview_picture(Some(&picture()));
        let decoded = DocumentPackage::decode(&package.encode().unwrap()).unwrap();
        assert_eq!(decoded.restore_preview_picture().unwrap(), Some(picture()));
    }

    #[test]
    fn saving_without_a_picture_takes_the_old_one_away() {
        let package = package().with_preview_picture(Some(&picture()));
        let without = package.with_preview_picture(None);
        assert_eq!(without.restore_preview_picture().unwrap(), None);
    }

    #[test]
    fn a_picture_shorter_than_its_extent_is_refused_with_both_lengths() {
        let mut package = package().with_preview_picture(Some(&picture()));
        let mut section = encode_preview_section_rgb(&picture());
        section["width"] = 3.into();
        package.root_mut().insert(SECTION.into(), section);
        let refusal = package.restore_preview_picture().unwrap_err();
        assert!(
            refusal.0.contains("6 bytes") && refusal.0.contains("9 bytes"),
            "{refusal:?}"
        );
    }

    #[test]
    fn a_missing_file_has_no_picture() {
        assert_eq!(
            preview_picture_of_file(std::path::Path::new("/nonexistent/part.opd")),
            None
        );
    }
}
