// SPDX-License-Identifier: GPL-2.0-only
//! Real migrated `.opd` / `.obk` / `.ipt` Part package section codecs operating on `RawDocumentPackage`.

pub mod body_display;
pub mod body_names;
pub(crate) mod body_visibility;
pub(crate) mod collections;
mod dynamic_section;
pub mod export_objects;
pub(crate) mod freeform_cages;
pub mod hidden_blend_points;
pub mod inventor_part;
pub mod inventor_spatial;
mod ipart_factory;
pub mod legacy_cap_stage;
mod legacy_cap_stage_validate;
pub mod legacy_face_offset;
pub mod legacy_part;
mod locators;
pub mod model_states;
mod object_pivots;
pub(crate) mod old_forms;
pub mod origin_sizes;
pub mod origin_visibility;
pub mod part_design_views;
pub(crate) mod scene_lists;
pub mod shape_generator;
pub mod work_planes;

pub(crate) use oblikovati_foundation::{DocumentResource as PackageResource, ResourceContents};
pub(crate) use oblikovati_sketch::{LegacySketchCandidate, SketchCodec};
pub(crate) use oblikovati_storage::{PackageCodecError, PackageManifest, RawDocumentPackage};
pub(crate) use serde_yaml_ng::{Mapping, Value};
pub(crate) use std::collections::BTreeMap;

pub(crate) mod binary_text {
    pub(crate) use oblikovati_storage::decode_raw_url_base64;
}

pub(crate) mod sketches {
    use super::PackageCodecError;
    pub(crate) fn require_monotonic_mark(
        kind: &str,
        mark: u64,
        retained: u64,
    ) -> Result<(), PackageCodecError> {
        if mark < retained {
            return Err(PackageCodecError(format!(
                "{kind} reservation mark {mark}: expected at least retained mark {retained}"
            )));
        }
        Ok(())
    }
}

pub(crate) mod validation {
    #[cfg(test)]
    pub(crate) fn validate_root(_root: &super::Mapping) -> Result<(), super::PackageCodecError> {
        Ok(())
    }
}

/// Thin wrapper over `RawDocumentPackage` + resources used by the migrated Part section codecs.
#[derive(Clone, Debug, PartialEq)]
pub struct PartPackage {
    pub raw: RawDocumentPackage,
    pub resources: BTreeMap<String, PackageResource>,
}

pub(crate) type DocumentPackage = PartPackage;

impl PartPackage {
    /// Wrap a schema-agnostic `RawDocumentPackage` without modifying its content.
    pub fn from_raw(raw: RawDocumentPackage) -> Self {
        Self {
            raw,
            resources: BTreeMap::new(),
        }
    }

    /// Construct a fresh schema-3 empty package of the requested document type.
    pub fn empty(kind: oblikovati_api::types::DocumentType, display_name: &str) -> Self {
        let doc_kind = oblikovati_foundation::DocumentKind::from_wire(kind)
            .unwrap_or(oblikovati_foundation::DocumentKind::Part);
        Self::from_raw(RawDocumentPackage::empty(doc_kind, display_name))
    }

    /// Decode YAML package bytes into a `PartPackage`.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn decode(bytes: &[u8]) -> Result<Self, PackageCodecError> {
        Ok(Self::from_raw(RawDocumentPackage::decode(bytes)?))
    }

    /// Encode the YAML package root back to bytes.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn encode(&self) -> Result<Vec<u8>, PackageCodecError> {
        self.raw.encode()
    }

    /// Borrow the package manifest.
    pub fn manifest(&self) -> &PackageManifest {
        self.raw.manifest()
    }

    /// Mutably borrow the package manifest.
    pub fn manifest_mut(&mut self) -> &mut PackageManifest {
        self.raw.manifest_mut()
    }

    /// Borrow the raw YAML root mapping.
    pub fn root(&self) -> &Mapping {
        self.raw.root()
    }

    /// Mutably borrow the raw YAML root mapping.
    pub fn root_mut(&mut self) -> &mut Mapping {
        self.raw.root_mut()
    }

    /// Attach or replace a decoded binary/text resource on this package.
    pub fn with_resource(&self, key: &str, resource: &PackageResource) -> Self {
        let mut next = self.clone();
        next.resources.insert(key.to_string(), resource.clone());
        next
    }

    /// Restore the legacy `designViews` name list.
    pub fn restore_design_views(&self) -> Result<Vec<String>, PackageCodecError> {
        let Some(section) = self.root().get("designViews") else {
            return Ok(Vec::new());
        };
        serde_yaml_ng::from_value(section.clone()).map_err(|cause| {
            PackageCodecError(format!(
                "designViews {section:?}: expected a list of view names: {cause}"
            ))
        })
    }

    /// Capture the legacy `designViews` name list.
    #[cfg_attr(
        not(test),
        expect(
            dead_code,
            reason = "#4308: the parity check decides the command that needs it"
        )
    )]
    pub fn with_design_views(&self, names: &[String]) -> Result<Self, PackageCodecError> {
        if self.restore_design_views()? == names {
            return Ok(self.clone());
        }
        let mut next = self.clone();
        let list = names.iter().map(|n| Value::from(n.as_str())).collect();
        next.root_mut()
            .insert("designViews".into(), Value::Sequence(list));
        Ok(next)
    }

    /// Capture sketches into `model.planarSketches` via `oblikovati-sketch::SketchCodec`.
    pub fn with_sketches(
        &self,
        sketches: &oblikovati_sketch::DocumentSketches,
        sketch_high_water: u64,
        entity_high_water: u64,
    ) -> Result<Self, PackageCodecError> {
        let raw =
            SketchCodec::with_sketches(&self.raw, sketches, sketch_high_water, entity_high_water)?;
        Ok(Self {
            raw,
            resources: self.resources.clone(),
        })
    }

    /// Prepare legacy schema-1/2 sketch candidates via `oblikovati-sketch::SketchCodec`.
    pub fn prepare_legacy_sketch_candidate(
        &self,
    ) -> Result<LegacySketchCandidate, PackageCodecError> {
        SketchCodec::prepare_legacy_sketch_candidate(&self.raw)
    }
}

#[cfg(test)]
pub use legacy_cap_stage::{
    LegacyCapStageVerifier, LegacyPartStageVerifier, LegacyStagedFeatureIdentity,
};
pub use legacy_face_offset::LegacyFaceOffsetCandidate;
#[cfg(test)]
pub use legacy_part::LegacyProfileResolver;
pub use legacy_part::{
    LegacyCapBindingVerifier, LegacyExtrusionCandidate, LegacyExtrusionFaceRole,
    LegacyPartCandidate, LegacySideLineageWitness,
};
