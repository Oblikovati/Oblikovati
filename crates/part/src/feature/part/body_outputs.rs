// SPDX-License-Identifier: GPL-2.0-only
//! Commit the bodies of one feature that makes or replaces more than one body (#4405).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::{
    feature::FeatureId,
    kernel::{EvaluationFailure, NamedSolid},
};
use std::collections::{BTreeMap, BTreeSet};

/// One body of a feature, and the bodies whose place it takes. Several outputs can take the place of
/// one body, and an output that replaces nothing is a new body.
pub(super) struct BodyOutput {
    /// The number of the output in its feature. It must not change when another output goes away.
    output: u32,
    replaces: Vec<BodySlot>,
    body: NamedSolid,
}

impl BodyOutput {
    pub(super) fn new(
        output: u32,
        replaces: impl IntoIterator<Item = BodySlot>,
        body: NamedSolid,
    ) -> Self {
        Self {
            output,
            replaces: replaces.into_iter().collect(),
            body,
        }
    }

    fn slot(&self, feature: FeatureId) -> BodySlot {
        BodySlot {
            feature,
            output: self.output,
        }
    }
}

impl PartFeatureEvaluation<NamedSolid, EvaluationFailure> {
    /// Register all bodies of `feature` in one step, or none of them.
    pub(super) fn commit_outputs(
        &mut self,
        feature: FeatureId,
        outputs: Vec<BodyOutput>,
    ) -> Result<(), PartFeatureFailure<EvaluationFailure>> {
        let slots = distinct_slots(feature, &outputs)?;
        let replaced = replaced_slots(feature, &outputs);
        self.body_lineage
            .replace_many_with_outputs(&replaced, feature, slots)
            .map_err(PartFeatureFailure::BodyReference)?;
        for (source, _) in &replaced {
            self.bodies.remove(source);
        }
        let made = outputs.into_iter().map(|one| (one.slot(feature), one.body));
        self.bodies.extend(made);
        Ok(())
    }
}

fn distinct_slots(
    feature: FeatureId,
    outputs: &[BodyOutput],
) -> Result<BTreeSet<BodySlot>, PartFeatureFailure<EvaluationFailure>> {
    let slots: BTreeSet<_> = outputs.iter().map(|one| one.slot(feature)).collect();
    if slots.len() == outputs.len() {
        return Ok(slots);
    }
    Err(PartFeatureFailure::BodyReference(format!(
        "body feature {feature:?}, {} outputs in slots {slots:?}: expected one slot each",
        outputs.len()
    )))
}

/// Each replaced body with the outputs that take its place.
fn replaced_slots(
    feature: FeatureId,
    outputs: &[BodyOutput],
) -> Vec<(BodySlot, BTreeSet<BodySlot>)> {
    let mut replaced = BTreeMap::<BodySlot, BTreeSet<BodySlot>>::new();
    for output in outputs {
        for source in &output.replaces {
            replaced
                .entry(*source)
                .or_default()
                .insert(output.slot(feature));
        }
    }
    replaced.into_iter().collect()
}
