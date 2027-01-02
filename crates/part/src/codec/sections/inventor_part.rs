// SPDX-License-Identifier: GPL-2.0-only
//! Decode Autodesk Inventor part (`.ipt`) binaries into schema-3 packages via Corliss (#4092).

#[cfg(not(target_arch = "wasm32"))]
mod features;
#[cfg(not(target_arch = "wasm32"))]
mod sketches;

use super::{DocumentPackage, PackageCodecError};

#[cfg(not(target_arch = "wasm32"))]
type SketchNameMap = std::collections::BTreeMap<String, crate::document_sketch::DocumentSketchId>;

/// Resource key retaining original Inventor source bytes without loss.
pub const INVENTOR_SOURCE_RESOURCE: &str = "inventor/source";

/// Resource key recording unprojected Inventor segments, features, and entities.
pub const INVENTOR_UNSUPPORTED_RESOURCE: &str = "inventor/unsupported";

/// Decode an Inventor `.ipt` part binary into a validated schema-3 `DocumentPackage`.
/// Example: `let package = decode_inventor_part_package(&ipt_bytes)?;`.
#[cfg(not(target_arch = "wasm32"))]
pub fn decode_inventor_part_package(bytes: &[u8]) -> Result<DocumentPackage, PackageCodecError> {
    let document = open_inventor_part_document(bytes)?;
    let model = corliss::model::Model::load(&document)
        .map_err(|error| inventor_error(format!("Inventor part model: {error}")))?;
    let part = corliss::model::Part::new(&model)
        .map_err(|error| inventor_error(format!("Inventor part: {error}")))?;
    let mut state = InventorProjectionState::default();
    record_unprojected_segments(&document, &mut state.unsupported);
    state.project(bytes, &part)?;
    state.into_package(bytes)
}

#[cfg(not(target_arch = "wasm32"))]
fn open_inventor_part_document(bytes: &[u8]) -> Result<corliss::Document, PackageCodecError> {
    let document = corliss::Document::from_bytes(bytes)
        .map_err(|error| inventor_error(format!("Inventor compound file: {error}")))?;
    if document.kind() != Some(corliss::DocumentKind::Part) {
        return Err(inventor_error(format!(
            "Inventor document kind {:?}: expected a Part (.ipt) document",
            document.kind()
        )));
    }
    Ok(document)
}

#[cfg(not(target_arch = "wasm32"))]
#[derive(Default)]
struct InventorProjectionState {
    sketch_ids: crate::identity::RecipeIdAllocator,
    entity_ids: crate::identity::RecipeIdAllocator,
    feature_ids: crate::identity::RecipeIdAllocator,
    sketches: crate::document_sketch::DocumentSketches,
    program: crate::feature::FeatureSequence<crate::feature::work_plane::WorkPlaneDefinition>,
    unsupported: Vec<String>,
}

#[cfg(not(target_arch = "wasm32"))]
impl InventorProjectionState {
    fn project(
        &mut self,
        bytes: &[u8],
        part: &corliss::model::Part<'_>,
    ) -> Result<(), PackageCodecError> {
        let sketch_by_name = self.project_sketches(bytes, part)?;
        features::project_part_features(
            part,
            &self.sketches,
            &sketch_by_name,
            &mut self.program,
            &mut self.feature_ids,
            &mut self.unsupported,
        )
    }

    fn project_sketches(
        &mut self,
        bytes: &[u8],
        part: &corliss::model::Part<'_>,
    ) -> Result<SketchNameMap, PackageCodecError> {
        let by_name = self.project_planar_sketches(part)?;
        self.project_spatial_sketches(bytes)?;
        Ok(by_name)
    }

    fn project_planar_sketches(
        &mut self,
        part: &corliss::model::Part<'_>,
    ) -> Result<SketchNameMap, PackageCodecError> {
        sketches::project_planar_sketches(
            part,
            &mut self.sketches,
            &mut self.sketch_ids,
            &mut self.entity_ids,
            &mut self.unsupported,
        )
    }

    fn project_spatial_sketches(&mut self, bytes: &[u8]) -> Result<(), PackageCodecError> {
        let units = crate::units::UnitsOfMeasure::default();
        sketches::project_spatial_sketches(
            bytes,
            &units,
            &mut self.sketches,
            &mut self.sketch_ids,
            &mut self.entity_ids,
        )
    }

    fn into_package(self, raw_bytes: &[u8]) -> Result<DocumentPackage, PackageCodecError> {
        use super::{PackageResource, ResourceContents};
        let package = DocumentPackage::empty(oblikovati_api::types::DOCUMENT_PART, "")
            .with_sketches(
                &self.sketches,
                self.sketch_ids.high_water(),
                self.entity_ids.high_water(),
            )?
            .with_work_geometry(&self.program, self.feature_ids.high_water())?
            .with_resource(
                INVENTOR_SOURCE_RESOURCE,
                &PackageResource {
                    kind: "application/x-inventor-part".into(),
                    origin: "corliss".into(),
                    contents: ResourceContents::Binary(raw_bytes.to_vec()),
                },
            );
        Ok(attach_unsupported_report(package, &self.unsupported))
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn attach_unsupported_report(package: DocumentPackage, unsupported: &[String]) -> DocumentPackage {
    use super::{PackageResource, ResourceContents};
    package.with_resource(
        INVENTOR_UNSUPPORTED_RESOURCE,
        &PackageResource {
            kind: "text/plain".into(),
            origin: "corliss".into(),
            contents: ResourceContents::Utf8(unsupported.join("\n")),
        },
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

pub(crate) fn inventor_error(message: String) -> PackageCodecError {
    PackageCodecError::new(message)
}
