// SPDX-License-Identifier: GPL-2.0-only
//! The certified limits of a body that comes from no other body of the part.
use super::{CertifiedNamedSolidEvaluator, PrismResolution, overlap};
use martensite_tkbrep::topods::Shape;

impl CertifiedNamedSolidEvaluator<'_> {
    /// The limits for an imported, given, or freeform body, from the size of the body itself.
    /// A body without limits is refused by each later Shell, Hole, Slot, and Boolean (#4378).
    /// It is `None` only when the host has no policy.
    ///
    /// Example: `let limits = self.source_body_resolution(&shape)?;`.
    pub(crate) fn source_body_resolution(
        &self,
        shape: &Shape,
    ) -> Result<Option<PrismResolution>, String> {
        let Some(policy) = self.resolution_policy() else {
            return Ok(None);
        };
        policy.for_size(overlap::diagonal(shape)?).map(Some)
    }
}
