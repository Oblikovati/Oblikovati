// SPDX-License-Identifier: GPL-2.0-only
//! Retain named input lineage through a rigid motion (#4097).
use super::*;
use martensite_tkmath::gp::Transform3;
impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn rigid_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        transform: Transform3,
        achieved: Option<PrismAchievedTolerance>,
    ) -> Result<BlendCandidate, String> {
        self.with_blend_input(history, document, |input| {
            super::super::rigid_motion::build_rigid(input, history, document, transform, achieved)
        })
    }
}
