// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
use super::{DocumentPackage, PackageCodecError};
pub use oblikovati_part::legacy::codec::LegacyFaceOffsetCandidate;

impl DocumentPackage {
    pub fn prepare_legacy_face_offsets(
        &self,
    ) -> Result<Vec<LegacyFaceOffsetCandidate>, PackageCodecError> {
        self.to_part_package().prepare_legacy_face_offsets()
    }
}
