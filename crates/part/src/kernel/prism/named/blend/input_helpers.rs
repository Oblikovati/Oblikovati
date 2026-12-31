// SPDX-License-Identifier: GPL-2.0-only
//! Shared input-topology and candidate-assembly helpers for named blend operations.

use super::*;

impl NamedPrismSnapshot {
    pub(super) fn blend_input_topology(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
    ) -> Result<BlendInputTopology<'_>, String> {
        let source = self.blend_sources(history, document)?;
        let body = self.body_reference_key(history, document)?.to_vec();
        Ok(BlendInputTopology {
            body: &self.snapshot.shape,
            source,
            source_bodies: vec![body.clone()],
            body_parent: body.clone(),
            primary_body: body,
            inherited_deleted: Vec::new(),
            inherited_splits: Default::default(),
            resolution: self.certification.as_ref().map(|value| value.resolution),
        })
    }
}

type CopiedBodySources = (Shape, Vec<(Vec<u8>, Shape)>);

impl BlendInputTopology<'_> {
    pub(super) fn copy_body_and_sources(
        &mut self,
        label: &str,
    ) -> Result<CopiedBodySources, String> {
        let mut copier = crate::kernel::checked_shape::copy_shape(self.body, label)
            .map_err(|cause| cause.to_string())?;
        let sources = copy_named_sources(&mut copier, std::mem::take(&mut self.source))?;
        let body = copier.shape().map_err(|cause| cause.to_string())?.clone();
        Ok((body, sources))
    }

    pub(super) fn into_candidate(
        self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        shape: Shape,
        records: Vec<BlendHistoryRecord>,
        achieved_tolerance: Option<PrismAchievedTolerance>,
    ) -> BlendCandidate {
        let out = (
            history.evaluation_scope(),
            document,
            shape,
            records,
            achieved_tolerance,
        );
        build_blend_candidate(self, out)
    }
}

type CandidateOutput = (
    oblikovati_foundation::EvaluationScope,
    DocumentGuid,
    Shape,
    Vec<BlendHistoryRecord>,
    Option<PrismAchievedTolerance>,
);

fn build_blend_candidate(input: BlendInputTopology<'_>, out: CandidateOutput) -> BlendCandidate {
    let (scope, document, shape, history, achieved_tolerance) = out;
    BlendCandidate {
        resolution: input.resolution,
        achieved_tolerance,
        shape,
        history,
        source_bodies: input.source_bodies,
        body_parent: input.body_parent,
        primary_body: input.primary_body,
        inherited_deleted: input.inherited_deleted,
        inherited_splits: input.inherited_splits,
        document,
        scope,
        cached_properties: None,
        allow_split: false,
    }
}

impl BlendNamedTopology {
    pub(super) fn with_active_blend_input<T, E: From<String>>(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        build: impl FnOnce(BlendInputTopology<'_>) -> Result<T, E>,
    ) -> Result<T, E> {
        let source = self.source_topology(history, document)?;
        let body_parent = self.body_reference_key(history, document)?.to_vec();
        build(BlendInputTopology {
            body: &source.body,
            source: source.entities,
            source_bodies: source.body_keys,
            body_parent: body_parent.clone(),
            primary_body: body_parent,
            inherited_deleted: self.deleted_keys().to_vec(),
            inherited_splits: self.split_keys().clone(),
            resolution: self.resolution(),
        })
    }
}

impl NamedSolid {
    pub(crate) fn prior_non_body_keys(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        primary_body: &[u8],
    ) -> Result<Vec<Vec<u8>>, String> {
        let mut keys = self.reference_keys(history, document)?;
        keys.extend(self.subentity_reference_keys(history, document)?);
        if let Self::Derived(body) = self {
            keys.extend(body.live_keys().iter().cloned());
            keys.extend(body.deleted_keys().iter().cloned());
        }
        keys.retain(|k| k.as_slice() != primary_body);
        keys.sort();
        keys.dedup();
        Ok(keys)
    }
}
