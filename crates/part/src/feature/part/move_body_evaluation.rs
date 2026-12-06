// SPDX-License-Identifier: GPL-2.0-only
//! Replace exactly one named body after a validated rigid motion (#4097).
use super::{PartFeatureEvaluation, PartFeatureEvaluator, PartFeatureFailure};
use crate::{
    feature::{FeatureId, move_body::MoveBodyDefinition},
    history::DocumentSnapshot,
};
impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    pub(super) fn evaluate_move_body<B: PartFeatureEvaluator<Body = Body, Failure = Failure>>(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut B,
        feature: FeatureId,
        definition: &MoveBodyDefinition,
    ) -> Result<(), PartFeatureFailure<Failure>> {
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
