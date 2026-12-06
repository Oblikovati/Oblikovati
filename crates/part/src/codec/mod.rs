// SPDX-License-Identifier: GPL-2.0-only
//! Private `.opd` Part document codec built atop `oblikovati-storage::RawDocumentPackage`.
//!
//! Preserves lossless backward-compatible loading of legacy `model.workPlanes` (`v2..v44+`)
//! fixtures while storing canonical `PartFeatureProgramRecipe` sections.

mod legacy_features;
pub(crate) mod sections;

use crate::{
    design_view::PartDesignViews,
    document::PartDocument,
    graph::{PartFeatureGraph, PartFeatureProgramRecipe},
    model_state::ModelStateMembers,
    origin_visibility::OriginVisibility,
};
use oblikovati_assets::AssetCodec;
use oblikovati_foundation::{Document, DocumentBase, DocumentId, DocumentKind, RecipeIdAllocator};
use oblikovati_parameters::ParameterCodec;
use oblikovati_sketch::SketchCodec;
use oblikovati_storage::{DocumentPackageCodec, PackageCodecError, RawDocumentPackage};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::Value;
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
struct StoredPartFeatures {
    recipe: PartFeatureProgramRecipe,
    feature_high_water: u64,
}

/// Private `.opd` codec facade for loading and saving [`PartDocument`] files.
pub struct PartCodec;

impl PartCodec {
    /// Decode `.opd` YAML bytes into a validated [`PartDocument`] aggregate root.
    pub fn load_opd(encoded: &[u8]) -> Result<PartDocument, PackageCodecError> {
        let package = RawDocumentPackage::decode(encoded)?;
        PartDocument::decode_package(&package)
    }

    /// Encode a [`PartDocument`] aggregate root into canonical `.opd` YAML bytes.
    pub fn save_opd(doc: &PartDocument) -> Result<Vec<u8>, PackageCodecError> {
        doc.encode_package()?.encode()
    }
}

impl DocumentPackageCodec for PartDocument {
    fn encode_package(&self) -> Result<RawDocumentPackage, PackageCodecError> {
        let mut pkg =
            RawDocumentPackage::empty(DocumentKind::Part, &self.base().metadata().display_name);
        let mark = self.base().reservations().high_water();
        pkg = ParameterCodec::with_parameters(
            &pkg,
            self.parameters(),
            self.parameters().units().clone(),
        )?;
        let sketch_hw = self
            .sketches()
            .sketch_ids()
            .into_iter()
            .max()
            .unwrap_or(0)
            .max(mark);
        let entity_hw = self
            .sketches()
            .entity_ids()
            .into_iter()
            .max()
            .unwrap_or(0)
            .max(mark);
        pkg = SketchCodec::with_sketches(&pkg, self.sketches(), sketch_hw, entity_hw)?;
        pkg = AssetCodec::with_assets(&pkg, self.assets())?;
        pkg = encode_features_section(&pkg, self.features(), mark)?;
        pkg = encode_part_sections(&pkg, self)?;
        Ok(pkg)
    }

    fn decode_package(package: &RawDocumentPackage) -> Result<Self, PackageCodecError> {
        require_part_kind(package)?;
        let restored_params = ParameterCodec::restore_document_parameters(package)?;
        let restored_sketches = SketchCodec::restore_sketches(package)?;
        let assets = AssetCodec::restore_assets(package)?;
        let (features, feature_hw) = decode_features_section(package)?;
        let model_states =
            decode_section_or_default::<ModelStateMembers>(package, "partModelStates")?;
        let design_views =
            decode_section_or_default::<PartDesignViews>(package, "partDesignViews")?;
        let origin_visibility =
            decode_section_or_default::<OriginVisibility>(package, "originVisibility")?;
        let body_names =
            decode_section_or_default::<BTreeMap<String, String>>(package, "bodyNames")?;
        let base = restored_base(
            package,
            &restored_params.ids,
            &restored_sketches.sketches,
            &features,
            feature_hw,
        )?;
        Ok(Self::restore(
            base,
            restored_params.parameters,
            restored_sketches.sketches,
            features,
            assets,
            model_states,
            design_views,
            origin_visibility,
            body_names,
        ))
    }
}

fn require_part_kind(package: &RawDocumentPackage) -> Result<(), PackageCodecError> {
    let kind = package
        .manifest()
        .document_kind()
        .map_err(|e| PackageCodecError::new(e.to_string()))?;
    if kind != DocumentKind::Part {
        return Err(PackageCodecError::new(format!(
            "document kind {kind:?}: expected DocumentKind::Part"
        )));
    }
    Ok(())
}

fn decode_features_section(
    package: &RawDocumentPackage,
) -> Result<(PartFeatureGraph, u64), PackageCodecError> {
    let model = package.section("model");
    if let Some(canonical) = model.and_then(|m| m.get("partFeatures")) {
        let stored: StoredPartFeatures = serde_yaml_ng::from_value(canonical.clone())
            .map_err(|e| PackageCodecError::new(format!("model.partFeatures: {e}")))?;
        let graph = PartFeatureGraph::from_program_recipe(&stored.recipe)
            .map_err(|e| PackageCodecError::new(e.to_string()))?;
        return Ok((graph, stored.feature_high_water));
    }
    if let Some(legacy) = model.and_then(|m| m.get("workPlanes")) {
        return legacy_features::decode_legacy_work_planes(legacy);
    }
    Ok((PartFeatureGraph::default(), 0))
}

fn encode_features_section(
    package: &RawDocumentPackage,
    features: &PartFeatureGraph,
    high_water: u64,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let stored = StoredPartFeatures {
        recipe: features.to_program_recipe(),
        feature_high_water: high_water,
    };
    let encoded = serde_yaml_ng::to_value(stored)
        .map_err(|e| PackageCodecError::new(format!("encode partFeatures: {e}")))?;
    let mut model = package
        .section("model")
        .and_then(Value::as_mapping)
        .cloned()
        .unwrap_or_default();
    model.insert("partFeatures".into(), encoded);
    Ok(package.with_section("model", Value::Mapping(model)))
}

fn encode_part_sections(
    package: &RawDocumentPackage,
    doc: &PartDocument,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let mut next = package.clone();
    next = put_yaml_section(&next, "partModelStates", doc.model_states())?;
    next = put_yaml_section(&next, "partDesignViews", doc.design_views())?;
    next = put_yaml_section(&next, "originVisibility", doc.origin_visibility())?;
    if !doc.body_names().is_empty() {
        next = put_yaml_section(&next, "bodyNames", doc.body_names())?;
    }
    Ok(next)
}

fn put_yaml_section<T: Serialize>(
    package: &RawDocumentPackage,
    key: &str,
    value: &T,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let yaml = serde_yaml_ng::to_value(value)
        .map_err(|e| PackageCodecError::new(format!("encode {key}: {e}")))?;
    Ok(package.with_section(key, yaml))
}

fn decode_section_or_default<T: for<'de> Deserialize<'de> + Default>(
    package: &RawDocumentPackage,
    key: &str,
) -> Result<T, PackageCodecError> {
    let Some(section) = package.section(key) else {
        return Ok(T::default());
    };
    serde_yaml_ng::from_value(section.clone())
        .map_err(|e| PackageCodecError::new(format!("decode {key}: {e}")))
}

fn restored_base(
    package: &RawDocumentPackage,
    param_ids: &RecipeIdAllocator,
    sketches: &oblikovati_sketch::DocumentSketches,
    features: &PartFeatureGraph,
    feature_hw: u64,
) -> Result<DocumentBase, PackageCodecError> {
    let id = DocumentId::new(1).map_err(|e| PackageCodecError::new(e.to_string()))?;
    let mut base = DocumentBase::new(id, &package.manifest().display_name);
    let max_sketch = sketches.sketch_ids().into_iter().max().unwrap_or(0);
    let max_feat = features
        .features()
        .iter()
        .map(|f| f.id().raw())
        .max()
        .unwrap_or(0);
    let high_water = param_ids
        .high_water()
        .max(max_sketch)
        .max(max_feat)
        .max(feature_hw);
    *base.reservations_mut() = RecipeIdAllocator::restore(Some(high_water), &[])
        .map_err(|e| PackageCodecError::new(e.to_string()))?;
    Ok(base)
}
