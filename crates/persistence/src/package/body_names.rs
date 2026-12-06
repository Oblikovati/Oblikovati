// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
use super::{DocumentPackage, PackageCodecError};
use std::collections::BTreeMap;

impl DocumentPackage {
    pub fn restore_body_names(&self) -> Result<BTreeMap<String, String>, PackageCodecError> {
        self.to_part_package().restore_body_names()
    }
    pub fn with_body_names(
        &self,
        names: &BTreeMap<String, String>,
    ) -> Result<Self, PackageCodecError> {
        Ok(Self::from_part_package(
            self.to_part_package().with_body_names(names)?,
        ))
    }
}
