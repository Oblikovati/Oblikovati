// SPDX-License-Identifier: GPL-2.0-only
//! Codec, package, and history test helpers for migrated `model_part` and `codec_part` suites.

#![allow(dead_code)]

use super::harness::{HistoryError, TestDocumentPackage, TestHistory};
use crate::codec::sections::PackageResource;
use crate::eval_source::PartEvalSnapshot;
use crate::feature::FeatureId;
use crate::origin_visibility::OriginVisibility;
use oblikovati_foundation::FeatureReadKey;
use oblikovati_sketch::DocumentSketchId;
use oblikovati_storage::{PackageCodecError, PackageManifest};
use std::collections::BTreeMap;

#[derive(Debug, Default)]
pub(crate) struct DeleteSketchReport {
    pub(crate) construction_datums: Vec<FeatureId>,
}

impl PartialEq for TestDocumentPackage {
    fn eq(&self, other: &Self) -> bool {
        self.encode().ok() == other.encode().ok()
    }
}

impl TestDocumentPackage {
    pub(crate) fn manifest(&self) -> &PackageManifest {
        self.inner().raw.manifest()
    }

    pub(crate) fn section_yaml(&self, path: &str) -> Result<Option<Vec<u8>>, PackageCodecError> {
        self.inner().raw.section_yaml(path)
    }

    pub(crate) fn recipe_digest(&self) -> Result<Option<Vec<u8>>, PackageCodecError> {
        self.inner().raw.section_yaml("model")
    }

    pub(crate) fn resources(&self) -> &BTreeMap<String, PackageResource> {
        &self.inner().resources
    }

    pub(crate) fn with_body_names(
        &self,
        names: &BTreeMap<String, String>,
    ) -> Result<Self, PackageCodecError> {
        self.inner().with_body_names(names).map(Self::from_part)
    }

    pub(crate) fn restore_body_names(&self) -> Result<BTreeMap<String, String>, PackageCodecError> {
        self.inner().restore_body_names()
    }

    pub(crate) fn body_display_metadata(
        &self,
        key: &str,
    ) -> Result<(Option<&str>, Option<&str>), PackageCodecError> {
        self.inner().body_display_metadata(key)
    }

    pub(crate) fn with_origin_visibility(
        &self,
        visibility: &OriginVisibility,
    ) -> Result<Self, PackageCodecError> {
        self.inner()
            .with_origin_visibility(visibility)
            .map(Self::from_part)
    }

    pub(crate) fn restore_origin_visibility(&self) -> Result<OriginVisibility, PackageCodecError> {
        self.inner().restore_origin_visibility()
    }

    pub(crate) fn prepare_legacy_face_offsets(
        &self,
    ) -> Result<Vec<crate::codec::sections::LegacyFaceOffsetCandidate>, PackageCodecError> {
        self.inner().prepare_legacy_face_offsets()
    }
}

impl TestHistory {
    pub(crate) fn abort(&mut self, _token: &u64) -> Result<(), String> {
        self.clear_staged();
        Ok(())
    }

    pub(crate) fn with_feature_reservations(
        mut self,
        high_water: u64,
    ) -> Result<Self, oblikovati_foundation::RecipeIdError> {
        self.set_feature_high_water(high_water)?;
        Ok(self)
    }
}

impl PartEvalSnapshot {
    pub(crate) fn delete_sketch(
        &mut self,
        id: DocumentSketchId,
    ) -> Result<DeleteSketchReport, HistoryError> {
        if self
            .work_geometry
            .features()
            .iter()
            .any(|f| f.reads().keys().contains(&FeatureReadKey::Sketch(id.0)))
        {
            return Err(HistoryError::Message(format!(
                "sketch {id:?} is still referenced by a feature"
            )));
        }
        self.sketches
            .remove(id)
            .map_err(|e| HistoryError::Message(e.to_string()))?;
        let mut removed = Vec::new();
        loop {
            let victim = self
                .work_geometry
                .features()
                .iter()
                .rev()
                .find(|f| f.is_construction_datum() && !self.is_feature_referenced(f.id()))
                .map(|f| f.id());
            let Some(fid) = victim else { break };
            self.work_geometry
                .remove(fid)
                .map_err(|e| HistoryError::Message(e.to_string()))?;
            removed.push(fid);
        }
        Ok(DeleteSketchReport {
            construction_datums: removed,
        })
    }

    fn is_feature_referenced(&self, target: FeatureId) -> bool {
        let key = FeatureReadKey::Feature(target);
        let used_by_feature = self
            .work_geometry
            .features()
            .iter()
            .any(|f| f.id() != target && f.reads().keys().contains(&key));
        let used_by_sketch = self
            .sketches
            .sketches()
            .iter()
            .any(|s| s.read_footprint().keys().contains(&key));
        used_by_feature || used_by_sketch
    }
}
