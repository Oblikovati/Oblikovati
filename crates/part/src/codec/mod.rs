// SPDX-License-Identifier: GPL-2.0-only
//! Lossless `.opd` / `.obk` / `.ipt` Part document codec built on real migrated section codecs.

mod metadata;
pub(crate) mod sections;
mod shown_names;

use crate::{
    document::{PartDocument, PartExtras, RestoredPartFields},
    feature::{FeatureSequence, part::PartFeatureDefinition},
    point_cloud::{restore_point_clouds, write_point_clouds},
};
use oblikovati_assets::AssetCodec;
use oblikovati_foundation::{Document, DocumentBase, DocumentId, DocumentKind, RecipeIdAllocator};
use oblikovati_parameters::ParameterCodec;
use oblikovati_sketch::SketchCodec;
use oblikovati_storage::{
    DocumentPackageCodec, PackageCodecError, RawDocumentPackage, is_ole_compound_file,
};
use sections::{PartPackage, body_visibility::BodyVisibility, old_forms::present_forms};
use serde_yaml_ng::Value;

/// Public `.opd` / `.obk` / `.ipt` codec facade for [`PartDocument`].
pub struct PartCodec;

impl PartCodec {
    /// The section with the GUID in the names of faces and edges, when it is not the GUID of the
    /// file. A saved copy has it.
    pub const NAMING_GUID: &str = "namingGuid";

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
        let base_pkg = self.base_package_for_encode();
        let pkg = encode_core_sections(&base_pkg, self)?;
        let pkg = encode_part_sections(pkg, self)?;
        let pkg = capture_parameter_ids_after_schema_upgrade(pkg, self)?;
        let shown = self.exposed_properties_for_encode()?;
        let mut pkg = metadata::capture_from_base(
            &pkg,
            (self.base(), &shown),
            self.preview_picture(),
            self.preview_picture_raw(),
        )?;
        write_point_clouds(&mut pkg, self.point_clouds())?;
        Ok(pkg)
    }

    fn decode_package(package: &RawDocumentPackage) -> Result<Self, PackageCodecError> {
        require_part_kind(package)?;
        if let Some(present) = present_forms(package)? {
            let mut part = decode_present(&present.package)?;
            part.extras.opened_file_notes.extend(present.notes);
            return Ok(part);
        }
        decode_present(package)
    }
}

impl PartDocument {
    fn base_package_for_encode(&self) -> RawDocumentPackage {
        self.preserved_package().cloned().unwrap_or_else(|| {
            RawDocumentPackage::empty(DocumentKind::Part, &self.base().metadata().display_name)
        })
    }

    fn exposed_properties_for_encode(
        &self,
    ) -> Result<oblikovati_foundation::DocumentProperties, PackageCodecError> {
        self.parameters()
            .with_exposed_properties(&self.base().metadata().properties)
            .map_err(|cause| PackageCodecError::new(cause.to_string()))
    }
}

/// Decode a file that has only present forms.
fn decode_present(package: &RawDocumentPackage) -> Result<PartDocument, PackageCodecError> {
    let part_pkg = PartPackage::from_raw(package.clone());
    let (core, meta) = decode_core(package, &part_pkg)?;
    decode_part_fields(&part_pkg, core, meta, package.clone())
}

fn decode_core(
    package: &RawDocumentPackage,
    part_pkg: &PartPackage,
) -> Result<(DecodedCore, metadata::RestoredBaseMetadata), PackageCodecError> {
    let params = ParameterCodec::restore_document_parameters(package)?;
    let decoded = decode_sketches_compat(package)?;
    let (mut features, feature_hw) = decode_features_compat(part_pkg)?;
    let hw = feature_hw.max(decoded.high_water);
    let mut base = build_restored_base(package, &params.ids, &decoded.sketches, &features, hw)?;
    let meta = metadata::restore_into_base(package, &mut base)?;
    shown_names::move_to_features(&mut base, &mut features);
    params
        .parameters
        .remove_exposed_properties(&mut base.metadata_mut().properties);
    let assets = AssetCodec::restore_assets(package)?;
    Ok((
        assemble_decoded_core(base, params.parameters, decoded, features, assets),
        meta,
    ))
}

fn assemble_decoded_core(
    base: DocumentBase,
    parameters: oblikovati_parameters::ParameterSheet,
    decoded: DecodedSketches,
    features: FeatureSequence<PartFeatureDefinition>,
    assets: oblikovati_assets::DocumentAssets,
) -> DecodedCore {
    DecodedCore {
        base,
        parameters,
        sketches: decoded.sketches,
        dimension_names: decoded.dimension_names,
        features,
        assets,
    }
}

struct DecodedCore {
    base: DocumentBase,
    parameters: oblikovati_parameters::ParameterSheet,
    sketches: oblikovati_sketch::DocumentSketches,
    dimension_names: oblikovati_sketch::SketchDimensionNameReservations,
    features: FeatureSequence<PartFeatureDefinition>,
    assets: oblikovati_assets::DocumentAssets,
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
        let sketch_hw = max_id_or(doc.sketches().sketch_ids().into_iter(), mark);
        let entity_hw = max_id_or(doc.sketches().entity_ids().into_iter(), mark);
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
        let hw = max_id_or(doc.features().features().iter().map(|f| f.id().0), mark);
        part_pkg = part_pkg.with_work_geometry(doc.features(), hw)?;
    }
    part_pkg = part_pkg
        .with_model_states(Some(doc.model_states()))?
        .with_part_design_views(Some(doc.design_views()))?
        .with_origin_visibility(doc.origin_visibility())?
        .with_origin_sizes(doc.origin_fixed_sizes())?;
    encode_optional_sections(part_pkg, doc)
}

fn encode_optional_sections(
    mut part_pkg: PartPackage,
    doc: &PartDocument,
) -> Result<RawDocumentPackage, PackageCodecError> {
    if let Some(factory) = doc.ipart_factory() {
        part_pkg = part_pkg.with_ipart_factory(Some(factory))?;
    }
    if let Some(study) = doc.shape_generator_study() {
        part_pkg = part_pkg.with_shape_generator(Some(study))?;
    }
    part_pkg = part_pkg.with_export_objects(doc.export_objects())?;
    if !doc.body_names().is_empty() {
        part_pkg = part_pkg.with_body_names(doc.body_names())?;
    }
    encode_extras(part_pkg, doc)
}

fn encode_extras(
    part_pkg: PartPackage,
    doc: &PartDocument,
) -> Result<RawDocumentPackage, PackageCodecError> {
    let extras = &doc.extras;
    let shown = BodyVisibility::to_save(&extras.body_visibility, &extras.surface_visibility);
    let part_pkg = part_pkg
        .with_body_visibility(&shown)?
        .with_freeform_cages(&extras.freeform_cages)?
        .with_collections(&extras.collections)?
        .with_locators(&extras.locators)?
        .with_hidden_blend_points(&doc.saved_hidden_blend_points())?
        .with_object_pivots(&doc.saved_object_pivots())?
        .with_scene_lists(extras)?
        .with_dynamic_section(extras.dynamic_section.as_ref())?;
    let raw = with_dimension_names(part_pkg.raw, doc)?;
    SketchCodec::with_sketch_settings(&raw, doc.extras.sketch_settings.as_ref())
}

fn with_dimension_names(
    package: RawDocumentPackage,
    doc: &PartDocument,
) -> Result<RawDocumentPackage, PackageCodecError> {
    if !has_section(&package, "planarSketches") {
        return Ok(package);
    }
    SketchCodec::with_dimension_names(&package, &doc.extras.dimension_names)
}

/// Recipe sections written after the parameter section may upgrade a legacy schema-2 package to
/// schema 3, which requires `parameterIds`/`parameterHighWater`; capture them so the first save
/// and every later save encode identical parameter identity metadata.
fn capture_parameter_ids_after_schema_upgrade(
    pkg: RawDocumentPackage,
    doc: &PartDocument,
) -> Result<RawDocumentPackage, PackageCodecError> {
    if pkg.manifest().schema_version < 3 || has_section(&pkg, "parameterIds") {
        return Ok(pkg);
    }
    ParameterCodec::with_parameters(&pkg, doc.parameters(), doc.parameters().units().clone())
}

fn max_id_or(ids: impl Iterator<Item = u64>, floor: u64) -> u64 {
    ids.max().unwrap_or(0).max(floor)
}

fn decode_part_fields(
    part_pkg: &PartPackage,
    mut core: DecodedCore,
    meta: metadata::RestoredBaseMetadata,
    mut preserved_package: RawDocumentPackage,
) -> Result<PartDocument, PackageCodecError> {
    let resources = &mut core.base.metadata_mut().resources;
    let point_clouds = restore_point_clouds(&mut preserved_package, resources)?;
    let design_views = part_pkg
        .restore_part_design_views(core.base.reservations_mut())?
        .unwrap_or_default();
    let mut fields = build_restored_fields(part_pkg, core, design_views, meta, preserved_package)?;
    fields.extras.point_clouds = point_clouds;
    Ok(PartDocument::restore(fields))
}

fn build_restored_fields(
    part_pkg: &PartPackage,
    core: DecodedCore,
    design_views: crate::design_view::PartDesignViews,
    meta: metadata::RestoredBaseMetadata,
    preserved_package: RawDocumentPackage,
) -> Result<RestoredPartFields, PackageCodecError> {
    let mut extras =
        build_restored_extras(part_pkg, core.assets, design_views, meta, preserved_package)?;
    extras.dimension_names = core.dimension_names;
    let base = adopt_old_attributes(core.base, &mut extras);
    Ok(RestoredPartFields {
        base,
        parameters: core.parameters,
        sketches: core.sketches,
        features: core.features,
        extras,
    })
}

fn adopt_old_attributes(mut base: DocumentBase, extras: &mut PartExtras) -> DocumentBase {
    let attributes = &mut base.metadata_mut().attributes;
    sections::scene_lists::adopt_scene_attributes(attributes, extras);
    base
}

fn build_restored_extras(
    pkg: &PartPackage,
    assets: oblikovati_assets::DocumentAssets,
    design_views: crate::design_view::PartDesignViews,
    meta: metadata::RestoredBaseMetadata,
    preserved: RawDocumentPackage,
) -> Result<PartExtras, PackageCodecError> {
    let mut extras = PartExtras {
        assets,
        design_views,
        ..Default::default()
    };
    apply_pkg_sections(pkg, &mut extras)?;
    apply_meta_sections(meta, preserved, &mut extras);
    Ok(extras)
}

fn apply_pkg_sections(pkg: &PartPackage, extras: &mut PartExtras) -> Result<(), PackageCodecError> {
    extras.model_states = pkg.restore_model_states()?.unwrap_or_default();
    extras.origin_visibility = pkg.restore_origin_visibility()?;
    extras.origin_fixed_sizes = pkg.restore_origin_sizes()?;
    extras.ipart_factory = pkg.restore_ipart_factory()?;
    extras.export_objects = pkg.restore_export_objects()?;
    extras.shape_generator = pkg.restore_shape_generator()?;
    extras.body_names = pkg.restore_body_names()?;
    let visibility = pkg.restore_body_visibility()?;
    extras.body_visibility = visibility.bodies;
    extras.surface_visibility = visibility.surfaces;
    extras.freeform_cages = pkg.restore_freeform_cages()?;
    extras.collections = pkg.restore_collections()?;
    extras.next_collection_id = sections::collections::next_collection_id_from(&extras.collections);
    extras.sketch_settings = SketchCodec::restore_sketch_settings(&pkg.raw)?;
    apply_surfacing_sections(pkg, extras)
}

fn apply_surfacing_sections(
    pkg: &PartPackage,
    extras: &mut PartExtras,
) -> Result<(), PackageCodecError> {
    extras.locators = pkg.restore_locators()?;
    extras.hidden_blend_points = pkg.restore_hidden_blend_points()?;
    extras.object_pivots = pkg.restore_object_pivots()?;
    extras.dynamic_section = pkg.restore_dynamic_section()?;
    pkg.restore_scene_lists(extras)
}

fn apply_meta_sections(
    meta: metadata::RestoredBaseMetadata,
    preserved: RawDocumentPackage,
    extras: &mut PartExtras,
) {
    extras.preview_picture = meta.preview_picture;
    extras.preview_picture_raw = meta.preview_picture_raw;
    extras.preserved_package = Some(preserved);
}

#[derive(Default)]
struct DecodedSketches {
    sketches: oblikovati_sketch::DocumentSketches,
    dimension_names: oblikovati_sketch::SketchDimensionNameReservations,
    /// The highest identity of a sketch or an entity.
    high_water: u64,
}

fn decode_sketches_compat(
    package: &RawDocumentPackage,
) -> Result<DecodedSketches, PackageCodecError> {
    if has_legacy_go_sketches(package) && !has_section(package, "planarSketches") {
        return Ok(DecodedSketches::default());
    }
    let restored = SketchCodec::restore_sketches(package)?;
    let sketch = restored.sketch_ids.high_water();
    Ok(DecodedSketches {
        high_water: sketch.max(restored.entity_ids.high_water()),
        sketches: restored.sketches,
        dimension_names: restored.dimension_names,
    })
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
    let live = collect_live_ids(sketches, features);
    let mark = live
        .last()
        .copied()
        .unwrap_or(0)
        .max(param_ids.high_water())
        .max(high_water);
    let doc_id = DocumentId::new(1).map_err(|e| PackageCodecError::new(e.to_string()))?;
    let mut base = DocumentBase::new(doc_id, package.manifest().display_name.clone());
    *base.reservations_mut() = RecipeIdAllocator::restore(Some(mark), &live)
        .map_err(|e| PackageCodecError::new(e.to_string()))?;
    Ok(base)
}

fn collect_live_ids(
    sketches: &oblikovati_sketch::DocumentSketches,
    features: &FeatureSequence<PartFeatureDefinition>,
) -> Vec<u64> {
    let mut live = sketches.sketch_ids();
    live.extend(sketches.entity_ids());
    live.extend(features.features().iter().map(|f| f.id().0));
    live.sort_unstable();
    live.dedup();
    live
}
