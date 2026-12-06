// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
use super::{DocumentPackage, PackageCodecError};
use oblikovati_model::feature::{FeatureSequence, work_plane::WorkPlaneDefinition};
pub use oblikovati_part::legacy::codec::RestoredWorkGeometry;

impl DocumentPackage {
    pub fn restore_work_planes(&self) -> Result<RestoredWorkGeometry, PackageCodecError> {
        self.to_part_package().restore_work_planes()
    }
    pub fn with_work_planes(
        &self,
        program: &FeatureSequence<WorkPlaneDefinition>,
        mark: u64,
    ) -> Result<Self, PackageCodecError> {
        Ok(Self::from_part_package(
            self.to_part_package().with_work_planes(program, mark)?,
        ))
    }
    pub fn restore_work_geometry(&self) -> Result<RestoredWorkGeometry, PackageCodecError> {
        self.to_part_package().restore_work_geometry()
    }
    pub fn with_work_geometry(
        &self,
        program: &FeatureSequence<WorkPlaneDefinition>,
        mark: u64,
    ) -> Result<Self, PackageCodecError> {
        Ok(Self::from_part_package(
            self.to_part_package().with_work_geometry(program, mark)?,
        ))
    }
}
