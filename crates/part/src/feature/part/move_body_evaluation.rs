// SPDX-License-Identifier: GPL-2.0-only
//! Replace exactly one named body after a validated rigid motion (#4097).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::{
    feature::{FeatureId, move_body::MoveBodyDefinition},
    history::DocumentSnapshot,
};
impl PartFeatureEvaluation<crate::kernel::NamedSolid, crate::kernel::EvaluationFailure> {
    pub(super) fn evaluate_move_body(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut crate::kernel::PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MoveBodyDefinition,
    ) -> Result<(), PartFeatureFailure<crate::kernel::EvaluationFailure>> {
        let motions = definition
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::MoveBodyInput)?;
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "move ",
            |backend, before| backend.evaluate_move_body(feature, before, &motions),
        )
    }
}
