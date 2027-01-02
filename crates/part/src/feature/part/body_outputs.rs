// SPDX-License-Identifier: GPL-2.0-only
//! Commit the bodies of one feature that makes or replaces more than one body (#4405).
use super::{PartFeatureEvaluation, PartFeatureFailure, body_lineage::BodySlot};
use crate::{
    feature::{FeatureId, delete_face::ResolvedDeleteFace},
    kernel::{EvaluationFailure, NamedSolid, PartKernelEvaluator},
};
use std::collections::{BTreeMap, BTreeSet};

type EvaluationResult<T> = Result<T, PartFeatureFailure<EvaluationFailure>>;

/// A body whose place an output takes, or only some faces of that body.
#[derive(Clone, Debug)]
pub(super) struct ReplacedPart {
    pub(super) slot: BodySlot,
    /// The keys of the faces that go away. An empty list is the complete body.
    pub(super) faces: Vec<Vec<u8>>,
}

impl From<BodySlot> for ReplacedPart {
    fn from(slot: BodySlot) -> Self {
        let faces = Vec::new();
        Self { slot, faces }
    }
}

/// One body of a feature, and the bodies whose place it takes. Several outputs can take the place of
/// one body, and an output that replaces nothing is a new body.
pub(super) struct BodyOutput {
    /// The number of the output in its feature. It must not change when another output goes away.
    output: u32,
    replaces: Vec<ReplacedPart>,
    body: NamedSolid,
}

impl BodyOutput {
    pub(super) fn new(
        output: u32,
        replaces: impl IntoIterator<Item = impl Into<ReplacedPart>>,
        body: NamedSolid,
    ) -> Self {
        Self {
            output,
            replaces: replaces.into_iter().map(Into::into).collect(),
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
    ) -> EvaluationResult<()> {
        self.commit_with_rests(feature, outputs, BTreeMap::new())
    }

    /// Register the bodies of an edit of surfaces. The surfaces that the edit did not select stay in
    /// their body, with its name and their keys; when that is not possible, the edit fails and the
    /// part stays as it is (#4405).
    pub(super) fn commit_surface_outputs(
        &mut self,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        outputs: Vec<BodyOutput>,
    ) -> EvaluationResult<()> {
        let mut rests = BTreeMap::new();
        for (slot, faces) in taken_faces(&outputs) {
            if let Some(rest) = self.body_without(backend, feature, slot, faces)? {
                rests.insert(slot, rest);
            }
        }
        self.commit_with_rests(feature, outputs, rests)
    }

    /// The body in `slot` without `faces`, or nothing when these are all its faces.
    fn body_without(
        &self,
        backend: &mut PartKernelEvaluator<'_>,
        feature: FeatureId,
        slot: BodySlot,
        faces: BTreeSet<Vec<u8>>,
    ) -> EvaluationResult<Option<NamedSolid>> {
        let body = self.require_body(slot, "edited body")?;
        let all = body.face_reference_keys(backend.history, backend.document);
        if all.map_err(PartFeatureFailure::BodyReference)?.len() == faces.len() {
            return Ok(None);
        }
        let rest = backend.evaluate_delete_face(feature, body, removal_of(faces));
        rest.map(Some).map_err(|cause| no_rest(slot, &cause))
    }

    fn keep_first_order(&mut self, feature: FeatureId, outputs: &[BodyOutput]) {
        for first in outputs.iter().filter(|one| one.output == 0) {
            self.keep_face_order(feature, &first.body);
        }
    }

    fn commit_with_rests(
        &mut self,
        feature: FeatureId,
        outputs: Vec<BodyOutput>,
        rests: BTreeMap<BodySlot, NamedSolid>,
    ) -> EvaluationResult<()> {
        let slots = distinct_slots(feature, &outputs)?;
        let replaced = replaced_slots(feature, &outputs, &rests);
        self.body_lineage
            .replace_many_with_outputs(&replaced, feature, slots)
            .map_err(PartFeatureFailure::BodyReference)?;
        for (source, _) in &replaced {
            self.bodies.remove(source);
        }
        self.keep_first_order(feature, &outputs);
        let made = outputs.into_iter().map(|one| (one.slot(feature), one.body));
        self.bodies.extend(made.chain(rests));
        Ok(())
    }
}

fn removal_of(faces: BTreeSet<Vec<u8>>) -> ResolvedDeleteFace {
    ResolvedDeleteFace {
        faces: faces.into_iter().collect(),
        heal_remaining_faces: false,
        select_lump_or_void: false,
    }
}

fn no_rest(
    slot: BodySlot,
    cause: &PartFeatureFailure<EvaluationFailure>,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::BodyReference(format!(
        "body {slot:?} after the edit of one surface: expected a valid body from the other \
         surfaces, got {cause:?}"
    ))
}

fn distinct_slots(
    feature: FeatureId,
    outputs: &[BodyOutput],
) -> EvaluationResult<BTreeSet<BodySlot>> {
    let slots: BTreeSet<_> = outputs.iter().map(|one| one.slot(feature)).collect();
    if slots.len() == outputs.len() {
        return Ok(slots);
    }
    Err(PartFeatureFailure::BodyReference(format!(
        "body feature {feature:?}, {} outputs in slots {slots:?}: expected one slot each",
        outputs.len()
    )))
}

/// The faces that go away from each body of which some faces stay.
fn taken_faces(outputs: &[BodyOutput]) -> BTreeMap<BodySlot, BTreeSet<Vec<u8>>> {
    let mut taken = BTreeMap::<BodySlot, BTreeSet<Vec<u8>>>::new();
    let parts = || outputs.iter().flat_map(|output| &output.replaces);
    for part in parts() {
        taken
            .entry(part.slot)
            .or_default()
            .extend(part.faces.iter().cloned());
    }
    for complete in parts().filter(|part| part.faces.is_empty()) {
        taken.remove(&complete.slot);
    }
    taken
}

/// Each replaced body with the outputs that take its place. A body with a rest also stays.
fn replaced_slots(
    feature: FeatureId,
    outputs: &[BodyOutput],
    rests: &BTreeMap<BodySlot, NamedSolid>,
) -> Vec<(BodySlot, BTreeSet<BodySlot>)> {
    let mut replaced = BTreeMap::<BodySlot, BTreeSet<BodySlot>>::new();
    for output in outputs {
        for source in &output.replaces {
            replaced
                .entry(source.slot)
                .or_default()
                .insert(output.slot(feature));
        }
    }
    for (source, targets) in &mut replaced {
        targets.extend(rests.contains_key(source).then_some(*source));
    }
    replaced.into_iter().collect()
}
