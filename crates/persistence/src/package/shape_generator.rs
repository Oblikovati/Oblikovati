// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
use super::{DocumentPackage, PackageCodecError};
use oblikovati_model::shape_generator::ShapeGeneratorStudy;

impl DocumentPackage {
    pub fn restore_shape_generator(
        &self,
    ) -> Result<Option<ShapeGeneratorStudy>, PackageCodecError> {
        self.to_part_package().restore_shape_generator()
    }
    pub fn with_shape_generator(
        &self,
        study: Option<&ShapeGeneratorStudy>,
    ) -> Result<Self, PackageCodecError> {
        Ok(Self::from_part_package(
            self.to_part_package().with_shape_generator(study)?,
        ))
    }
}
