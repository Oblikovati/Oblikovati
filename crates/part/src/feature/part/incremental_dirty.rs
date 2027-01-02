// SPDX-License-Identifier: GPL-2.0-only
//! Dirty-feature analysis and carry-forward delta helpers for incremental replay (#4210).
use super::{
    PartFeatureDefinition, PartFeatureEvaluation, PartReplayCheckpoints, renamed::RenamedFeatures,
    replay_boundary::feature_read_keys,
};
use crate::{
    feature::{FeatureEvaluationStatus, FeatureId, FeatureReadKey, FeatureSequence},
    history::DocumentSnapshot,
};
use std::collections::BTreeSet;

type ChangedInputs = (BTreeSet<u64>, BTreeSet<u64>);

pub(super) fn compute_dirty_features(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
    prev_seq: &FeatureSequence<PartFeatureDefinition>,
    curr_seq: &FeatureSequence<PartFeatureDefinition>,
    start: usize,
) -> Option<BTreeSet<FeatureId>> {
    let changed = changed_inputs(source, candidate)?;
    let renamed = RenamedFeatures::between(prev_seq, curr_seq);
    let mut dirty = BTreeSet::new();
    for idx in start..curr_seq.effective_end() {
        let curr = &curr_seq.features()[idx];
        if !recipe_unchanged(source, candidate, prev_seq, idx, curr)
            || reads_are_dirty(candidate, curr, &changed, &renamed, &dirty)
        {
            dirty.insert(curr.id());
        }
    }
    Some(dirty)
}

/// The sketches and the parameters with another value.
fn changed_inputs(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
) -> Option<ChangedInputs> {
    let sketches = changed_sketch_ids(source, candidate)?;
    Some((sketches, changed_param_ids(source, candidate)?))
}

fn changed_sketch_ids(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
) -> Option<BTreeSet<u64>> {
    if source.sketches.same_evaluated_state(&candidate.sketches) {
        return Some(BTreeSet::new());
    }
    source
        .sketches
        .changed_evaluated_sketches(&candidate.sketches)
}

fn changed_param_ids(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
) -> Option<BTreeSet<u64>> {
    if source
        .parameters
        .same_evaluated_state(&candidate.parameters)
    {
        return Some(BTreeSet::new());
    }
    source
        .parameters
        .changed_evaluated_parameters(&candidate.parameters)
}

fn recipe_unchanged(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
    prev_seq: &FeatureSequence<PartFeatureDefinition>,
    idx: usize,
    curr: &crate::feature::AuthoredFeature<PartFeatureDefinition>,
) -> bool {
    let id = curr.id();
    prev_seq.features().get(idx).is_some_and(|prev| {
        prev.id() == id
            && prev.same_replay_recipe(curr)
            && source.freeform_cages.get(&id.0) == candidate.freeform_cages.get(&id.0)
    })
}

fn reads_are_dirty(
    candidate: &DocumentSnapshot,
    curr: &crate::feature::AuthoredFeature<PartFeatureDefinition>,
    (changed_sketches, changed_params): &ChangedInputs,
    renamed: &RenamedFeatures<'_>,
    dirty: &BTreeSet<FeatureId>,
) -> bool {
    let Some(keys) = feature_read_keys(candidate, curr) else {
        return true;
    };
    if renamed.can_change(candidate, curr) {
        return true;
    }
    keys.iter().any(|key| match key {
        FeatureReadKey::Sketch(s) => changed_sketches.contains(s),
        FeatureReadKey::Parameter(p) => changed_params.contains(p),
        FeatureReadKey::Feature(f) => dirty.contains(f),
    })
}

pub(super) fn can_carry_forward<Body, Failure>(
    previous: &PartReplayCheckpoints<Body, Failure>,
    prev_seq: &FeatureSequence<PartFeatureDefinition>,
    curr_seq: &FeatureSequence<PartFeatureDefinition>,
    dirty: Option<&BTreeSet<FeatureId>>,
    (idx, id): (usize, FeatureId),
) -> bool {
    if dirty.is_none_or(|d| d.contains(&id)) || idx + 1 >= previous.states.len() {
        return false;
    }
    if !same_feature_at(prev_seq, curr_seq, idx, id) {
        return false;
    }
    prev_state_carriable(&previous.states[idx + 1], idx, id)
}

fn same_feature_at(
    prev_seq: &FeatureSequence<PartFeatureDefinition>,
    curr_seq: &FeatureSequence<PartFeatureDefinition>,
    idx: usize,
    id: FeatureId,
) -> bool {
    let Some(curr) = curr_seq.features().get(idx) else {
        return false;
    };
    prev_seq
        .features()
        .get(idx)
        .is_some_and(|prev| prev.id() == id && prev.same_replay_recipe(curr))
}

fn prev_state_carriable<Body, Failure>(
    prev_after: &PartFeatureEvaluation<Body, Failure>,
    idx: usize,
    id: FeatureId,
) -> bool {
    let has_delta = prev_after.bodies.keys().any(|slot| slot.feature == id)
        || prev_after.deleted.contains_key(&id);
    has_delta
        && prev_after.health.get(idx).is_some_and(|rec| {
            rec.feature == id && matches!(rec.status, FeatureEvaluationStatus::Healthy)
        })
}

pub(super) fn apply_feature_delta<Body, Failure, E>(
    target: &mut PartFeatureEvaluation<Body, Failure>,
    prev_before: &PartFeatureEvaluation<Body, Failure>,
    prev_after: &PartFeatureEvaluation<Body, Failure>,
    id: FeatureId,
    rebind: &mut impl FnMut(&Body) -> Result<Body, E>,
) -> Result<(), E> {
    apply_body_delta(target, prev_before, prev_after, id, rebind)?;
    target
        .body_lineage
        .carry_forward_delta(&prev_before.body_lineage, &prev_after.body_lineage);
    target
        .live_inputs
        .carry_forward(&prev_after.live_inputs, id);
    copy_feature_metadata_delta(target, prev_after, id);
    Ok(())
}

fn apply_body_delta<Body, Failure, E>(
    target: &mut PartFeatureEvaluation<Body, Failure>,
    prev_before: &PartFeatureEvaluation<Body, Failure>,
    prev_after: &PartFeatureEvaluation<Body, Failure>,
    id: FeatureId,
    rebind: &mut impl FnMut(&Body) -> Result<Body, E>,
) -> Result<(), E> {
    for slot in prev_before.bodies.keys() {
        if !prev_after.bodies.contains_key(slot) {
            target.bodies.remove(slot);
        }
    }
    for (slot, body) in &prev_after.bodies {
        if slot.feature == id || prev_after.body_lineage.is_reduced_by(id, *slot) {
            target.bodies.insert(*slot, rebind(body)?);
        }
    }
    Ok(())
}

fn copy_feature_metadata_delta<Body, Failure>(
    target: &mut PartFeatureEvaluation<Body, Failure>,
    prev_after: &PartFeatureEvaluation<Body, Failure>,
    id: FeatureId,
) {
    if let Some(deleted) = prev_after.deleted.get(&id) {
        target.deleted.insert(id, deleted.clone());
    }
    if let Some(trace) = prev_after.patterns.get(&id) {
        target.patterns.insert(id, trace.clone());
    }
    if let Some(names) = prev_after.file_names.get(&id) {
        target.file_names.insert(id, names.clone());
    }
    if let Some(perf) = prev_after.perf.get(&id) {
        target.perf.insert(id, *perf);
    }
}
