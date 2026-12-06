// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
use crate::package::{DocumentPackage, PackageCodecError};
pub use oblikovati_part::legacy::codec::{
    INVENTOR_SOURCE_RESOURCE, INVENTOR_UNSUPPORTED_RESOURCE,
};

pub fn decode_inventor_part_package(bytes: &[u8]) -> Result<DocumentPackage, PackageCodecError> {
    Ok(DocumentPackage::from_part_package(
        oblikovati_part::legacy::codec::decode_inventor_part_package(bytes)?,
    ))
}
