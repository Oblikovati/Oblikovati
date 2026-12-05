// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler delegation; canonical asset codec lives in `oblikovati-assets`.
use super::{DocumentPackage, PackageCodecError};
use oblikovati_assets::AssetCodec;
use oblikovati_model::assets::DocumentAssets;

impl DocumentPackage {
    pub fn restore_assets(&self) -> Result<DocumentAssets, PackageCodecError> {
        AssetCodec::restore_assets(self.raw())
    }

    pub fn with_assets(&self, assets: &DocumentAssets) -> Result<Self, PackageCodecError> {
        Ok(self.with_raw(AssetCodec::with_assets(self.raw(), assets)?))
    }
}
