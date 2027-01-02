// SPDX-License-Identifier: GPL-2.0-only
//! Stage ordered legacy prism and face-plane definitions without mutating the source.
use super::{
    LegacyCapBindingVerifier, LegacyExtrusionCandidate, LegacyExtrusionFaceRole,
    LegacyPartCandidate, LegacySideLineageWitness, PackageCodecError,
    legacy_cap_stage_validate::{validate_base, validate_identities, validate_solved_sources},
};
use crate::{
    document_sketch::DocumentSketchId,
    feature::{AuthoredFeature, FeatureId},
    history::DocumentSnapshot,
    identity::DocumentGuid,
    sketch::SketchEntityId,
};
use std::collections::BTreeMap;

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
        self.append_all_staged(&mut staged, document, &order, identities, verifier)?;
        Ok(staged)
    }

    fn append_all_staged(
        &self,
        staged: &mut DocumentSnapshot,
        document: DocumentGuid,
        order: &[u64],
        identities: &BTreeMap<u64, LegacyStagedFeatureIdentity>,
        verifier: &dyn LegacyPartStageVerifier,
    ) -> Result<(), PackageCodecError> {
        for &seq in order {
            let id = &identities[&seq];
            self.append_staged(staged, document, seq, id, identities, verifier)?;
        }
        Ok(())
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
        let definition =
            self.migrate_plane_for_stage(snapshot, document, sequence, identities, verifier)?;
        let visible = self.recorded_face_visibility(sequence)?;
        let feature = AuthoredFeature::datum(identity.id, &identity.name, definition);
        snapshot.work_geometry.append(feature).map_err(failure)?;
        snapshot
            .work_geometry
            .set_datum_visible(identity.id, visible)
            .map_err(failure)
    }

    fn migrate_plane_for_stage(
        &self,
        snapshot: &DocumentSnapshot,
        document: DocumentGuid,
        sequence: u64,
        identities: &BTreeMap<u64, LegacyStagedFeatureIdentity>,
        verifier: &dyn LegacyPartStageVerifier,
    ) -> Result<crate::feature::work_plane::WorkPlaneDefinition, PackageCodecError> {
        let (role, feature) = self.resolve_plane_producer(sequence, identities)?;
        let target = snapshot.work_geometry.get(feature).map_err(failure)?;
        let adapter = PrefixVerifier {
            owner: verifier,
            snapshot,
            document,
            feature,
        };
        self.migrate_role_offset(role, sequence, document, target, &adapter)
    }

    fn migrate_role_offset(
        &self,
        role: LegacyExtrusionFaceRole,
        sequence: u64,
        document: DocumentGuid,
        target: &AuthoredFeature<crate::PartFeatureDefinition>,
        adapter: &PrefixVerifier<'_>,
    ) -> Result<crate::feature::work_plane::WorkPlaneDefinition, PackageCodecError> {
        if matches!(role, LegacyExtrusionFaceRole::Side(_)) {
            self.migrate_side_offset_for_stage(sequence, document, target, adapter)
        } else {
            self.migrate_cap_offset_for_stage(sequence, document, target, adapter)
        }
    }

    fn resolve_plane_producer(
        &self,
        sequence: u64,
        identities: &BTreeMap<u64, LegacyStagedFeatureIdentity>,
    ) -> Result<(LegacyExtrusionFaceRole, FeatureId), PackageCodecError> {
        let plane = self.find_face_offset(sequence)?;
        let producer = self.extrusion_face_producer(&plane.face_key)?;
        let seq = producer.creation_sequence;
        let target_id = identities
            .get(&seq)
            .ok_or_else(|| failure(format!("producer {seq}: expected an assigned identity")))?
            .id;
        Ok((producer.role, target_id))
    }

    fn find_face_offset(
        &self,
        sequence: u64,
    ) -> Result<&super::LegacyFaceOffsetCandidate, PackageCodecError> {
        self.face_offsets
            .iter()
            .find(|r| r.creation_sequence == sequence)
            .ok_or_else(|| {
                failure(format!(
                    "sequence {sequence}: expected an extrusion or face-offset plane"
                ))
            })
    }
}

fn append_staged_extrusion(
    snapshot: &mut DocumentSnapshot,
    sequence: u64,
    extrusion: &LegacyExtrusionCandidate,
    identity: &LegacyStagedFeatureIdentity,
    verifier: &dyn LegacyPartStageVerifier,
) -> Result<(), PackageCodecError> {
    validate_staged_extrusion(snapshot, sequence, extrusion, identity, verifier)?;
    let def = extrusion.definition.clone();
    let feature = AuthoredFeature::sketch_prism(identity.id, &identity.name, def, snapshot)
        .map_err(failure)?;
    snapshot
        .work_geometry
        .append(feature)
        .map(|_| ())
        .map_err(failure)
}

fn validate_staged_extrusion(
    snapshot: &DocumentSnapshot,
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
    verifier.qualify_sketch(snapshot, sketch).map_err(failure)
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
