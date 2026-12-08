// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
use super::{DocumentPackage, PackageCodecError};
use oblikovati_model::model_state::ModelStateMembers;

impl DocumentPackage {
    pub fn restore_model_states(&self) -> Result<Option<ModelStateMembers>, PackageCodecError> {
        self.to_part_package().restore_model_states()
    }
    pub fn with_model_states(
        &self,
        members: Option<&ModelStateMembers>,
    ) -> Result<Self, PackageCodecError> {
        Ok(Self::from_part_package(
            self.to_part_package().with_model_states(members)?,
        ))
    }
}
