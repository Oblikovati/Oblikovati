// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler delegation; canonical unit codec lives in `oblikovati-parameters`.
use super::{DocumentPackage, PackageCodecError};
use oblikovati_model::units::UnitsOfMeasure;
use oblikovati_parameters::ParameterCodec;

impl DocumentPackage {
    pub fn document_units(&self) -> Result<UnitsOfMeasure, PackageCodecError> {
        ParameterCodec::document_units(self.raw())
    }
}
