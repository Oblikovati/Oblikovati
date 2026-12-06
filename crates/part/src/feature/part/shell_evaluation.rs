// SPDX-License-Identifier: GPL-2.0-only
//! Replace a body only after exact Shell evaluation succeeds (#4106).
use super::{PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure};
use crate::{
    feature::{FeatureId, shell::ShellDefinition},
    history::DocumentSnapshot,
};

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_shell<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &ShellDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
        let input = definition
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::ShellInput)?;
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "shell ",
            |backend, before| backend.evaluate_shell(feature, before, definition.openings(), input),
        )
    }
}
