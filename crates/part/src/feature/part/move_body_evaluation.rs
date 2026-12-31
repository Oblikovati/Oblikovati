// SPDX-License-Identifier: GPL-2.0-only
//! Replace exactly one named body after a validated rigid motion (#4097).
use super::{PartFeatureEvaluation, PartFeatureFailure};
use crate::{
    feature::{
        FeatureId,
        move_body::{MoveBodyDefinition, ResolvedBodyMotion},
    },
    history::DocumentSnapshot,
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};

type Moved = Result<(), PartFeatureFailure<EvaluationFailure>>;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_move_body(
        &mut self,
        snapshot: &DocumentSnapshot,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MoveBodyDefinition,
    ) -> Moved {
        let motions = definition
            .resolve(&snapshot.parameters)
            .map_err(PartFeatureFailure::MoveBodyInput)?;
        self.move_named_body(backend, feature, definition, &motions)?;
        self.body_lineage.add_motions(feature.into(), &motions);
        Ok(())
    }

    fn move_named_body(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        definition: &MoveBodyDefinition,
        motions: &[ResolvedBodyMotion],
    ) -> Moved {
        self.replace_resolved_body(
            backend,
            feature,
            definition.body_source(),
            definition.body(),
            "move ",
            |backend, before| backend.evaluate_move_body(feature, before, motions),
        )
    }
}
