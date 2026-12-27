// SPDX-License-Identifier: GPL-2.0-only
use crate::{
    document_sketch::{DocumentSketchRecipe, DocumentSketches},
    reservations::{
        SketchConstraintReservations, SketchDimensionNameReservations, SketchReservationMarks,
    },
};
use oblikovati_foundation::RecipeIdAllocator;
use oblikovati_parameters::ParameterCodec;
use oblikovati_storage::{PackageCodecError, RawDocumentPackage};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value;
use std::collections::BTreeMap;
mod reservations;
/// Validated sketch contents and permanent allocation owners for the document.
#[derive(Debug)]
pub struct RestoredDocumentSketches {
    pub sketches: DocumentSketches,
    pub sketch_ids: RecipeIdAllocator,
    pub entity_ids: RecipeIdAllocator,
    pub constraint_ids: SketchConstraintReservations,
    pub dimension_names: SketchDimensionNameReservations,
}
#[derive(Deserialize, Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
struct StoredSketchCollection {
    recipe: DocumentSketchRecipe,
    sketch_high_water: u64,
    entity_high_water: u64,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "restore_optional_constraint_marks"
    )]
    constraint_high_water: Option<BTreeMap<u64, u64>>,
    #[serde(
        default,
        skip_serializing_if = "Option::is_none",
        deserialize_with = "restore_optional_dimension_names"
    )]
    dimension_name_ordinals: Option<BTreeMap<u64, u64>>,
}
/// Restore schema-3 placed sketches and ID reservations; example: `SketchCodec::restore_sketches(raw)?`.
pub(crate) fn restore_sketches(
    package: &RawDocumentPackage,
) -> Result<RestoredDocumentSketches, PackageCodecError> {
    require_legacy_import(package)?;
    let Some(section) = package
        .root()
        .get("model")
        .and_then(|m| m.get("planarSketches"))
    else {
        return restore_collection(package, DocumentSketches::default(), 0, 0, None, None);
    };
    require_schema_3(package)?;
    let stored: StoredSketchCollection =
        serde_yaml_ng::from_value(section.clone()).map_err(sketch_codec_error)?;
    let sketches = DocumentSketches::from_recipe(&stored.recipe).map_err(sketch_codec_error)?;
    restore_stored_collection(package, sketches, &stored)
}

fn restore_stored_collection(
    package: &RawDocumentPackage,
    sketches: DocumentSketches,
    stored: &StoredSketchCollection,
) -> Result<RestoredDocumentSketches, PackageCodecError> {
    restore_collection(
        package,
        sketches,
        stored.sketch_high_water,
        stored.entity_high_water,
        stored.constraint_high_water.as_ref(),
        stored.dimension_name_ordinals.as_ref(),
    )
}

fn require_schema_3(package: &RawDocumentPackage) -> Result<(), PackageCodecError> {
    if package.manifest().schema_version != 3 {
        return Err(PackageCodecError(format!(
            "model.planarSketches in schema {}: expected document schema 3",
            package.manifest().schema_version
        )));
    }
    Ok(())
}

/// Capture sketches without dropping other model sections.
pub(crate) fn with_sketches(
    package: &RawDocumentPackage,
    sketches: &DocumentSketches,
    sketch_high_water: u64,
    entity_high_water: u64,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let marks = reservations::initial_sketch_marks(
        package,
        sketches,
        sketch_high_water,
        entity_high_water,
    )?;
    reservations::with_sketch_reservations(package, sketches, marks)
}

pub(crate) fn with_dimension_names(
    package: &RawDocumentPackage,
    names: &SketchDimensionNameReservations,
) -> Result<RawDocumentPackage, PackageCodecError> {
    reservations::with_dimension_names(package, names)
}

pub(crate) fn with_sketch_reservations(
    package: &RawDocumentPackage,
    sketches: &DocumentSketches,
    marks: SketchReservationMarks,
) -> Result<RawDocumentPackage, PackageCodecError> {
    reservations::with_sketch_reservations(package, sketches, marks)
}

fn capture_sketches(
    package: &RawDocumentPackage,
    stored: StoredSketchCollection,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let encoded = serde_yaml_ng::to_value(stored).map_err(sketch_codec_error)?;
    let candidate = with_model_section(package, "planarSketches", encoded);
    restore_sketches(&candidate)?;
    Ok(candidate)
}

fn with_model_section(
    package: &RawDocumentPackage,
    name: &str,
    contents: Value,
) -> RawDocumentPackage {
    let mut candidate = package.clone();
    let mut model = existing_model_mapping(package);
    model.insert(name.into(), contents);
    let root = candidate.root_mut();
    root.insert("model".into(), Value::Mapping(model));
    root.insert("schemaVersion".into(), 3u32.into());
    candidate.manifest_mut().schema_version = 3;
    candidate
}

fn existing_model_mapping(package: &RawDocumentPackage) -> serde_yaml_ng::Mapping {
    package
        .root()
        .get("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default()
}
fn restore_collection(
    package: &RawDocumentPackage,
    sketches: DocumentSketches,
    sketch_mark: u64,
    entity_mark: u64,
    constraint_marks: Option<&BTreeMap<u64, u64>>,
    dimension_names: Option<&BTreeMap<u64, u64>>,
) -> Result<RestoredDocumentSketches, PackageCodecError> {
    let (sketch_ids, entity_ids) = (
        restore_id_mark(sketch_mark, &sketches.sketch_ids())?,
        restore_id_mark(entity_mark, &sketches.entity_ids())?,
    );
    let constraint_ids = restore_constraint_marks(&sketches, sketch_mark, constraint_marks)?;
    let dimension_names =
        restore_dimension_names(package, &sketches, sketch_mark, dimension_names)?;
    Ok(RestoredDocumentSketches {
        sketches,
        sketch_ids,
        entity_ids,
        constraint_ids,
        dimension_names,
    })
}

fn restore_constraint_marks(
    sketches: &DocumentSketches,
    sketch_mark: u64,
    marks: Option<&BTreeMap<u64, u64>>,
) -> Result<SketchConstraintReservations, PackageCodecError> {
    SketchConstraintReservations::restore(sketches, sketch_mark, marks).map_err(sketch_codec_error)
}

fn restore_id_mark(mark: u64, ids: &[u64]) -> Result<RecipeIdAllocator, PackageCodecError> {
    RecipeIdAllocator::restore(Some(mark), ids).map_err(sketch_codec_error)
}
pub(super) fn require_monotonic_mark(
    kind: &str,
    supplied: u64,
    retained: u64,
) -> Result<(), PackageCodecError> {
    if supplied < retained {
        return Err(PackageCodecError(format!(
            "{kind} reservation mark {supplied}: expected at least retained mark {retained}"
        )));
    }
    Ok(())
}
fn require_legacy_import(package: &RawDocumentPackage) -> Result<(), PackageCodecError> {
    let Some(model) = package.root().get("model") else {
        return Ok(());
    };
    for name in ["sketches", "sketches3D"] {
        require_empty_legacy_sketch_section(model, name)?;
    }
    Ok(())
}

fn require_empty_legacy_sketch_section(
    model: &serde_yaml_ng::Value,
    name: &str,
) -> Result<(), PackageCodecError> {
    let Some(legacy) = model.get(name) else {
        return Ok(());
    };
    if legacy.is_null() || legacy.as_sequence().is_some_and(Vec::is_empty) {
        return Ok(());
    }
    // #4004: retaining unsupported raw geometry must not hide it from a live document.
    Err(PackageCodecError(format!(
        "legacy model.{name} {legacy:?}: expected explicit legacy sketch import before Rust sketch restore or replacement"
    )))
}
fn sketch_codec_error(error: impl std::fmt::Display) -> PackageCodecError {
    PackageCodecError(format!(
        "model.planarSketches: expected a valid placed recipe and reservation marks: {error}"
    ))
}
fn restore_optional_constraint_marks<'de, D: serde::Deserializer<'de>>(
    source: D,
) -> Result<Option<BTreeMap<u64, u64>>, D::Error> {
    restore_optional_marks(source, "constraintHighWater")
}
fn restore_optional_dimension_names<'de, D: serde::Deserializer<'de>>(
    source: D,
) -> Result<Option<BTreeMap<u64, u64>>, D::Error> {
    restore_optional_marks(source, "dimensionNameOrdinals")
}
fn restore_optional_marks<'de, D: serde::Deserializer<'de>>(
    source: D,
    field: &str,
) -> Result<Option<BTreeMap<u64, u64>>, D::Error> {
    let value = serde_yaml_ng::Value::deserialize(source)?;
    if !value.is_mapping() {
        return Err(serde::de::Error::custom(format!(
            "{field} {value:?}: expected a mapping of sketch IDs to permanent marks"
        )));
    }
    serde_yaml_ng::from_value(value)
        .map(Some)
        .map_err(serde::de::Error::custom)
}

fn restore_dimension_names(
    package: &RawDocumentPackage,
    sketches: &DocumentSketches,
    sketch_mark: u64,
    marks: Option<&BTreeMap<u64, u64>>,
) -> Result<SketchDimensionNameReservations, PackageCodecError> {
    let parameters = ParameterCodec::restore_document_parameters(package)?.parameters;
    SketchDimensionNameReservations::restore(sketches, &parameters, sketch_mark, marks)
        .map_err(sketch_codec_error)
}
