// SPDX-License-Identifier: GPL-2.0-only

use serde_yaml_ng::{Mapping, Value};
use std::collections::BTreeMap;

mod assembly_support;
mod attachments;
pub use attachments::format_attachment_time;
mod assembly_view_snapshot;
mod attributes;
pub use assembly_view_snapshot::{AssemblySourceRecord, SavedAssemblyTriangle, SavedAssemblyView};
mod binary_text;
mod copy_metadata;
mod drawing;
mod drawing_view_snapshot;
pub use drawing_view_snapshot::{SavedDrawingLine, SavedDrawingView, SavedDrawingViews};
mod empty;
mod interests;
mod ipart_factory;
mod legacy_cap_stage;
pub use legacy_cap_stage::{
    LegacyCapStageVerifier, LegacyPartStageVerifier, LegacySketchCandidateExt,
    LegacyStagedFeatureIdentity,
};
mod legacy_face_offset;
pub use legacy_face_offset::LegacyFaceOffsetCandidate;
mod legacy_part;
pub use legacy_part::{
    LegacyCapBindingVerifier, LegacyExtrusionCandidate, LegacyExtrusionFaceProducer,
    LegacyExtrusionFaceRole, LegacyPartCandidate, LegacyProfileResolver, LegacySideLineageWitness,
};
mod legacy_sketch;
pub use legacy_sketch::LegacySketchCandidate;
mod model_states;
mod named_views;
mod origin_visibility;
mod parameters;
mod part_design_views;
mod properties;
mod resource_edit;
mod resource_import;
pub use resource_import::ResourceImportError;
mod resource_read;
pub use resource_read::{ApplicationResources, ResourceReadError};
mod resources;
mod units;
pub use parameters::RestoredParameters;
mod save;
mod sketches;
mod work_planes;
pub use work_planes::{RestoredWorkGeometry, RestoredWorkGeometry as RestoredWorkPlanes};
mod shape_generator;
mod sketch_settings;
mod snapshot;
pub use sketches::RestoredDocumentSketches;
pub use snapshot::{ParameterPackageTarget, SnapshotPackageError};
mod validation;
pub(crate) mod yaml_write_guard;
pub use oblikovati_model::resource::{DocumentResource as PackageResource, ResourceContents};
pub use oblikovati_storage::{
    PackageCodecError, PackageManifest, RawDocumentPackage, SavedDocumentCamera,
    is_ole_compound_file,
};
pub use save::{PackageSaveError, PackageSaveTarget};

/// A versioned YAML package wrapping schema-agnostic [`RawDocumentPackage`] plus decoded resources.
/// Reading an envelope does not authorize executing or editing its recipe.
#[derive(Clone, Debug, PartialEq)]
pub struct DocumentPackage {
    raw: RawDocumentPackage,
    resources: BTreeMap<String, PackageResource>,
}

impl DocumentPackage {
    /// Decode exactly one supported YAML mapping without dropping known sections.
    ///
    /// ```
    /// use oblikovati_persistence::package::DocumentPackage;
    /// let package = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\n")?;
    /// assert_eq!(package.manifest().document_type, 1);
    /// # Ok::<(), oblikovati_persistence::package::PackageCodecError>(())
    /// ```
    pub fn decode(encoded: &[u8]) -> Result<Self, PackageCodecError> {
        if is_ole_compound_file(encoded) {
            return crate::inventor_part::decode_inventor_part_package(encoded);
        }
        let raw = RawDocumentPackage::decode(encoded)?;
        validation::validate_root(raw.root())?;
        let resources = resources::decode_resources(raw.root())?;
        Ok(Self { raw, resources })
    }

    /// Encode retained section values as native YAML, without interpreting geometry.
    ///
    /// ```
    /// use oblikovati_persistence::package::DocumentPackage;
    /// let package = DocumentPackage::decode(b"schemaVersion: 2\ndocumentType: 1\n")?;
    /// assert_eq!(DocumentPackage::decode(&package.encode()?)?, package);
    /// # Ok::<(), oblikovati_persistence::package::PackageCodecError>(())
    /// ```
    pub fn encode(&self) -> Result<Vec<u8>, PackageCodecError> {
        self.raw.encode()
    }

    /// Borrow the underlying schema-agnostic [`RawDocumentPackage`] container.
    pub fn raw(&self) -> &RawDocumentPackage {
        &self.raw
    }

    /// Replace the underlying [`RawDocumentPackage`] while preserving decoded resources.
    ///
    /// # Example
    /// ```
    /// use oblikovati_api::types::DOCUMENT_PART;
    /// use oblikovati_persistence::package::DocumentPackage;
    /// let pkg = DocumentPackage::empty(DOCUMENT_PART, "Part1");
    /// assert_eq!(pkg.with_raw(pkg.raw().clone()), pkg);
    /// ```
    pub fn with_raw(&self, raw: RawDocumentPackage) -> Self {
        Self {
            raw,
            resources: self.resources.clone(),
        }
    }

    /// Inspect metadata without bypassing package validation.
    /// Example: `let name = &package.manifest().display_name;`.
    pub fn manifest(&self) -> &PackageManifest {
        self.raw.manifest()
    }

    /// Read decoded add-in data without changing the preserved file representation.
    /// Example: `let payload = package.streams().get("addin/state");`.
    pub fn streams(&self) -> &BTreeMap<String, Vec<u8>> {
        self.raw.streams()
    }

    /// Store owned bytes in one named stream, retaining every unrelated section.
    /// Example: `let updated = package.with_stream("addin/state", &[1, 2]);`.
    pub fn with_stream(&self, name: &str, bytes: &[u8]) -> Self {
        Self {
            raw: self.raw.with_stream(name, bytes),
            resources: self.resources.clone(),
        }
    }

    /// Remove one stream; an absent name leaves the package representation unchanged.
    /// Example: `let updated = package.without_stream("addin/obsolete");`.
    pub fn without_stream(&self, name: &str) -> Self {
        Self {
            raw: self.raw.without_stream(name),
            resources: self.resources.clone(),
        }
    }

    /// Drop only regenerable `cache/` streams and report uncompressed bytes reclaimed.
    /// Example: `let (compacted, reclaimed) = package.without_caches()?;`.
    pub fn without_caches(&self) -> Result<(Self, usize), PackageCodecError> {
        let (raw, reclaimed) = self.raw.without_caches()?;
        Ok((
            Self {
                raw,
                resources: self.resources.clone(),
            },
            reclaimed,
        ))
    }

    /// Inspect imported resources with encoding already classified and validated.
    /// Example: `let mesh = package.resources().get("mesh");`.
    pub fn resources(&self) -> &BTreeMap<String, PackageResource> {
        &self.resources
    }

    /// Extract a section for its domain decoder, retaining its native YAML shape.
    /// Example: `let recipe = package.section_yaml("model")?;`.
    pub fn section_yaml(&self, name: &str) -> Result<Option<Vec<u8>>, PackageCodecError> {
        self.raw.section_yaml(name)
    }

    pub(crate) fn to_part_package(&self) -> oblikovati_part::legacy::codec::PartPackage {
        oblikovati_part::legacy::codec::PartPackage::from_raw_with_resources(
            self.raw.clone(),
            self.resources.clone(),
        )
    }

    pub(crate) fn from_part_package(pkg: oblikovati_part::legacy::codec::PartPackage) -> Self {
        Self {
            raw: pkg.raw,
            resources: pkg.resources,
        }
    }

    pub(super) fn root(&self) -> &Mapping {
        self.raw.root()
    }

    pub(super) fn root_mut(&mut self) -> &mut Mapping {
        self.raw.root_mut()
    }

    pub(super) fn manifest_mut(&mut self) -> &mut PackageManifest {
        self.raw.manifest_mut()
    }

    #[cfg(test)]
    pub(super) fn empty_container() -> Self {
        Self {
            raw: RawDocumentPackage::empty_container(),
            resources: BTreeMap::new(),
        }
    }
}

fn codec_error(error: serde_yaml_ng::Error) -> PackageCodecError {
    PackageCodecError(format!(
        "YAML input: expected one valid schema-2 mapping: {error}"
    ))
}

pub(crate) mod assets;

mod body_display;

mod body_names;
mod design_views;
mod export_objects;
pub use design_views::{design_view_names_of_file, property_rows_of_file};
mod preview_picture;
pub use preview_picture::{SavedPicture, preview_picture_of_file};
