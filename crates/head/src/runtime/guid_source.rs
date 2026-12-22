// SPDX-License-Identifier: GPL-2.0-only
//! Document identity source of the desktop runtime.

use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};

/// Deterministic offline GUID source for desktop document sessions.
pub(super) struct DesktopGuidSource {
    pub(super) counter: u64,
}

impl Default for DesktopGuidSource {
    fn default() -> Self {
        Self { counter: 1 }
    }
}

impl GuidSource for DesktopGuidSource {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        let n = self.counter;
        self.counter = self.counter.wrapping_add(1);
        format!("4f424c4b-5654-4000-8000-{n:012x}").parse().map_err(
            |e: oblikovati_foundation::DocumentGuidError| {
                IdentityTransitionError::Randomness(e.to_string())
            },
        )
    }
}
