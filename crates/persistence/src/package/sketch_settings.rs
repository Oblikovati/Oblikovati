// SPDX-License-Identifier: GPL-2.0-only
//! Strangler delegation to `oblikovati-sketch::SketchCodec` for `sketchSettings`.

use super::{DocumentPackage, PackageCodecError};
use oblikovati_model::sketch_settings::SketchSettings;
use oblikovati_sketch::SketchCodec;

impl DocumentPackage {
    /// Restore explicit settings, keeping absent/null records distinct from document defaults.
    pub fn restore_sketch_settings(&self) -> Result<Option<SketchSettings>, PackageCodecError> {
        SketchCodec::restore_sketch_settings(self.raw())
    }

    /// Replace known settings while retaining extension fields and all other package sections.
    pub fn with_sketch_settings(
        &self,
        settings: Option<&SketchSettings>,
    ) -> Result<Self, PackageCodecError> {
        Ok(self.with_raw(SketchCodec::with_sketch_settings(
            self.raw(),
            settings,
        )?))
    }
}
