// SPDX-License-Identifier: GPL-2.0-only
//! Carry named input lineage into a detached Hole cut (#4093).
use super::*;

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named::blend) fn with_blend_input<T, E: From<String>>(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        build: impl FnOnce(super::super::BlendInputTopology<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let input = self.source_topology(history, document)?;
        build(super::super::BlendInputTopology {
            body: &input.body,
            source: input.entities,
            source_bodies: input.body_keys,
            body_parent: self.active_body.clone(),
            primary_body: self.primary_body.clone(),
            inherited_deleted: self.deleted.clone(),
            inherited_splits: self.splits.clone(),
            resolution: self.resolution,
        })
    }

    pub(in crate::kernel::prism::named) fn achieved_tolerance(
        &self,
    ) -> Option<PrismAchievedTolerance> {
        self.achieved_tolerance
    }
    pub(in crate::kernel::prism::named) fn hole_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        request: &super::super::HoleRequest<'_>,
    ) -> Result<BlendCandidate, String> {
        self.with_blend_input(history, document, |input| {
            super::super::hole::build_hole_candidate(input, history, document, request)
        })
    }
    pub(in crate::kernel::prism::named) fn slot_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        request: &super::super::SlotRequest<'_>,
    ) -> Result<BlendCandidate, String> {
        self.with_blend_input(history, document, |input| {
            super::super::slot::build_slot_candidate(input, history, document, request)
        })
    }
    pub(in crate::kernel::prism::named) fn draft_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        request: &super::super::DraftRequest<'_>,
    ) -> Result<BlendCandidate, String> {
        self.with_blend_input(history, document, |input| {
            super::super::draft::build_draft_candidate(input, history, document, request)
        })
    }
    pub(in crate::kernel::prism::named) fn delete_face_candidate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        request: &super::super::DeleteFaceRequest<'_>,
    ) -> Result<BlendCandidate, String> {
        self.with_blend_input(history, document, |input| {
            super::super::delete_face::build_delete_face_candidate(
                input, history, document, request,
            )
        })
    }
    pub(in crate::kernel::prism::named) fn split_candidates(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        resolved: &crate::feature::split::ResolvedSplit,
    ) -> Result<Vec<BlendCandidate>, String> {
        self.with_blend_input(history, document, |input| {
            super::super::split::build_split_candidates(input, history, document, feature, resolved)
        })
    }
}
