// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler delegation; canonical parameter codec lives in `oblikovati-parameters`.
use super::{DocumentPackage, PackageCodecError};
use oblikovati_model::{parameter::ParameterCollection, units::UnitsOfMeasure};
use oblikovati_parameters::ParameterCodec;
pub use oblikovati_parameters::RestoredParameters;

impl DocumentPackage {
    pub fn restore_document_parameters(&self) -> Result<RestoredParameters, PackageCodecError> {
        ParameterCodec::restore_document_parameters(self.raw())
    }

    pub fn restore_parameters(
        &self,
        units: UnitsOfMeasure,
    ) -> Result<RestoredParameters, PackageCodecError> {
        ParameterCodec::restore_parameters(self.raw(), units)
    }

    pub fn with_parameters(
        &self,
        parameters: &ParameterCollection<u64>,
        units: UnitsOfMeasure,
    ) -> Result<Self, PackageCodecError> {
        Ok(self.with_raw(ParameterCodec::with_parameters(
            self.raw(),
            parameters,
            units,
        )?))
    }

    pub fn with_parameter_reservations(
        &self,
        parameters: &ParameterCollection<u64>,
        mark: u64,
    ) -> Result<Self, PackageCodecError> {
        Ok(self.with_raw(ParameterCodec::with_parameter_reservations(
            self.raw(),
            parameters,
            mark,
        )?))
    }

    pub fn with_derived_reservations(&self, mark: i64) -> Result<Self, PackageCodecError> {
        Ok(self.with_raw(ParameterCodec::with_derived_reservations(self.raw(), mark)?))
    }
}
