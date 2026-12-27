// SPDX-License-Identifier: GPL-2.0-only
//! Stage ordered legacy prism and face-plane definitions without mutating the source.
use super::{
    LegacyCapBindingVerifier, LegacyExtrusionCandidate, LegacyExtrusionFaceRole,
    LegacyPartCandidate, LegacySideLineageWitness, LegacySketchCandidate, PackageCodecError,
};
use crate::{
    document_sketch::DocumentSketchId,
    feature::{AuthoredFeature, FeatureId},
    history::DocumentSnapshot,
    identity::DocumentGuid,
    sketch::SketchEntityId,
};
use std::collections::{BTreeMap, BTreeSet};

/// Explicit target identity selected by the document's permanent allocator.
#[derive(Clone, Debug, Eq, PartialEq)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub struct LegacyStagedFeatureIdentity {
    pub id: FeatureId,
    pub name: String,
}

/// Solve staged sketches and verify named faces in the current prefix.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub trait LegacyPartStageVerifier {
    /// Solve current sketches without replacing authored input; example: `verifier.solve(&mut snapshot)?`.
    fn solve(&self, snapshot: &mut DocumentSnapshot) -> Result<(), String>;
    /// Qualify the current sketch's spatial and angular solve evidence; default is a named decline.
    /// Implementations own this trust boundary and must not infer bounds from raw residuals.
    /// Example: `verifier.qualify_sketch(snapshot, sketch)?` before creating a staged feature.
    fn qualify_sketch(
        &self,
        _snapshot: &DocumentSnapshot,
        sketch: DocumentSketchId,
    ) -> Result<(), String> {
        Err(format!(
            "sketch {sketch:?}: qualified spatial and angular solve evidence is unavailable (#3928)"
        ))
    }
    /// Certify a Go side ordinal against source-curve lineage; the default declines.
    /// Example: `verifier.source_side_curve(&key, 0, source)?`.
    fn source_side_curve(
        &self,
        _key: &[u8],
        ordinal: u64,
        _source: &LegacyExtrusionCandidate,
    ) -> Result<SketchEntityId, String> {
        Err(format!(
            "Go side ordinal {ordinal}: source-curve lineage is unavailable"
        ))
    }
    /// Verify one named side against the current body; the default declines.
    /// Example: `verifier.verify_side(snapshot, document, feature, &key, curve)?`.
    fn verify_side(
        &self,
        _snapshot: &DocumentSnapshot,
        _document: DocumentGuid,
        feature: FeatureId,
        _key: &[u8],
        curve: SketchEntityId,
    ) -> Result<(), String> {
        Err(format!(
            "feature {feature:?}, curve {curve:?}: current side verification is unavailable"
        ))
    }
    /// Verify an exact cap against the current prefix; example: `verifier.verify(snapshot, doc, id, key, role)?`.
    fn verify(
        &self,
        snapshot: &DocumentSnapshot,
        document: DocumentGuid,
        feature: FeatureId,
        key: &[u8],
        role: LegacyExtrusionFaceRole,
    ) -> Result<(), String>;
}

/// Compatibility name for the shared staged-part verifier.
pub use LegacyPartStageVerifier as LegacyCapStageVerifier;

struct PrefixVerifier<'a> {
    owner: &'a dyn LegacyPartStageVerifier,
    snapshot: &'a DocumentSnapshot,
    document: DocumentGuid,
    feature: FeatureId,
}
impl LegacyCapBindingVerifier for PrefixVerifier<'_> {
    fn verify(&self, key: &[u8], role: LegacyExtrusionFaceRole) -> Result<(), String> {
        self.owner
            .verify(self.snapshot, self.document, self.feature, key, role)
    }
}

impl LegacySideLineageWitness for PrefixVerifier<'_> {
    fn source_curve(
        &self,
        key: &[u8],
        ordinal: u64,
        source: &LegacyExtrusionCandidate,
    ) -> Result<SketchEntityId, String> {
        self.owner.source_side_curve(key, ordinal, source)
    }
    fn verify_target(&self, key: &[u8], curve: SketchEntityId) -> Result<(), String> {
        self.owner
            .verify_side(self.snapshot, self.document, self.feature, key, curve)
    }
}

impl LegacyPartCandidate {
    /// Compatibility alias for `stage_part_program`.
    /// Example: `candidate.stage_cap_program(&base, document, &identities, verifier)?`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn stage_cap_program(
        &self,
        base: &DocumentSnapshot,
        document: DocumentGuid,
        identities: &BTreeMap<u64, LegacyStagedFeatureIdentity>,
        verifier: &dyn LegacyPartStageVerifier,
    ) -> Result<DocumentSnapshot, PackageCodecError> {
        self.stage_part_program(base, document, identities, verifier)
    }

    /// Build an isolated ordered program with qualified sketches and verified face bindings.
    /// Example: `candidate.stage_part_program(&base, document, &identities, verifier)?`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn stage_part_program(
        &self,
        base: &DocumentSnapshot,
        document: DocumentGuid,
        identities: &BTreeMap<u64, LegacyStagedFeatureIdentity>,
        verifier: &dyn LegacyPartStageVerifier,
    ) -> Result<DocumentSnapshot, PackageCodecError> {
        validate_base(&self.sketches, base)?;
        let order = validate_identities(self, identities)?;
        let mut staged = base.clone();
        verifier.solve(&mut staged).map_err(failure)?;
        validate_solved_sources(base, &staged)?;
        for seq in order {
            self.append_staged(
                &mut staged,
                document,
                seq,
                &identities[&seq],
                identities,
                verifier,
            )?;
        }
        Ok(staged)
    }

    fn append_staged(
        &self,
        snapshot: &mut DocumentSnapshot,
        document: DocumentGuid,
        sequence: u64,
        identity: &LegacyStagedFeatureIdentity,
        identities: &BTreeMap<u64, LegacyStagedFeatureIdentity>,
        verifier: &dyn LegacyPartStageVerifier,
    ) -> Result<(), PackageCodecError> {
        if let Some(ext) = self
            .extrusions
            .iter()
            .find(|r| r.creation_sequence == sequence)
        {
            return append_staged_extrusion(snapshot, sequence, ext, identity, verifier);
        }
        self.append_plane(snapshot, document, sequence, identity, identities, verifier)
    }

    fn append_plane(
        &self,
        snapshot: &mut DocumentSnapshot,
        document: DocumentGuid,
        sequence: u64,
        identity: &LegacyStagedFeatureIdentity,
        identities: &BTreeMap<u64, LegacyStagedFeatureIdentity>,
        verifier: &dyn LegacyPartStageVerifier,
    ) -> Result<(), PackageCodecError> {
        let (role, target_id) = self.resolve_plane_producer(sequence, identities)?;
        let target = snapshot.work_geometry.get(target_id).map_err(failure)?;
        let adapter = PrefixVerifier {
            owner: verifier,
            snapshot,
            document,
            feature: target_id,
        };
        let definition = match role {
            LegacyExtrusionFaceRole::Side(_) => {
                self.migrate_side_offset_for_stage(sequence, document, target, &adapter)?
            }
            _ => self.migrate_cap_offset_for_stage(sequence, document, target, &adapter)?,
        };
        let visible = self.recorded_face_visibility(sequence)?;
        snapshot
            .work_geometry
            .append(AuthoredFeature::datum(
                identity.id,
                &identity.name,
                definition,
            ))
            .map_err(failure)?;
        snapshot
            .work_geometry
            .set_datum_visible(identity.id, visible)
            .map_err(failure)
    }

    fn resolve_plane_producer(
        &self,
        sequence: u64,
        identities: &BTreeMap<u64, LegacyStagedFeatureIdentity>,
    ) -> Result<(LegacyExtrusionFaceRole, FeatureId), PackageCodecError> {
        let plane = self
            .face_offsets
            .iter()
            .find(|r| r.creation_sequence == sequence)
            .ok_or_else(|| {
                failure(format!(
                    "sequence {sequence}: expected an extrusion or face-offset plane"
                ))
            })?;
        let producer = self.extrusion_face_producer(&plane.face_key)?;
        let target_id = identities
            .get(&producer.creation_sequence)
            .ok_or_else(|| {
                failure(format!(
                    "producer {}: expected an assigned identity",
                    producer.creation_sequence
                ))
            })?
            .id;
        Ok((producer.role, target_id))
    }
}

fn append_staged_extrusion(
    snapshot: &mut DocumentSnapshot,
    sequence: u64,
    extrusion: &LegacyExtrusionCandidate,
    identity: &LegacyStagedFeatureIdentity,
    verifier: &dyn LegacyPartStageVerifier,
) -> Result<(), PackageCodecError> {
    if identity.name != extrusion.name || extrusion.suppressed {
        return Err(failure(format!(
            "extrusion {sequence}: expected original name and an unsuppressed source"
        )));
    }
    let sketch = extrusion.definition.sketch();
    snapshot.require_resolved_sketch(sketch).map_err(failure)?;
    verifier.qualify_sketch(snapshot, sketch).map_err(failure)?;
    let feature = AuthoredFeature::sketch_prism(
        identity.id,
        &identity.name,
        extrusion.definition.clone(),
        snapshot,
    )
    .map_err(failure)?;
    snapshot
        .work_geometry
        .append(feature)
        .map(|_| ())
        .map_err(failure)
}

fn validate_base(
    candidate: &LegacySketchCandidate,
    base: &DocumentSnapshot,
) -> Result<(), PackageCodecError> {
    if !base
        .work_geometry
        .same_work_geometry_recipe(&Default::default())
        || !base.sketches.same_recipe(&candidate.sketches)
        || !base
            .parameters
            .same_recipe(&candidate.parameters.parameters)
    {
        return Err(failure(
            "base snapshot: expected the source sketches and parameters with an empty feature program",
        ));
    }
    Ok(())
}

fn validate_solved_sources(
    base: &DocumentSnapshot,
    solved: &DocumentSnapshot,
) -> Result<(), PackageCodecError> {
    if !base.same_metadata_recipe(solved)
        || !base.parameters.same_recipe(&solved.parameters)
        || !base
            .work_geometry
            .same_work_geometry_recipe(&solved.work_geometry)
    {
        return Err(failure(
            "solver output: expected unchanged document metadata, parameters and feature program",
        ));
    }
    validate_solved_sketches(&base.sketches, &solved.sketches)
}

fn validate_solved_sketches(
    base: &crate::document_sketch::DocumentSketches,
    solved: &crate::document_sketch::DocumentSketches,
) -> Result<(), PackageCodecError> {
    let before = base.recipe();
    let mut after = solved.recipe();
    crate::document_sketch::DocumentSketches::from_recipe(&after).map_err(failure)?;
    if before.sketches.len() != after.sketches.len() {
        return Err(failure(
            "solver output: expected the original sketch identities",
        ));
    }
    for (original, current) in before.sketches.iter().zip(&mut after.sketches) {
        let same = original.geometry.points.len() == current.geometry.points.len()
            && original
                .geometry
                .points
                .iter()
                .zip(&current.geometry.points)
                .all(|(a, b)| a.id == b.id);
        if !same {
            return Err(failure(format!(
                "sketch {:?}: expected unchanged point identities",
                original.id
            )));
        }
        current.geometry.points = original.geometry.points.clone();
    }
    let restored =
        crate::document_sketch::DocumentSketches::from_recipe(&after).map_err(failure)?;
    if !base.same_recipe(&restored) {
        return Err(failure(
            "solver output: expected unchanged sketch sources apart from solved point positions",
        ));
    }
    Ok(())
}

fn validate_identities(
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
    let mut sequences = features.clone();
    let mut sketches = BTreeSet::new();
    for (id, sequence) in &candidate.sketches.creation_sequences {
        if *sequence == 0 || !sequences.insert(*sequence) || !sketches.insert(id.0) {
            return Err(failure(format!(
                "sketch {id:?}, sequence {sequence}: expected unique nonzero source identities"
            )));
        }
    }
    let live: BTreeSet<_> = candidate
        .sketches
        .sketches
        .sketches()
        .iter()
        .map(|sketch| sketch.id().0)
        .collect();
    if live != sketches {
        return Err(failure(
            "sketch sequences: expected one entry for each source sketch",
        ));
    }
    Ok(())
}

fn validate_sketch_order(candidate: &LegacyPartCandidate) -> Result<(), PackageCodecError> {
    for feature in &candidate.extrusions {
        let sketch = feature.definition.sketch();
        let mut rows = candidate
            .sketches
            .creation_sequences
            .iter()
            .filter(|(id, _)| *id == sketch);
        let Some((_, sequence)) = rows.next() else {
            return Err(failure(format!(
                "sketch {sketch:?}: expected one source sequence"
            )));
        };
        if *sequence == 0 || *sequence >= feature.creation_sequence || rows.next().is_some() {
            return Err(failure(format!(
                "sketch {sketch:?} sequence {sequence}: expected one earlier source sequence"
            )));
        }
    }
    Ok(())
}

#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
fn failure(error: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError(format!(
        "legacy staged program: expected a complete verified source conversion: {error}"
    ))
}
