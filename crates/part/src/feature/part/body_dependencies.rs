// SPDX-License-Identifier: GPL-2.0-only
//! Add ordered body-replacement dependencies to a transient replay program.
use super::{PartFeatureDefinition, PartFeatureProgramError};
use crate::feature::{
    FeatureId, FeatureReadFootprint, FeatureReadKey, FeatureSequence,
    surfacing_feature::SurfacingFeatureDefinition,
};
use std::collections::{BTreeMap, BTreeSet};

type NamedFeatures<'a> = BTreeMap<&'a str, (FeatureId, &'a PartFeatureDefinition)>;

pub(super) fn with_replacement_reads(
    mut sequence: FeatureSequence<PartFeatureDefinition>,
) -> Result<FeatureSequence<PartFeatureDefinition>, PartFeatureProgramError> {
    let updates = collect_replacement_updates(&sequence);
    for (id, definition, extended) in updates {
        sequence
            .replace(id, definition, extended)
            .map_err(PartFeatureProgramError::Sequence)?;
    }
    Ok(sequence)
}

fn collect_replacement_updates(
    sequence: &FeatureSequence<PartFeatureDefinition>,
) -> Vec<(FeatureId, PartFeatureDefinition, FeatureReadFootprint)> {
    let (mut owners, mut names, mut surfacing) =
        (BTreeMap::new(), BTreeMap::new(), BTreeSet::new());
    let mut updates = Vec::new();
    for feature in sequence.features() {
        let id = feature.id();
        let extended = replacement_footprint(feature.reads(), &owners);
        if extended != *feature.reads() {
            updates.push((id, feature.definition().clone(), extended));
        }
        if matches!(feature.definition(), PartFeatureDefinition::Surfacing(_)) {
            surfacing.insert(id);
        }
        track_replacement(&mut owners, &names, &surfacing, id, feature.definition());
        names.insert(feature.name(), (id, feature.definition()));
    }
    updates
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

enum ReplacementEffect {
    None,
    NewBody,
    Replace(FeatureId),
}

fn track_replacement(
    owners: &mut BTreeMap<FeatureId, FeatureId>,
    names: &NamedFeatures<'_>,
    surfacing_ids: &BTreeSet<FeatureId>,
    id: FeatureId,
    definition: &PartFeatureDefinition,
) {
    match definition {
        PartFeatureDefinition::SketchPrism(prism) => track_prism_replacement(owners, id, prism),
        PartFeatureDefinition::Surfacing(surface) => {
            track_surfacing_replacement(owners, names, id, surface);
        }
        PartFeatureDefinition::ZeroTransforms(zero) => track_zero_transforms(owners, id, zero),
        _ => track_effect(owners, id, replacement_effect(definition, surfacing_ids)),
    }
}

/// The bodies stay, but a later motion starts at their new zero position.
fn track_zero_transforms(
    owners: &mut BTreeMap<FeatureId, FeatureId>,
    id: FeatureId,
    zero: &crate::feature::zero_transforms::ZeroTransformsDefinition,
) {
    for (source, _) in zero.bodies() {
        reassign_owner(owners, source, id);
    }
}

fn track_effect(
    owners: &mut BTreeMap<FeatureId, FeatureId>,
    id: FeatureId,
    effect: ReplacementEffect,
) {
    match effect {
        ReplacementEffect::None => {}
        ReplacementEffect::NewBody => {
            owners.insert(id, id);
        }
        ReplacementEffect::Replace(source) => reassign_owner(owners, source, id),
    }
}

fn replacement_effect(
    definition: &PartFeatureDefinition,
    surfacing_ids: &BTreeSet<FeatureId>,
) -> ReplacementEffect {
    sketch_body_effect(definition)
        .or_else(|| modify_body_effect(definition))
        .or_else(|| surface_or_pattern_effect(definition, surfacing_ids))
        .unwrap_or(ReplacementEffect::None)
}

fn sketch_body_effect(definition: &PartFeatureDefinition) -> Option<ReplacementEffect> {
    use PartFeatureDefinition as D;
    use ReplacementEffect as E;
    let opt = |target: Option<FeatureId>| target.map_or(E::NewBody, E::Replace);
    Some(match definition {
        D::SketchLoft(_) => E::NewBody,
        D::SketchRevolve(r) => opt(r.boolean_target().map(|(_, _, s)| s)),
        D::SketchCoil(c) => opt(c.boolean_target().map(|(_, _, s)| s)),
        D::SketchSweep(s) => opt(s.boolean_target().map(|(_, _, src)| src)),
        D::SketchEmboss(e) => E::Replace(e.target_body().1),
        D::SketchRib(r) => E::Replace(r.target_body().1),
        D::SketchDecal(d) => E::Replace(d.target_body().1),
        _ => return None,
    })
}

fn modify_body_effect(definition: &PartFeatureDefinition) -> Option<ReplacementEffect> {
    dressup_body_effect(definition).or_else(|| edit_body_effect(definition))
}

fn dressup_body_effect(definition: &PartFeatureDefinition) -> Option<ReplacementEffect> {
    use PartFeatureDefinition as D;
    use ReplacementEffect::Replace as R;
    Some(match definition {
        D::Fillet(f) => R(f.body_source()),
        D::Chamfer(c) => R(c.body_source()),
        D::Hole(h) => R(h.body_source()),
        D::Slot(s) => R(s.body_source()),
        D::Combine(c) => R(c.base_source()),
        D::Draft(d) => R(d.body_source()),
        D::Thread(t) => R(t.body_source()),
        D::Shell(s) => R(s.body_source()),
        D::BendPart(b) => R(b.body_source()),
        D::MoveBody(m) => R(m.body_source()),
        _ => return None,
    })
}

fn edit_body_effect(definition: &PartFeatureDefinition) -> Option<ReplacementEffect> {
    use PartFeatureDefinition as D;
    use ReplacementEffect::Replace as R;
    Some(match definition {
        D::DirectEdit(d) => R(d.body_source()),
        D::DeleteFace(d) => R(d.body_source()),
        D::ReplaceFace(r) => R(r.body_source()),
        D::Split(s) => R(s.body_source()),
        D::Mark(m) => R(m.body_source()),
        D::Finish(f) => R(f.body_source()),
        D::IMate(i) => R(i.body_source()),
        D::RepairBodies(r) => R(r.body_source()),
        D::DeleteBody(d) => R(d.source()),
        _ => return None,
    })
}

fn surface_or_pattern_effect(
    definition: &PartFeatureDefinition,
    surfacing_ids: &BTreeSet<FeatureId>,
) -> Option<ReplacementEffect> {
    surface_body_effect(definition).or_else(|| pattern_body_effect(definition, surfacing_ids))
}

fn surface_body_effect(definition: &PartFeatureDefinition) -> Option<ReplacementEffect> {
    new_or_copy_surface_effect(definition).or_else(|| modify_surface_effect(definition))
}

fn new_or_copy_surface_effect(definition: &PartFeatureDefinition) -> Option<ReplacementEffect> {
    use PartFeatureDefinition as D;
    use ReplacementEffect as E;
    Some(match definition {
        D::CopyObject(c) if c.replaces_target_body() => {
            c.existing_target_source().map_or(E::NewBody, E::Replace)
        }
        D::CopyObject(_)
        | D::Stitch(_)
        | D::RuledSurface(_)
        | D::FitMeshFace(_)
        | D::Freeform(_)
        | D::NonParametricBase(_) => E::NewBody,
        _ => return None,
    })
}

fn modify_surface_effect(definition: &PartFeatureDefinition) -> Option<ReplacementEffect> {
    use PartFeatureDefinition as D;
    use ReplacementEffect as E;
    Some(match definition {
        D::ThickenOffset(t) if t.replaces_target_body() => E::Replace(t.body_source()),
        D::ThickenOffset(_) => E::NewBody,
        D::Sculpt(s) => s.target_solid_source().map_or(E::NewBody, E::Replace),
        D::SurfaceTrim(t) => E::Replace(t.body_source()),
        D::ExtendSurface(e) => E::Replace(e.body_source()),
        _ => return None,
    })
}

fn pattern_body_effect(
    definition: &PartFeatureDefinition,
    surfacing_ids: &BTreeSet<FeatureId>,
) -> Option<ReplacementEffect> {
    use PartFeatureDefinition as D;
    use ReplacementEffect::Replace as R;
    Some(match definition {
        D::Mirror(m) => mirror_replacement_effect(m, surfacing_ids),
        D::CircularPattern(p) => R(p.recipe().sources[0]),
        D::RectangularPattern(p) => R(p.recipe().sources[0]),
        D::SketchDrivenPattern(p) => R(p.recipe().sources[0]),
        _ => return None,
    })
}

fn mirror_replacement_effect(
    mirror: &crate::feature::mirror::MirrorDefinition,
    surfacing_ids: &BTreeSet<FeatureId>,
) -> ReplacementEffect {
    use crate::feature::mirror::MirrorMode;
    use ReplacementEffect as E;
    match mirror.mode() {
        MirrorMode::Features => mirror_features_effect(&mirror.recipe().sources, surfacing_ids),
        MirrorMode::Solid => mirror
            .replaces_target_body()
            .then(|| mirror.solid_body_source())
            .flatten()
            .map_or(E::NewBody, E::Replace),
    }
}

fn mirror_features_effect(
    sources: &[FeatureId],
    surfacing_ids: &BTreeSet<FeatureId>,
) -> ReplacementEffect {
    let all_surf = !sources.is_empty() && sources.iter().all(|id| surfacing_ids.contains(id));
    if all_surf {
        ReplacementEffect::NewBody
    } else {
        ReplacementEffect::Replace(sources[0])
    }
}

/// A surfacing feature can replace several bodies, and it can also make new ones.
fn track_surfacing_replacement(
    owners: &mut BTreeMap<FeatureId, FeatureId>,
    names: &NamedFeatures<'_>,
    id: FeatureId,
    surface: &SurfacingFeatureDefinition,
) {
    let sources = surface.replacements();
    let sources = sources.filter_map(|(_, source)| names.get(source.body_feature_name()?));
    let mut replaced = sources
        .filter(|(_, target)| surface.can_replace(target))
        .peekable();
    if replaced.peek().is_none() {
        owners.insert(id, id);
    }
    for (source, _) in replaced {
        reassign_owner(owners, *source, id);
    }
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
