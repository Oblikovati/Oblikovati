// SPDX-License-Identifier: GPL-2.0-only
//! Lossless `.opd` / `.obk` / `.ipt` Part document codec built on real migrated section codecs.

mod metadata;
pub(crate) mod sections;

use crate::{
    document::{PartDocument, RestoredPartFields},
    feature::{FeatureSequence, part::PartFeatureDefinition},
};
use oblikovati_assets::AssetCodec;
use oblikovati_foundation::{Document, DocumentBase, DocumentId, DocumentKind, RecipeIdAllocator};
use oblikovati_parameters::ParameterCodec;
use oblikovati_sketch::SketchCodec;
use oblikovati_storage::{
    DocumentPackageCodec, PackageCodecError, RawDocumentPackage, is_ole_compound_file,
};
use sections::PartPackage;
use serde_yaml_ng::Value;

/// Public `.opd` / `.obk` / `.ipt` codec facade for [`PartDocument`].
pub struct PartCodec;

impl PartCodec {
    /// Decode `.opd`, `.obk`, or Inventor `.ipt` bytes into a validated [`PartDocument`].
    pub fn load_opd(encoded: &[u8]) -> Result<PartDocument, PackageCodecError> {
        #[cfg(not(target_arch = "wasm32"))]
        if is_ole_compound_file(encoded) {
            let part_pkg = sections::inventor_part::decode_inventor_part_package(encoded)?;
            return PartDocument::decode_package(&part_pkg.raw);
        }
        let package = RawDocumentPackage::decode(encoded)?;
        PartDocument::decode_package(&package)
    }

    /// Encode a [`PartDocument`] aggregate root into lossless `.opd` YAML bytes.
    pub fn save_opd(doc: &PartDocument) -> Result<Vec<u8>, PackageCodecError> {
        doc.encode_package()?.encode()
    }
}

impl DocumentPackageCodec for PartDocument {
    fn encode_package(&self) -> Result<RawDocumentPackage, PackageCodecError> {
        let base_pkg = self
            .preserved_package()
            .cloned()
            .unwrap_or_else(|| {
                RawDocumentPackage::empty(DocumentKind::Part, &self.base().metadata().display_name)
            });
        let pkg = encode_core_sections(&base_pkg, self)?;
        let pkg = encode_part_sections(pkg, self)?;
        metadata::capture_from_base(
            &pkg,
            self.base(),
            self.named_views(),
            self.preview_picture(),
            self.attributes_raw(),
        )
    }

    fn decode_package(package: &RawDocumentPackage) -> Result<Self, PackageCodecError> {
        require_part_kind(package)?;
        let part_pkg = PartPackage::from_raw(package.clone());
        let restored_params = ParameterCodec::restore_document_parameters(package)?;
        let (sketches, sketch_hw, entity_hw) = decode_sketches_compat(package)?;
        let assets = AssetCodec::restore_assets(package)?;
        let (features, feature_hw) = decode_features_compat(&part_pkg)?;
        let mut base = build_restored_base(
            package,
            &restored_params.ids,
            &sketches,
            &features,
            feature_hw.max(sketch_hw).max(entity_hw),
        )?;
        let restored_meta = metadata::restore_into_base(package, &mut base)?;
        decode_part_fields(
            &part_pkg,
            base,
            restored_params.parameters,
            sketches,
            features,
            assets,
            restored_meta,
            package.clone(),
        )
    }
}

fn encode_core_sections(
    base_pkg: &RawDocumentPackage,
    doc: &PartDocument,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let mut pkg = ParameterCodec::with_parameters(
        base_pkg,
        doc.parameters(),
        doc.parameters().units().clone(),
    )?;
    if !has_legacy_go_sketches(&pkg) || !doc.sketches().sketches().is_empty() {
        let mark = doc.base().reservations().high_water();
        let sketch_hw = doc.sketches().sketch_ids().into_iter().max().unwrap_or(0).max(mark);
        let entity_hw = doc.sketches().entity_ids().into_iter().max().unwrap_or(0).max(mark);
        pkg = SketchCodec::with_sketches(&pkg, doc.sketches(), sketch_hw, entity_hw)?;
    }
    AssetCodec::with_assets(&pkg, doc.assets())
}

fn encode_part_sections(
    pkg: RawDocumentPackage,
    doc: &PartDocument,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let mut part_pkg = PartPackage::from_raw(pkg);
    if !has_legacy_go_features(&part_pkg.raw) || !doc.features().features().is_empty() {
        let mark = doc.base().reservations().high_water();
        let feature_hw = doc
            .features()
            .features()
            .iter()
            .map(|f| f.id().0)
            .max()
            .unwrap_or(0)
            .max(mark);
        part_pkg = part_pkg.with_work_geometry(doc.features(), feature_hw)?;
    }
    part_pkg = part_pkg.with_model_states(Some(doc.model_states()))?;
    part_pkg = part_pkg.with_part_design_views(Some(doc.design_views()))?;
    part_pkg = part_pkg.with_origin_visibility(doc.origin_visibility())?;
    if let Some(factory) = doc.ipart_factory() {
        part_pkg = part_pkg.with_ipart_factory(Some(factory))?;
    }
    if let Some(study) = doc.shape_generator_study() {
        part_pkg = part_pkg.with_shape_generator(Some(study))?;
    }
    if !doc.body_names().is_empty() {
        part_pkg = part_pkg.with_body_names(doc.body_names())?;
    }
    Ok(part_pkg.raw)
}

#[allow(clippy::too_many_arguments)]
fn decode_part_fields(
    part_pkg: &PartPackage,
    mut base: DocumentBase,
    parameters: oblikovati_parameters::ParameterSheet,
    sketches: oblikovati_sketch::DocumentSketches,
    features: FeatureSequence<PartFeatureDefinition>,
    assets: oblikovati_assets::DocumentAssets,
    meta: metadata::RestoredBaseMetadata,
    preserved_package: RawDocumentPackage,
) -> Result<PartDocument, PackageCodecError> {
    let design_views = part_pkg
        .restore_part_design_views(base.reservations_mut())?
        .unwrap_or_default();
    let fields = RestoredPartFields {
        base,
        parameters,
        sketches,
        features,
        assets,
        model_states: part_pkg.restore_model_states()?.unwrap_or_default(),
        design_views,
        origin_visibility: part_pkg.restore_origin_visibility()?,
        ipart_factory: part_pkg.restore_ipart_factory()?,
        shape_generator: part_pkg.restore_shape_generator()?,
        named_views: meta.named_views,
        body_names: part_pkg.restore_body_names()?,
        preview_picture: meta.preview_picture,
        attributes_raw: meta.attributes_raw,
        preserved_package: Some(preserved_package),
    };
    Ok(PartDocument::restore(fields))
}

fn decode_sketches_compat(
    package: &RawDocumentPackage,
) -> Result<(oblikovati_sketch::DocumentSketches, u64, u64), PackageCodecError> {
    if has_legacy_go_sketches(package) && !has_section(package, "planarSketches") {
        return Ok((oblikovati_sketch::DocumentSketches::default(), 0, 0));
    }
    let restored = SketchCodec::restore_sketches(package)?;
    let sketch_hw = restored.sketch_ids.high_water();
    let entity_hw = restored.entity_ids.high_water();
    Ok((restored.sketches, sketch_hw, entity_hw))
}

fn decode_features_compat(
    part_pkg: &PartPackage,
) -> Result<(FeatureSequence<PartFeatureDefinition>, u64), PackageCodecError> {
    if has_legacy_go_features(&part_pkg.raw) && !has_section(&part_pkg.raw, "workPlanes") {
        return Ok((FeatureSequence::default(), 0));
    }
    let restored = part_pkg.restore_work_geometry()?;
    Ok((restored.program, restored.ids.high_water()))
}

fn has_legacy_go_features(pkg: &RawDocumentPackage) -> bool {
    pkg.root()
        .get("model")
        .and_then(Value::as_mapping)
        .and_then(|m| m.get("features"))
        .is_some_and(|v| !v.is_null() && !v.as_sequence().is_some_and(Vec::is_empty))
}

fn has_legacy_go_sketches(pkg: &RawDocumentPackage) -> bool {
    pkg.root()
        .get("model")
        .and_then(Value::as_mapping)
        .and_then(|m| m.get("sketches"))
        .is_some_and(|v| !v.is_null() && !v.as_sequence().is_some_and(Vec::is_empty))
}

fn has_section(pkg: &RawDocumentPackage, key: &str) -> bool {
    pkg.root()
        .get("model")
        .and_then(Value::as_mapping)
        .and_then(|m| m.get(key))
        .is_some_and(|v| !v.is_null())
}

fn require_part_kind(package: &RawDocumentPackage) -> Result<(), PackageCodecError> {
    let kind = package
        .manifest()
        .document_kind()
        .map_err(|e| PackageCodecError::new(e.to_string()))?;
    if kind != DocumentKind::Part {
        return Err(PackageCodecError::new(format!(
            "document kind {kind:?}: expected Part document"
        )));
    }
    Ok(())
}

fn build_restored_base(
    package: &RawDocumentPackage,
    param_ids: &RecipeIdAllocator,
    sketches: &oblikovati_sketch::DocumentSketches,
    features: &FeatureSequence<PartFeatureDefinition>,
    high_water: u64,
) -> Result<DocumentBase, PackageCodecError> {
    let mut live: Vec<u64> = sketches.sketch_ids();
    live.extend(sketches.entity_ids());
    live.extend(features.features().iter().map(|f| f.id().0));
    let mark = live.iter().copied().max().unwrap_or(0).max(param_ids.high_water()).max(high_water);
    let doc_id = DocumentId::new(1).map_err(|e| PackageCodecError::new(e.to_string()))?;
    let mut base = DocumentBase::new(doc_id, package.manifest().display_name.clone());
    *base.reservations_mut() =
        RecipeIdAllocator::restore(Some(mark), &live).map_err(|e| PackageCodecError::new(e.to_string()))?;
    Ok(base)
}
