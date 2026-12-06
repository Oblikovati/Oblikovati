// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
use super::{DocumentPackage, PackageCodecError};
use oblikovati_model::origin_visibility::OriginVisibility;

impl DocumentPackage {
    pub fn restore_origin_visibility(&self) -> Result<OriginVisibility, PackageCodecError> {
        self.to_part_package().restore_origin_visibility()
    }
    pub fn with_origin_visibility(
        &self,
        visibility: &OriginVisibility,
    ) -> Result<Self, PackageCodecError> {
        Ok(Self::from_part_package(
            self.to_part_package().with_origin_visibility(visibility)?,
        ))
    }
}
