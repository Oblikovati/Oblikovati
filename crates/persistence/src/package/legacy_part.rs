// SPDX-License-Identifier: GPL-2.0-only
//! Transitional Strangler-Fig delegation to `oblikovati-part`.
use super::{DocumentPackage, PackageCodecError};
pub use oblikovati_part::legacy::codec::{
    LegacyCapBindingVerifier, LegacyExtrusionCandidate, LegacyExtrusionFaceProducer,
    LegacyExtrusionFaceRole, LegacyPartCandidate, LegacyProfileResolver, LegacySideLineageWitness,
};

impl DocumentPackage {
    pub fn prepare_legacy_part_candidate(
        &self,
        resolver: &dyn LegacyProfileResolver,
    ) -> Result<LegacyPartCandidate, PackageCodecError> {
        self.to_part_package()
            .prepare_legacy_part_candidate(resolver)
    }
}
