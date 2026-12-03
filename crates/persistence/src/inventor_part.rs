// SPDX-License-Identifier: GPL-2.0-only
//! Decode Autodesk Inventor part (`.ipt`) binaries into schema-3 packages via Corliss (#4092).

#[cfg(not(target_arch = "wasm32"))]
mod features;
#[cfg(not(target_arch = "wasm32"))]
mod sketches;

use crate::package::{DocumentPackage, PackageCodecError};

/// OLE2 Compound File Binary Format signature used by Autodesk Inventor documents.
pub(crate) const OLE_COMPOUND_FILE_MAGIC: &[u8; 8] = b"\xD0\xCF\x11\xE0\xA1\xB1\x1A\xE1";

/// Resource key retaining original Inventor source bytes without loss.
pub const INVENTOR_SOURCE_RESOURCE: &str = "inventor/source";

/// Resource key recording unprojected Inventor segments, features, and entities.
pub const INVENTOR_UNSUPPORTED_RESOURCE: &str = "inventor/unsupported";

/// Decode an Inventor `.ipt` part binary into a validated schema-3 `DocumentPackage`.
/// Example: `let package = decode_inventor_part_package(&ipt_bytes)?;`.
#[cfg(not(target_arch = "wasm32"))]
pub fn decode_inventor_part_package(bytes: &[u8]) -> Result<DocumentPackage, PackageCodecError> {
    use corliss::{
        Document, DocumentKind,
        model::{Model, Part},
    };
    use oblikovati_api::types::DOCUMENT_PART;
    use oblikovati_model::{
        document_sketch::DocumentSketches, feature::FeatureSequence, identity::RecipeIdAllocator,
        units::UnitsOfMeasure,
    };

    let document = Document::from_bytes(bytes)
        .map_err(|error| inventor_error(format!("Inventor compound file: {error}")))?;
    if document.kind() != Some(DocumentKind::Part) {
        return Err(inventor_error(format!(
            "Inventor document kind {:?}: expected a Part (.ipt) document",
            document.kind()
        )));
    }
    let model = Model::load(&document)
        .map_err(|error| inventor_error(format!("Inventor part model: {error}")))?;
    let part =
        Part::new(&model).map_err(|error| inventor_error(format!("Inventor part: {error}")))?;

    let units = UnitsOfMeasure::default();
    let mut sketch_ids = RecipeIdAllocator::default();
    let mut entity_ids = RecipeIdAllocator::default();
    let mut feature_ids = RecipeIdAllocator::default();
    let mut doc_sketches = DocumentSketches::default();
    let mut unsupported = Vec::<String>::new();

    record_unprojected_segments(&document, &mut unsupported);
    let sketch_by_name = sketches::project_planar_sketches(
        &part,
        &mut doc_sketches,
        &mut sketch_ids,
        &mut entity_ids,
        &mut unsupported,
    )?;
    sketches::project_spatial_sketches(
        bytes,
        &units,
        &mut doc_sketches,
        &mut sketch_ids,
        &mut entity_ids,
    )?;

    let mut program = FeatureSequence::default();
    features::project_part_features(
        &part,
        &doc_sketches,
        &sketch_by_name,
        &mut program,
        &mut feature_ids,
        &mut unsupported,
    )?;

    assemble_package(
        bytes,
        DOCUMENT_PART,
        &doc_sketches,
        &sketch_ids,
        &entity_ids,
        &program,
        &feature_ids,
        &unsupported,
    )
}

/// Decode an Inventor `.ipt` part binary into a validated schema-3 `DocumentPackage`.
/// Example: `let package = decode_inventor_part_package(&ipt_bytes)?;`.
#[cfg(target_arch = "wasm32")]
pub fn decode_inventor_part_package(_bytes: &[u8]) -> Result<DocumentPackage, PackageCodecError> {
    Err(inventor_error(
        "Inventor document import: unsupported on wasm32 until upstream corliss adopts web-time"
            .into(),
    ))
}

#[cfg(not(target_arch = "wasm32"))]
fn record_unprojected_segments(document: &corliss::Document, unsupported: &mut Vec<String>) {
    let Ok(segments) = document.segments() else {
        return;
    };
    for segment in segments {
        if segment.name != "PmDCSegment" {
            unsupported.push(format!("segment: {}", segment.name));
        }
    }
}

#[cfg(not(target_arch = "wasm32"))]
#[allow(clippy::too_many_arguments)]
fn assemble_package(
    raw_bytes: &[u8],
    kind: oblikovati_api::types::DocumentType,
    sketches: &oblikovati_model::document_sketch::DocumentSketches,
    sketch_ids: &oblikovati_model::identity::RecipeIdAllocator,
    entity_ids: &oblikovati_model::identity::RecipeIdAllocator,
    program: &oblikovati_model::feature::FeatureSequence<
        oblikovati_model::feature::work_plane::WorkPlaneDefinition,
    >,
    feature_ids: &oblikovati_model::identity::RecipeIdAllocator,
    unsupported: &[String],
) -> Result<DocumentPackage, PackageCodecError> {
    use crate::package::{PackageResource, ResourceContents};

    let package = DocumentPackage::empty(kind, "")
        .with_sketches(sketches, sketch_ids.high_water(), entity_ids.high_water())?
        .with_work_geometry(program, feature_ids.high_water())?
        .with_resource(
            INVENTOR_SOURCE_RESOURCE,
            &PackageResource {
                kind: "application/x-inventor-part".into(),
                origin: "corliss".into(),
                contents: ResourceContents::Binary(raw_bytes.to_vec()),
            },
        );
    let report = unsupported.join("\n");
    Ok(package.with_resource(
        INVENTOR_UNSUPPORTED_RESOURCE,
        &PackageResource {
            kind: "text/plain".into(),
            origin: "corliss".into(),
            contents: ResourceContents::Utf8(report),
        },
    ))
}

pub(crate) fn inventor_error(message: String) -> PackageCodecError {
    PackageCodecError::new(message)
}
