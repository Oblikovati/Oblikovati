// SPDX-License-Identifier: GPL-2.0-only
//! Add ordered body-replacement dependencies to a transient replay program.
use super::{PartFeatureDefinition, PartFeatureProgramError};
use crate::feature::{FeatureId, FeatureReadFootprint, FeatureReadKey, FeatureSequence};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn with_replacement_reads(
    mut sequence: FeatureSequence<PartFeatureDefinition>,
) -> Result<FeatureSequence<PartFeatureDefinition>, PartFeatureProgramError> {
    let mut owners = BTreeMap::new();
    let mut names = BTreeMap::new();
    let mut surfacing_ids = BTreeSet::new();
    let mut updates = Vec::new();
    for feature in sequence.features() {
        let id = feature.id();
        let reads = feature.reads();
        let extended = replacement_footprint(reads, &owners);
        if extended != *reads {
            updates.push((id, feature.definition().clone(), extended));
        }
        if matches!(feature.definition(), PartFeatureDefinition::Surfacing(_)) {
            surfacing_ids.insert(id);
        }
        track_replacement(
            &mut owners,
            &names,
            &surfacing_ids,
            id,
            feature.definition(),
        );
        names.insert(feature.name(), id);
    }
    for (id, definition, extended) in updates {
        sequence
            .replace(id, definition, extended)
            .map_err(PartFeatureProgramError::Sequence)?;
    }
    Ok(sequence)
}

fn replacement_footprint(
    reads: &FeatureReadFootprint,
    owners: &BTreeMap<FeatureId, FeatureId>,
) -> FeatureReadFootprint {
    let has_replacement = reads.keys().iter().any(|key| {
        matches!(key, FeatureReadKey::Feature(source) if owners.get(source).is_some_and(|owner| owner != source))
    });
    if !has_replacement {
        return reads.clone();
    }
    let mut keys = reads.keys().clone();
    for key in reads.keys() {
        if let FeatureReadKey::Feature(source) = key
            && let Some(owner) = owners.get(source)
        {
            keys.insert(FeatureReadKey::Feature(*owner));
        }
    }
    FeatureReadFootprint::new(keys, reads.has_unattributed_reads())
}

fn track_replacement(
    owners: &mut BTreeMap<FeatureId, FeatureId>,
    names: &BTreeMap<&str, FeatureId>,
    surfacing_ids: &BTreeSet<FeatureId>,
    id: FeatureId,
    definition: &PartFeatureDefinition,
) {
    let source = match definition {
        PartFeatureDefinition::SketchPrism(prism) => {
            track_prism_replacement(owners, id, prism);
            return;
        }
        PartFeatureDefinition::SketchLoft(_) => {
            owners.insert(id, id);
            return;
        }
        PartFeatureDefinition::SketchRevolve(revolve) => match revolve.boolean_target() {
            Some((_, _, source)) => source,
            None => {
                owners.insert(id, id);
                return;
            }
        },
        PartFeatureDefinition::SketchCoil(coil) => match coil.boolean_target() {
            Some((_, _, source)) => source,
            None => {
                owners.insert(id, id);
                return;
            }
        },
        PartFeatureDefinition::SketchEmboss(emboss) => emboss.target_body().1,
        PartFeatureDefinition::SketchRib(rib) => rib.target_body().1,
        PartFeatureDefinition::SketchDecal(decal) => decal.target_body().1,
        PartFeatureDefinition::SketchSweep(sweep) => match sweep.boolean_target() {
            Some((_, _, source)) => source,
            None => {
                owners.insert(id, id);
                return;
            }
        },
        PartFeatureDefinition::Fillet(fillet) => fillet.body_source(),
        PartFeatureDefinition::Chamfer(chamfer) => chamfer.body_source(),
        PartFeatureDefinition::Hole(hole) => hole.body_source(),
        PartFeatureDefinition::Slot(slot) => slot.body_source(),
        PartFeatureDefinition::Combine(combine) => combine.base_source(),
        PartFeatureDefinition::CopyObject(copy) => {
            if copy.replaces_target_body()
                && let Some(target) = copy.existing_target_source()
            {
                target
            } else {
                owners.insert(id, id);
                return;
            }
        }
        PartFeatureDefinition::DirectEdit(direct) => direct.body_source(),
        PartFeatureDefinition::Draft(draft) => draft.body_source(),
        PartFeatureDefinition::Thread(thread) => thread.body_source(),
        PartFeatureDefinition::DeleteFace(delete_face) => delete_face.body_source(),
        PartFeatureDefinition::ReplaceFace(replace_face) => replace_face.body_source(),
        PartFeatureDefinition::ThickenOffset(thicken) => {
            if thicken.replaces_target_body() {
                thicken.body_source()
            } else {
                owners.insert(id, id);
                return;
            }
        }
        PartFeatureDefinition::Stitch(_) => {
            owners.insert(id, id);
            return;
        }
        PartFeatureDefinition::Sculpt(sculpt) => {
            if let Some(source) = sculpt.target_solid_source() {
                source
            } else {
                owners.insert(id, id);
                return;
            }
        }
        PartFeatureDefinition::Split(split) => split.body_source(),
        PartFeatureDefinition::SurfaceTrim(trim) => trim.body_source(),
        PartFeatureDefinition::Mark(mark) => mark.body_source(),
        PartFeatureDefinition::Finish(finish) => finish.body_source(),
        PartFeatureDefinition::IMate(imate) => imate.body_source(),
        PartFeatureDefinition::ExtendSurface(extend) => extend.body_source(),
        PartFeatureDefinition::RuledSurface(_)
        | PartFeatureDefinition::FitMeshFace(_)
        | PartFeatureDefinition::Freeform(_)
        | PartFeatureDefinition::NonParametricBase(_) => {
            owners.insert(id, id);
            return;
        }
        PartFeatureDefinition::Surfacing(def) => {
            if let Some(target_name) = def.in_place_target_feature_name()
                && let Some(&target_id) = names.get(target_name)
            {
                target_id
            } else {
                owners.insert(id, id);
                return;
            }
        }
        PartFeatureDefinition::RepairBodies(repair) => repair.body_source(),
        PartFeatureDefinition::Shell(shell) => shell.body_source(),
        PartFeatureDefinition::BendPart(bend) => bend.body_source(),
        PartFeatureDefinition::MoveBody(motion) => motion.body_source(),
        PartFeatureDefinition::Mirror(mirror) => match mirror.mode() {
            crate::feature::mirror::MirrorMode::Features => {
                if !mirror.recipe().sources.is_empty()
                    && mirror
                        .recipe()
                        .sources
                        .iter()
                        .all(|src| surfacing_ids.contains(src))
                {
                    owners.insert(id, id);
                    return;
                }
                mirror.recipe().sources[0]
            }
            crate::feature::mirror::MirrorMode::Solid => {
                if mirror.replaces_target_body()
                    && let Some(source) = mirror.solid_body_source()
                {
                    source
                } else {
                    owners.insert(id, id);
                    return;
                }
            }
        },
        PartFeatureDefinition::CircularPattern(pattern) => pattern.recipe().sources[0],
        PartFeatureDefinition::RectangularPattern(pattern) => pattern.recipe().sources[0],
        PartFeatureDefinition::SketchDrivenPattern(pattern) => pattern.recipe().sources[0],
        PartFeatureDefinition::DeleteBody(delete) => delete.source(),
        _ => return,
    };
    reassign_owner(owners, source, id);
}

fn track_prism_replacement(
    owners: &mut BTreeMap<FeatureId, FeatureId>,
    id: FeatureId,
    prism: &crate::feature::sketch_prism::SketchPrismDefinition,
) {
    if prism.is_auto_boolean() {
        for owner in owners.values_mut() {
            *owner = id;
        }
        owners.insert(id, id);
        return;
    }
    if prism.boolean_target().is_none() {
        owners.insert(id, id);
        return;
    }
    for target in prism.all_boolean_targets() {
        reassign_owner(owners, target.source(), id);
    }
}

fn reassign_owner(owners: &mut BTreeMap<FeatureId, FeatureId>, source: FeatureId, id: FeatureId) {
    let Some(previous) = owners.get(&source).copied() else {
        return;
    };
    for owner in owners.values_mut() {
        if *owner == previous {
            *owner = id;
        }
    }
    owners.insert(source, id);
    owners.insert(id, id);
}
