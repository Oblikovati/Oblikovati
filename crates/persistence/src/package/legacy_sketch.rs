// SPDX-License-Identifier: GPL-2.0-only
//! Strangler delegation to `oblikovati-sketch::SketchCodec` for legacy `model.sketches` import.

use super::{DocumentPackage, PackageCodecError};
use oblikovati_sketch::SketchCodec;

pub use oblikovati_sketch::LegacySketchCandidate;

impl DocumentPackage {
    /// Convert supported legacy `model.sketches` into a candidate without mutating this package.
    pub fn prepare_legacy_sketch_candidate(
        &self,
    ) -> Result<LegacySketchCandidate, PackageCodecError> {
        SketchCodec::prepare_legacy_sketch_candidate(&self.raw)
    }
}
