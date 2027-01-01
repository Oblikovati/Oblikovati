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
        self.keep_moved_sheet(backend, feature);
        Ok(())
    }

    /// A surface tool after the move reads the moved surface or curve, which the feature does not
    /// have in its definition (#4405). The faces of a solid are not an input of these tools.
    fn keep_moved_sheet(&mut self, backend: &PartKernelEvaluator<'_>, feature: FeatureId) {
        let Some(moved) = self.bodies.get(&feature.into()) else {
            return;
        };
        let place = (backend.history, backend.document);
        let key = moved.body_reference_key(place.0, place.1);
        let topology = key.and_then(|key| moved.topology_summary(place.0, place.1, key));
        let is_solid = !moved.is_surface() && topology.is_ok_and(|it| it.faces > 0);
        if is_solid {
            return;
        }
        if let Ok(sheet) = moved.body_to_definition(place.0, place.1, true) {
            self.live_inputs.set_sheet(feature, sheet);
        }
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
