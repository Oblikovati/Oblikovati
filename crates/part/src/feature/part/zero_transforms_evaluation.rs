// SPDX-License-Identifier: GPL-2.0-only
//! Forget the motion of bodies; the bodies stay in their slots (#4405).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::{
    feature::{
        FeatureId, body_placement::BodyPlacement, zero_transforms::ZeroTransformsDefinition,
    },
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};
use std::collections::BTreeSet;

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    pub(super) fn evaluate_zero_transforms(
        &mut self,
        backend: &PartKernelEvaluator<'_>,
        definition: &ZeroTransformsDefinition,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let mut seen = BTreeSet::new();
        let bodies = definition.bodies();
        let label = "zero transforms body";
        for slot in self.resolve_distinct_slots(backend, bodies, &mut seen, label)? {
            self.body_lineage.zero_placement(slot);
        }
        Ok(())
    }
}

impl<Body, Failure> PartFeatureEvaluation<Body, Failure> {
    /// The motion since the zero position, for a slot of `ordered_body_slots`.
    /// Example: `evaluation.body_placement((feature, 0)).translation()`.
    pub(crate) fn body_placement(&self, (feature, output): (FeatureId, u32)) -> BodyPlacement {
        self.body_lineage.placement(BodySlot { feature, output })
    }

    /// Whether `source` made the body in this slot, or a body that other features changed to it.
    /// Example: `evaluation.body_came_from((scale, 0), curve)`.
    pub(crate) fn body_came_from(
        &self,
        (feature, output): (FeatureId, u32),
        source: FeatureId,
    ) -> bool {
        let slot = BodySlot { feature, output };
        feature == source || self.body_lineage.candidates(source).any(|it| it == slot)
    }
}
