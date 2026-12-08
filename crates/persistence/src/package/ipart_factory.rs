// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
use super::{DocumentPackage, PackageCodecError};
use oblikovati_model::ipart_factory::IpartFactory;

impl DocumentPackage {
    pub fn restore_ipart_factory(&self) -> Result<Option<IpartFactory>, PackageCodecError> {
        self.to_part_package().restore_ipart_factory()
    }
    pub fn with_ipart_factory(
        &self,
        factory: Option<&IpartFactory>,
    ) -> Result<Self, PackageCodecError> {
        Ok(Self::from_part_package(
            self.to_part_package().with_ipart_factory(factory)?,
        ))
    }
}
