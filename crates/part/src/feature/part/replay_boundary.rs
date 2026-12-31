// SPDX-License-Identifier: GPL-2.0-only
//! Conservative recipe boundary; callers must separately certify retained outputs.
use super::renamed::RenamedFeatures;
use crate::{
    feature::{FeatureReadKey, FeatureReplayRange},
    history::DocumentSnapshot,
};

impl DocumentSnapshot {
    /// Locate the earliest potentially changed part input, without certifying cached results.
    /// Example: `old.part_replay_change(&edited)` returns the dirty tail, if any.
    pub fn part_replay_change(&self, candidate: &Self) -> Option<FeatureReplayRange> {
        let previous = self.effective_work_geometry();
        let current = candidate.effective_work_geometry();
        let end = current.effective_end();
        let renamed = RenamedFeatures::between(&previous, &current);
        let mut start = first_feature_mismatch((self, &previous), (candidate, &current), &renamed);
        start = merge_sketch_change(self, candidate, start)?;
        start = merge_parameter_change(self, candidate, start);
        // The result must get the new names, also when no feature is computed again.
        let start = start.or_else(|| (!renamed.is_empty()).then_some(end))?;
        let unknown = has_unattributed_prefix(&previous, &current, start);
        Some(FeatureReplayRange {
            start: if unknown { 0 } else { start },
            end,
        })
    }
}

type Replayed<'a> = (
    &'a DocumentSnapshot,
    &'a crate::feature::FeatureSequence<super::PartFeatureDefinition>,
);

fn first_feature_mismatch(
    (source, previous): Replayed<'_>,
    (candidate, current): Replayed<'_>,
    renamed: &RenamedFeatures<'_>,
) -> Option<usize> {
    let (old_end, end) = (previous.effective_end(), current.effective_end());
    let shared = old_end.min(end);
    previous.features()[..shared]
        .iter()
        .zip(&current.features()[..shared])
        .position(|(old, new)| {
            !old.same_replay_recipe(new)
                || renamed.can_change(candidate, new)
                || source.freeform_cages.get(&old.id().0)
                    != candidate.freeform_cages.get(&new.id().0)
        })
        .or_else(|| (old_end != end).then_some(shared))
}

fn merge_sketch_change(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
    start: Option<usize>,
) -> Option<Option<usize>> {
    if source.sketches.same_evaluated_state(&candidate.sketches) {
        return Some(start);
    }
    let Some(changed) = source
        .sketches
        .changed_evaluated_sketches(&candidate.sketches)
    else {
        return Some(Some(0));
    };
    if changed.is_empty() {
        return Some(start);
    }
    let s = changed_sketch_start(source, candidate, &changed).unwrap_or(0);
    Some(Some(start.map_or(s, |i| i.min(s))))
}

fn merge_parameter_change(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
    start: Option<usize>,
) -> Option<usize> {
    if source
        .parameters
        .same_evaluated_state(&candidate.parameters)
    {
        return start;
    }
    let changed = different_parameters(source, candidate);
    let reader = changed.and_then(|ids| changed_parameter_start(source, candidate, &ids));
    let reader = reader.unwrap_or(0);
    Some(start.map_or(reader, |known| known.min(reader)))
}

/// The parameters with another value, or the parameters that are new or absent at the end of the
/// list. A new feature gets its parameters before it exists, and the part is computed between the
/// two: each earlier feature was computed again then (#4432).
fn different_parameters(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
) -> Option<std::collections::BTreeSet<u64>> {
    let (old, new) = (&source.parameters, &candidate.parameters);
    old.changed_evaluated_parameters(new)
        .or_else(|| old.appended_unchanged_parameters(new))
        .or_else(|| new.appended_unchanged_parameters(old))
}

fn has_unattributed_prefix(
    previous: &crate::feature::FeatureSequence<super::PartFeatureDefinition>,
    current: &crate::feature::FeatureSequence<super::PartFeatureDefinition>,
    start: usize,
) -> bool {
    previous.features()[..start]
        .iter()
        .chain(&current.features()[..start])
        .any(|feature| feature.reads().has_unattributed_reads())
}

fn changed_reader_start(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
    changed: &std::collections::BTreeSet<u64>,
    key_for: fn(u64) -> FeatureReadKey,
) -> Option<usize> {
    let old = source.effective_work_geometry();
    let new = candidate.effective_work_geometry();
    let old_start = reader_start(source, &old, changed, key_for)?;
    let new_start = reader_start(candidate, &new, changed, key_for)?;
    Some(old_start.min(new_start).min(new.effective_end()))
}

fn reader_start(
    snapshot: &DocumentSnapshot,
    sequence: &crate::feature::FeatureSequence<super::PartFeatureDefinition>,
    changed: &std::collections::BTreeSet<u64>,
    key_for: fn(u64) -> FeatureReadKey,
) -> Option<usize> {
    for (index, feature) in sequence.features()[..sequence.effective_end()]
        .iter()
        .enumerate()
    {
        let keys = feature_read_keys(snapshot, feature)?;
        if changed.iter().any(|id| keys.contains(&key_for(*id))) {
            return Some(index);
        }
    }
    Some(sequence.effective_end())
}

fn changed_parameter_start(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
    changed: &std::collections::BTreeSet<u64>,
) -> Option<usize> {
    changed_reader_start(source, candidate, changed, FeatureReadKey::Parameter)
}

fn changed_sketch_start(
    source: &DocumentSnapshot,
    candidate: &DocumentSnapshot,
    changed: &std::collections::BTreeSet<u64>,
) -> Option<usize> {
    changed_reader_start(source, candidate, changed, FeatureReadKey::Sketch)
}

pub(super) fn feature_read_keys(
    snapshot: &DocumentSnapshot,
    feature: &crate::feature::AuthoredFeature<super::PartFeatureDefinition>,
) -> Option<std::collections::BTreeSet<FeatureReadKey>> {
    if feature.reads().has_unattributed_reads() {
        return None;
    }
    let reads = definition_read_footprint(snapshot, feature.definition())?;
    if reads.has_unattributed_reads() {
        return None;
    }
    let mut keys: std::collections::BTreeSet<FeatureReadKey> =
        feature.reads().keys().iter().copied().collect();
    keys.extend(reads.keys().iter().copied());
    Some(keys)
}

fn definition_read_footprint(
    snapshot: &DocumentSnapshot,
    definition: &super::PartFeatureDefinition,
) -> Option<crate::feature::FeatureReadFootprint> {
    use super::PartFeatureDefinition as D;
    match definition {
        D::SketchPrism(d) => d.reads(snapshot).ok(),
        D::SketchLoft(d) => d.reads(snapshot).ok(),
        D::SketchRevolve(d) => d.reads(snapshot).ok(),
        D::SketchCoil(d) => d.reads(snapshot).ok(),
        D::SketchEmboss(d) => d.reads(snapshot).ok(),
        D::SketchRib(d) => d.reads(snapshot).ok(),
        D::SketchDecal(d) => d.reads(snapshot).ok(),
        D::SketchSweep(d) => d.reads(snapshot).ok(),
        other => Some(other.reads()),
    }
}
