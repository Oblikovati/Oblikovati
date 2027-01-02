// SPDX-License-Identifier: GPL-2.0-only
//! Preparation only: feature adoption, reference-key migration, and package migration remain separate.
mod cap_binding;
pub use cap_binding::LegacyCapBindingVerifier;
mod face_producer;
pub use face_producer::LegacyExtrusionFaceRole;
mod side_binding;
pub use side_binding::LegacySideLineageWitness;
mod source;
use super::{DocumentPackage, LegacyFaceOffsetCandidate, LegacySketchCandidate, PackageCodecError};
use crate::{
    document_sketch::DocumentSketchId,
    feature::{
        sketch_prism::{SketchPrismDefinition, SketchPrismSelection},
        work_geometry::DatumLength,
    },
    sketch::OwnedSketchGeometry,
};
use source::{LegacyExtrude, LegacyFeature};
use std::collections::{BTreeMap, BTreeSet};

/// Resolve a Go profile index to its exact authored boundaries, refusing ambiguity.
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub trait LegacyProfileResolver {
    /// Resolve the saved index using verified Go-compatible profile semantics.
    /// Example: `resolver.resolve(&candidate, sketch, 0)?`.
    fn resolve(
        &self,
        candidate: &LegacySketchCandidate,
        sketch: DocumentSketchId,
        index: usize,
    ) -> Result<SketchPrismSelection, String>;
}
/// One source feature and its validated native prism definition, without a new feature identity.
#[derive(Debug)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub struct LegacyExtrusionCandidate {
    pub name: String,
    pub creation_sequence: u64,
    pub suppressed: bool,
    pub definition: SketchPrismDefinition,
}
/// An isolated candidate; it is not a migrated or open document.
#[derive(Debug)]
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
pub struct LegacyPartCandidate {
    pub sketches: LegacySketchCandidate,
    pub extrusions: Vec<LegacyExtrusionCandidate>,
    pub face_offsets: Vec<LegacyFaceOffsetCandidate>,
    pub(super) face_visibility: BTreeMap<u64, bool>,
}
impl LegacyPartCandidate {
    pub(super) fn recorded_face_visibility(
        &self,
        sequence: u64,
    ) -> Result<bool, PackageCodecError> {
        self.face_visibility.get(&sequence).copied().ok_or_else(|| {
            failure(format!(
                "face offset {sequence}: expected recorded visibility"
            ))
        })
    }
    pub(super) fn require_visible_face_offset(
        &self,
        sequence: u64,
    ) -> Result<(), PackageCodecError> {
        if !self.recorded_face_visibility(sequence)? {
            return Err(failure(format!(
                "face offset {sequence} visible=false: expected a consumer that retains visibility"
            )));
        }
        Ok(())
    }
}
impl DocumentPackage {
    /// Prepare supported sketches and extrusions without adopting or modifying the package.
    /// Example: `let candidate = package.prepare_legacy_part_candidate(&resolver)?;`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn prepare_legacy_part_candidate(
        &self,
        resolver: &dyn LegacyProfileResolver,
    ) -> Result<LegacyPartCandidate, PackageCodecError> {
        require_supported_model(self.root().get("model"))?;
        let sketches = self.prepare_legacy_sketch_candidate()?;
        let rows = parse_legacy_feature_rows(self.root().get("model"))?;
        let (face_offsets, face_visibility) = self.prepare_face_offsets_with_visibility()?;
        validate_creation_sequences(&sketches, &rows, &face_offsets)?;
        let extrusions = prepare_extrusions(&sketches, rows, resolver)?;
        let candidate = LegacyPartCandidate {
            sketches,
            extrusions,
            face_offsets,
            face_visibility,
        };
        candidate.validate_face_producers()?;
        Ok(candidate)
    }
}

fn prepare_extrusions(
    sketches: &LegacySketchCandidate,
    rows: Vec<LegacyFeature>,
    resolver: &dyn LegacyProfileResolver,
) -> Result<Vec<LegacyExtrusionCandidate>, PackageCodecError> {
    rows.into_iter()
        .map(|row| prepare_extrusion(sketches, row, resolver))
        .collect()
}

fn parse_legacy_feature_rows(
    model: Option<&serde_yaml_ng::Value>,
) -> Result<Vec<LegacyFeature>, PackageCodecError> {
    match model.and_then(|m| m.get("features")) {
        None | Some(serde_yaml_ng::Value::Null) => Ok(Vec::new()),
        Some(value) => serde_yaml_ng::from_value(value.clone()).map_err(failure),
    }
}

fn validate_creation_sequences(
    sketches: &LegacySketchCandidate,
    extrusions: &[LegacyFeature],
    planes: &[LegacyFaceOffsetCandidate],
) -> Result<(), PackageCodecError> {
    let needs_order = !extrusions.is_empty() || !planes.is_empty();
    let sequences = sketches
        .creation_sequences
        .iter()
        .map(|(_, seq)| *seq)
        .chain(extrusions.iter().map(|row| row.seq))
        .chain(planes.iter().map(|row| row.creation_sequence));
    require_unique_sequences(sequences, needs_order)?;
    for extrusion in extrusions {
        require_prior_sketch(sketches, extrusion)?;
    }
    Ok(())
}

fn require_unique_sequences(
    sequences: impl Iterator<Item = u64>,
    needs_order: bool,
) -> Result<(), PackageCodecError> {
    let mut seen = BTreeSet::new();
    for sequence in sequences {
        if sequence == 0 && !needs_order {
            continue;
        }
        if sequence == 0 || !seen.insert(sequence) {
            return Err(failure(format!(
                "creation sequence {sequence}: expected a unique nonzero sequence across model records"
            )));
        }
    }
    Ok(())
}
fn require_prior_sketch(
    sketches: &LegacySketchCandidate,
    extrusion: &LegacyFeature,
) -> Result<(), PackageCodecError> {
    let index = extrusion.extrude.sketch;
    let (sketch, sequence) = sketches.creation_sequences.get(index).ok_or_else(|| {
        failure(format!(
            "sketch index {index}: expected an existing sketch sequence"
        ))
    })?;
    if *sequence >= extrusion.seq {
        return Err(failure(format!(
            "sketch {sketch:?} sequence {sequence}, extrusion {:?} sequence {}: expected the sketch to precede its extrusion",
            extrusion.name, extrusion.seq
        )));
    }
    Ok(())
}
fn require_supported_model(model: Option<&serde_yaml_ng::Value>) -> Result<(), PackageCodecError> {
    let Some(model) = model.filter(|m| !m.is_null()) else {
        return Ok(());
    };
    let fields = model
        .as_mapping()
        .ok_or_else(|| failure(format!("model {model:?}: expected a mapping")))?;
    let supported = |k: &serde_yaml_ng::Value| {
        matches!(
            k.as_str(),
            Some("units" | "parameters" | "sketches" | "features" | "workFeatures")
        )
    };
    if let Some(key) = fields.keys().find(|k| !supported(k)) {
        return Err(failure(format!(
            "model section {key:?}: expected a section supported by this candidate"
        )));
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
        "legacy model.features: expected a supported, lossless extrusion recipe: {error}"
    ))
}
fn prepare_extrusion(
    sketches: &LegacySketchCandidate,
    row: LegacyFeature,
    resolver: &dyn LegacyProfileResolver,
) -> Result<LegacyExtrusionCandidate, PackageCodecError> {
    if row.kind != "extrude" {
        return Err(failure(format!(
            "feature kind {:?}: expected extrude",
            row.kind
        )));
    }
    let definition = build_extrusion_definition(sketches, &row.extrude, resolver)?;
    Ok(LegacyExtrusionCandidate {
        name: row.name,
        creation_sequence: row.seq,
        suppressed: row.suppressed,
        definition,
    })
}

fn build_extrusion_definition(
    sketches: &LegacySketchCandidate,
    extrude: &LegacyExtrude,
    resolver: &dyn LegacyProfileResolver,
) -> Result<SketchPrismDefinition, PackageCodecError> {
    let index = profile_index(extrude)?;
    let displacement = distance(extrude)?;
    let sketch = legacy_sketch_id(sketches, extrude.sketch)?;
    let selection = resolver.resolve(sketches, sketch, index).map_err(failure)?;
    validate_boundary_ownership(sketches, sketch, &selection)?;
    let zero = DatumLength::Constant(0.0);
    SketchPrismDefinition::new(
        sketch,
        selection,
        [zero, zero, DatumLength::Constant(displacement)],
    )
    .map_err(failure)
}

fn legacy_sketch_id(
    sketches: &LegacySketchCandidate,
    index: usize,
) -> Result<DocumentSketchId, PackageCodecError> {
    sketches
        .sketches
        .sketches()
        .get(index)
        .map(|sketch| sketch.id())
        .ok_or_else(|| failure(format!("sketch index {index}: expected an existing sketch")))
}

fn validate_boundary_ownership(
    sketches: &LegacySketchCandidate,
    sketch: DocumentSketchId,
    selection: &SketchPrismSelection,
) -> Result<(), PackageCodecError> {
    let geometry = sketches.sketches.get(sketch).map_err(failure)?.geometry();
    let curves = selection
        .outer
        .iter()
        .chain(selection.holes.iter().flatten());
    for line in curves {
        require_line_entity(geometry, sketch, line.curve)?;
    }
    Ok(())
}

fn require_line_entity(
    geometry: &crate::sketch::Sketch2D,
    sketch: DocumentSketchId,
    entity_id: crate::sketch::SketchEntityId,
) -> Result<(), PackageCodecError> {
    let entity = geometry.read_index().entity(entity_id).map_err(failure)?;
    if !matches!(entity, OwnedSketchGeometry::Line(_)) {
        return Err(failure(format!(
            "profile entity {entity_id:?}: expected a line in sketch {sketch:?}"
        )));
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
fn profile_index(extrude: &LegacyExtrude) -> Result<usize, PackageCodecError> {
    match (extrude.profile, extrude.profiles.as_slice()) {
        (None, []) => Ok(0),
        (Some(index), []) => Ok(index),
        (None, [index]) => Ok(*index),
        (old, current) => Err(failure(format!(
            "profile selection {old:?} / {current:?}: expected one unambiguous profile index"
        ))),
    }
}
#[cfg_attr(
    not(test),
    expect(
        dead_code,
        reason = "#4308: the parity check decides the command that needs it"
    )
)]
fn distance(extrude: &LegacyExtrude) -> Result<f64, PackageCodecError> {
    if extrude.operation != "newBody"
        || !matches!(extrude.extent.as_str(), "" | "distance")
        || !matches!(extrude.direction.as_str(), "" | "positive")
    {
        return Err(failure(format!(
            "operation {:?}, extent {:?}, direction {:?}: expected newBody with positive distance",
            extrude.operation, extrude.extent, extrude.direction
        )));
    }
    if !extrude.distance.is_finite() || extrude.distance <= 0.0 {
        return Err(failure(format!(
            "distance {:?}: expected a finite positive distance",
            extrude.distance
        )));
    }
    Ok(extrude.distance)
}
