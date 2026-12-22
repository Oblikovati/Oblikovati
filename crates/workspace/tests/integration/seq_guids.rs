// SPDX-License-Identifier: GPL-2.0-only
//! Deterministic sequential `GuidSource` helper shared across workspace integration tests.

use oblikovati_foundation::{DocumentGuid, GuidSource, IdentityTransitionError};

#[derive(Default)]
pub(crate) struct SeqGuids(u64);

impl GuidSource for SeqGuids {
    fn generate(&mut self) -> Result<DocumentGuid, IdentityTransitionError> {
        self.0 += 1;
        Ok(format!("00000000-0000-4000-8000-{:012x}", self.0)
            .parse()
            .unwrap())
    }
}
