// SPDX-License-Identifier: GPL-2.0-only
//! Replace a body only after exact Shell evaluation succeeds (#4106).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::{
    feature::{FeatureId, shell::ShellDefinition},
    history::DocumentSnapshot,
};

impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_shell(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &ShellDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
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
