// SPDX-License-Identifier: GPL-2.0-only
//! Validate named Mark inputs before replacing a current body (#3918).
use super::{PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure};
use crate::{
    feature::{FeatureId, mark::MarkDefinition},
    history::DocumentSnapshot,
};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_mark<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &MarkDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let input = definition
            .resolve_for_replay(snapshot, &self.datums)
            .map_err(PartFeatureFailure::MarkInput)?;
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "mark ",
            |backend, before| backend.evaluate_mark(feature, before, input),
        )
    }
}
