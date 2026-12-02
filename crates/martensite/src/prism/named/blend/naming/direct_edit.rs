// SPDX-License-Identifier: GPL-2.0-only
//! Retain named input lineage through Direct Edit transformations (#3918).
use super::*;
use oblikovati_model::feature::direct_edit::ResolvedDirectEdit;

impl BlendNamedTopology {
    pub(in crate::prism::named) fn direct_edit_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        resolved: &ResolvedDirectEdit,
        achieved: Option<PrismAchievedTolerance>,
    ) -> Result<BlendCandidate, String> {
        self.with_blend_input(history, document, |input| {
            super::super::direct_edit::build_direct_edit(
                input, history, document, resolved, achieved,
            )
        })
    }
}
