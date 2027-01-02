// SPDX-License-Identifier: GPL-2.0-only
//! Validation helpers for staging legacy part programs.

use super::{
    LegacyPartCandidate, LegacySketchCandidate, PackageCodecError,
    legacy_cap_stage::LegacyStagedFeatureIdentity,
};
use crate::{document_sketch::DocumentSketches, history::DocumentSnapshot};
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn validate_base(
    candidate: &LegacySketchCandidate,
    base: &DocumentSnapshot,
) -> Result<(), PackageCodecError> {
    let same = base
        .work_geometry
        .same_work_geometry_recipe(&Default::default())
        && base.sketches.same_recipe(&candidate.sketches)
        && base
            .parameters
            .same_recipe(&candidate.parameters.parameters);
    if !same {
        return Err(failure(
            "base snapshot: expected the source sketches and parameters with an empty feature program",
        ));
    }
    Ok(())
}

pub(super) fn validate_solved_sources(
    base: &DocumentSnapshot,
    solved: &DocumentSnapshot,
) -> Result<(), PackageCodecError> {
    let same = base.same_metadata_recipe(solved)
        && base.parameters.same_recipe(&solved.parameters)
        && base
            .work_geometry
            .same_work_geometry_recipe(&solved.work_geometry);
    if !same {
        return Err(failure(
            "solver output: expected unchanged document metadata, parameters and feature program",
        ));
    }
    validate_solved_sketches(&base.sketches, &solved.sketches)
}

fn validate_solved_sketches(
    base: &DocumentSketches,
    solved: &DocumentSketches,
) -> Result<(), PackageCodecError> {
    let restored = restore_solved_sketches(base, solved)?;
    if !base.same_recipe(&restored) {
        return Err(failure(
            "solver output: expected unchanged sketch sources apart from solved point positions",
        ));
    }
    Ok(())
}

fn restore_solved_sketches(
    base: &DocumentSketches,
    solved: &DocumentSketches,
) -> Result<DocumentSketches, PackageCodecError> {
    let before = base.recipe();
    let mut after = solved.recipe();
    DocumentSketches::from_recipe(&after).map_err(failure)?;
    if before.sketches.len() != after.sketches.len() {
        return Err(failure(
            "solver output: expected the original sketch identities",
        ));
    }
    for (orig, curr) in before.sketches.iter().zip(&mut after.sketches) {
        restore_sketch_points(orig.id, &orig.geometry.points, &mut curr.geometry.points)?;
    }
    DocumentSketches::from_recipe(&after).map_err(failure)
}

fn restore_sketch_points(
    id: crate::document_sketch::DocumentSketchId,
    orig: &[crate::sketch::SketchPoint2D],
    curr: &mut Vec<crate::sketch::SketchPoint2D>,
) -> Result<(), PackageCodecError> {
    let orig_ids = orig.iter().map(|p| p.id);
    if !orig_ids.eq(curr.iter().map(|p| p.id)) {
        return Err(failure(format!(
            "sketch {id:?}: expected unchanged point identities"
        )));
    }
    *curr = orig.to_vec();
    Ok(())
}

pub(super) fn validate_identities(
    candidate: &LegacyPartCandidate,
    identities: &BTreeMap<u64, LegacyStagedFeatureIdentity>,
) -> Result<Vec<u64>, PackageCodecError> {
    let sequences = collect_feature_sequences(candidate)?;
    if identities.keys().copied().collect::<BTreeSet<_>>() != sequences {
        return Err(failure(
            "feature assignments: expected exactly one entry for each source feature",
        ));
    }
    validate_target_ids(identities)?;
    validate_all_source_sequences(candidate, &sequences)?;
    validate_sketch_order(candidate)?;
    Ok(sequences.into_iter().collect())
}

fn collect_feature_sequences(
    candidate: &LegacyPartCandidate,
) -> Result<BTreeSet<u64>, PackageCodecError> {
    let mut sequences = BTreeSet::new();
    let iter = candidate
        .extrusions
        .iter()
        .map(|r| r.creation_sequence)
        .chain(candidate.face_offsets.iter().map(|r| r.creation_sequence));
    for seq in iter {
        if seq == 0 || !sequences.insert(seq) {
            return Err(failure(format!(
                "source sequence {seq}: expected one nonzero feature"
            )));
        }
    }
    Ok(sequences)
}

fn validate_target_ids(
    identities: &BTreeMap<u64, LegacyStagedFeatureIdentity>,
) -> Result<(), PackageCodecError> {
    let mut ids = BTreeSet::new();
    for (sequence, identity) in identities {
        if identity.id.0 == 0 || identity.name.is_empty() || !ids.insert(identity.id) {
            return Err(failure(format!(
                "feature assignment {sequence}: expected a unique nonzero ID and a nonempty name"
            )));
        }
    }
    Ok(())
}

fn validate_all_source_sequences(
    candidate: &LegacyPartCandidate,
    features: &BTreeSet<u64>,
) -> Result<(), PackageCodecError> {
    let sketches = collect_sketch_sequences(candidate, features)?;
    let live: BTreeSet<_> = candidate
        .sketches
        .sketches
        .sketches()
        .iter()
        .map(|s| s.id().0)
        .collect();
    if live != sketches {
        return Err(failure(
            "sketch sequences: expected one entry for each source sketch",
        ));
    }
    Ok(())
}

fn collect_sketch_sequences(
    candidate: &LegacyPartCandidate,
    features: &BTreeSet<u64>,
) -> Result<BTreeSet<u64>, PackageCodecError> {
    let mut sequences = features.clone();
    let mut sketches = BTreeSet::new();
    for (id, sequence) in &candidate.sketches.creation_sequences {
        if *sequence == 0 || !sequences.insert(*sequence) || !sketches.insert(id.0) {
            return Err(failure(format!(
                "sketch {id:?}, sequence {sequence}: expected unique nonzero source identities"
            )));
        }
    }
    Ok(sketches)
}

fn validate_sketch_order(candidate: &LegacyPartCandidate) -> Result<(), PackageCodecError> {
    for feature in &candidate.extrusions {
        let sketch = feature.definition.sketch();
        let seq = unique_sketch_sequence(candidate, sketch)?;
        if seq == 0 || seq >= feature.creation_sequence {
            return Err(failure(format!(
                "sketch {sketch:?} sequence {seq}: expected one earlier source sequence"
            )));
        }
    }
    Ok(())
}

fn unique_sketch_sequence(
    candidate: &LegacyPartCandidate,
    sketch: crate::document_sketch::DocumentSketchId,
) -> Result<u64, PackageCodecError> {
    let mut rows = candidate
        .sketches
        .creation_sequences
        .iter()
        .filter(|(id, _)| *id == sketch);
    let Some((_, seq)) = rows.next() else {
        return Err(failure(format!(
            "sketch {sketch:?}: expected one source sequence"
        )));
    };
    if rows.next().is_some() {
        let msg = format!("sketch {sketch:?} sequence {seq}: expected one earlier source sequence");
        return Err(failure(msg));
    }
    Ok(*seq)
}

fn failure(error: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError(format!(
        "legacy cap-offset migration: expected an authoritative staged program: {error}"
    ))
}
