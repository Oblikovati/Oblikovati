// SPDX-License-Identifier: GPL-2.0-only
//! Backward-compatible `.opd`/`.obk` package codec for [`AssemblyDocument`].

use crate::{
    assembly::AssemblyOccurrenceRecipe,
    document::{AssemblyDocument, OccurrenceAssetOverride, RestoredAssemblyFields},
    express::{ASSEMBLY_VIEW_SECTION, SavedAssemblyView, require_sha256},
};
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_assets::AssetCodec;
use oblikovati_foundation::{
    Document, DocumentBase, DocumentId, DocumentKind, DomainError, RecipeDigest,
};
use oblikovati_parameters::ParameterCodec;
use oblikovati_sketch::SketchCodec;
use oblikovati_storage::{RawDocumentPackage, read_document_properties, write_document_properties};
use serde::{Deserialize, Serialize, de::DeserializeOwned};
use serde_yaml_ng::{Mapping as YamlMapping, Value as YamlValue};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct AssemblyViewEnvelope {
    content: String,
    digest: String,
}

/// Lossless `.opd`/`.obk` codec owned by the Assembly Bounded Context.
pub struct AssemblyCodec;

impl AssemblyCodec {
    /// Encode an [`AssemblyDocument`] into a Go-compatible [`RawDocumentPackage`].
    pub fn encode(doc: &AssemblyDocument) -> Result<RawDocumentPackage, DomainError> {
        let base = doc.preserved_package().cloned().unwrap_or_else(|| {
            RawDocumentPackage::empty(
                DocumentKind::Assembly,
                doc.base().metadata().display_name.clone(),
            )
        });
        let mut pkg = write_shared_sections(&base, doc)?;
        let mut model = model_mapping(&pkg);
        write_model_fields(&mut model, doc)?;
        pkg.root_mut()
            .insert("model".into(), YamlValue::Mapping(model));
        write_exposed_properties(&mut pkg, doc)?;
        pkg.write_document_attributes(&doc.base().metadata().attributes)
            .map_err(|e| codec_err("attributes", e))?;
        pkg.write_named_views(&doc.base().metadata().named_views)
            .map_err(|e| codec_err("namedViews", e))?;
        write_express_stream(pkg, doc.express_view())
    }

    /// Decode a [`RawDocumentPackage`] into an encapsulated [`AssemblyDocument`].
    pub fn decode(
        id: DocumentId,
        pkg: &RawDocumentPackage,
    ) -> Result<AssemblyDocument, DomainError> {
        require_assembly_type(pkg)?;
        AssemblyDocument::restore(decode_restored_fields(id, pkg)?)
    }
}

fn write_exposed_properties(
    pkg: &mut RawDocumentPackage,
    doc: &AssemblyDocument,
) -> Result<(), DomainError> {
    let properties = doc
        .parameters()
        .with_exposed_properties(&doc.base().metadata().properties)
        .map_err(|e| codec_err("properties", e))?;
    write_document_properties(pkg.root_mut(), &properties).map_err(|e| codec_err("properties", e))
}

fn write_shared_sections(
    base: &RawDocumentPackage,
    doc: &AssemblyDocument,
) -> Result<RawDocumentPackage, DomainError> {
    let units = doc.parameters().units().clone();
    let mut pkg = ParameterCodec::with_parameters(base, doc.parameters(), units)
        .map_err(|e| codec_err("parameters", e))?;
    let (sk_hw, ent_hw) = sketch_high_waters(doc);
    if !doc.sketches().sketches().is_empty() || sk_hw > 0 {
        pkg = SketchCodec::with_sketches(&pkg, doc.sketches(), sk_hw, ent_hw)
            .map_err(|e| codec_err("sketches", e))?;
    }
    AssetCodec::with_assets(&pkg, doc.assets()).map_err(|e| codec_err("assets", e))
}

fn sketch_high_waters(doc: &AssemblyDocument) -> (u64, u64) {
    let sk_max = doc.sketches().sketch_ids().into_iter().max().unwrap_or(0);
    let sk_hw = sk_max.max(doc.next_sketch_id().saturating_sub(1));
    let ent_hw = doc.sketches().entity_ids().into_iter().max().unwrap_or(0);
    (sk_hw, ent_hw)
}

fn write_model_fields(model: &mut YamlMapping, doc: &AssemblyDocument) -> Result<(), DomainError> {
    write_occurrences(model, doc)?;
    write_options(model, doc.ground_first_component());
    write_asset_overrides(model, doc.occurrence_asset_overrides())?;
    write_optional_vec(model, "patterns", doc.patterns())?;
    write_optional_vec(model, "relationships", doc.relationships())?;
    write_optional_vec(model, "joints", doc.joints())?;
    crate::wire_state_codec::write(model, doc.wire_state())
}

fn require_assembly_type(pkg: &RawDocumentPackage) -> Result<(), DomainError> {
    if pkg.manifest().document_type != DOCUMENT_ASSEMBLY.0 {
        return Err(codec_err(
            "documentType",
            format!("assembly ({})", DOCUMENT_ASSEMBLY.0),
        ));
    }
    Ok(())
}

struct DecodedShared {
    parameters: oblikovati_parameters::ParameterSheet,
    sketches: oblikovati_sketch::DocumentSketches,
    next_sketch_id: u64,
    assets: oblikovati_assets::DocumentAssets,
}

struct DecodedModel {
    occurrences: Vec<AssemblyOccurrenceRecipe>,
    occurrence_high_water: u64,
    ground_first_component: bool,
    patterns: Vec<crate::assembly_pattern::AssemblyPatternRecipe>,
    relationships: Vec<crate::assembly::AssemblyRelationshipRecipe>,
    joints: Vec<crate::assembly_joint::AssemblyJointRecipe>,
    wire_state: crate::document_ops::AssemblyWireState,
    occurrence_assets: BTreeMap<u64, OccurrenceAssetOverride>,
}

fn decode_restored_fields(
    id: DocumentId,
    pkg: &RawDocumentPackage,
) -> Result<RestoredAssemblyFields, DomainError> {
    let m = decode_model_sections(&model_mapping(pkg))?;
    let s = decode_shared_sections(pkg)?;
    let mut base = restored_base(id, pkg)?;
    s.parameters
        .remove_exposed_properties(&mut base.metadata_mut().properties);
    let mut fields = build_restored_fields(base, m, s);
    fields.express_view = read_express_stream(pkg)?;
    fields.preserved_package = Some(pkg.clone());
    Ok(fields)
}

fn restored_base(id: DocumentId, pkg: &RawDocumentPackage) -> Result<DocumentBase, DomainError> {
    let mut base = DocumentBase::new(id, pkg.manifest().display_name.clone());
    base.metadata_mut().properties =
        read_document_properties(pkg).map_err(|e| codec_err("properties", e))?;
    base.metadata_mut().attributes = pkg
        .read_document_attributes()
        .map_err(|e| codec_err("attributes", e))?;
    base.metadata_mut().named_views = pkg
        .read_named_views()
        .map_err(|e| codec_err("namedViews", e))?;
    base.mark_clean();
    Ok(base)
}

fn decode_model_sections(model: &YamlMapping) -> Result<DecodedModel, DomainError> {
    let mut occurrences = read_occurrences(model)?;
    let occurrence_high_water = apply_saved_ids(model, &mut occurrences)?;
    Ok(DecodedModel {
        occurrences,
        occurrence_high_water,
        ground_first_component: read_ground_first(model)?,
        patterns: read_optional_vec(model, "patterns")?,
        relationships: read_optional_vec(model, "relationships")?,
        joints: read_optional_vec(model, "joints")?,
        wire_state: read_wire_state(model)?,
        occurrence_assets: read_asset_overrides(model)?,
    })
}

type Fields = RestoredAssemblyFields;

fn build_restored_fields(b: DocumentBase, m: DecodedModel, s: DecodedShared) -> Fields {
    Fields {
        base: b,
        occurrences: m.occurrences,
        occurrence_high_water: m.occurrence_high_water,
        ground_first_component: m.ground_first_component,
        patterns: m.patterns,
        relationships: m.relationships,
        joints: m.joints,
        wire_state: m.wire_state,
        parameters: s.parameters,
        sketches: s.sketches,
        next_sketch_id: s.next_sketch_id,
        assets: s.assets,
        express_view: None,
        occurrence_assets: m.occurrence_assets,
        preserved_package: None,
    }
}

fn decode_shared_sections(pkg: &RawDocumentPackage) -> Result<DecodedShared, DomainError> {
    let params =
        ParameterCodec::restore_document_parameters(pkg).map_err(|e| codec_err("parameters", e))?;
    let sk = SketchCodec::restore_sketches(pkg).map_err(|e| codec_err("sketches", e))?;
    let assets = AssetCodec::restore_assets(pkg).map_err(|e| codec_err("assets", e))?;
    Ok(DecodedShared {
        parameters: params.parameters,
        next_sketch_id: sk.sketch_ids.high_water() + 1,
        sketches: sk.sketches,
        assets,
    })
}

fn model_mapping(pkg: &RawDocumentPackage) -> YamlMapping {
    pkg.root()
        .get("model")
        .and_then(YamlValue::as_mapping)
        .cloned()
        .unwrap_or_default()
}

fn write_occurrences(model: &mut YamlMapping, doc: &AssemblyDocument) -> Result<(), DomainError> {
    let occs =
        serde_yaml_ng::to_value(doc.occurrences()).map_err(|e| codec_err("occurrences", e))?;
    let ids: Vec<u64> = doc.occurrences().iter().map(|r| r.session_id).collect();
    let encoded_ids = serde_yaml_ng::to_value(&ids).map_err(|e| codec_err("occurrenceIds", e))?;
    model.insert("occurrences".into(), occs);
    model.insert("occurrenceIds".into(), encoded_ids);
    model.insert(
        "occurrenceHighWater".into(),
        doc.occurrence_high_water().into(),
    );
    Ok(())
}

fn write_options(model: &mut YamlMapping, ground_first: bool) {
    let mut opts = model
        .get("options")
        .and_then(YamlValue::as_mapping)
        .cloned()
        .unwrap_or_default();
    opts.insert(
        "placeAndGroundFirstComponentAtOrigin".into(),
        ground_first.into(),
    );
    model.insert("options".into(), YamlValue::Mapping(opts));
}

fn write_asset_overrides(
    model: &mut YamlMapping,
    overrides: &BTreeMap<u64, OccurrenceAssetOverride>,
) -> Result<(), DomainError> {
    if overrides.is_empty() {
        model.remove("occurrenceAssetOverrides");
        return Ok(());
    }
    let val = serde_yaml_ng::to_value(overrides).map_err(|e| codec_err("assetOverrides", e))?;
    model.insert("occurrenceAssetOverrides".into(), val);
    Ok(())
}

fn write_optional_vec<T: Serialize>(
    model: &mut YamlMapping,
    key: &str,
    items: &[T],
) -> Result<(), DomainError> {
    if items.is_empty() {
        model.remove(key);
        return Ok(());
    }
    let val = serde_yaml_ng::to_value(items).map_err(|e| codec_err(key, e))?;
    model.insert(key.into(), val);
    Ok(())
}

fn read_optional_vec<T: DeserializeOwned>(
    model: &YamlMapping,
    key: &str,
) -> Result<Vec<T>, DomainError> {
    let Some(val) = model.get(key).filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    serde_yaml_ng::from_value(val.clone()).map_err(|e| codec_err(key, e))
}

fn write_express_stream(
    pkg: RawDocumentPackage,
    view: Option<&SavedAssemblyView>,
) -> Result<RawDocumentPackage, DomainError> {
    let Some(view) = view else {
        return Ok(pkg.without_stream(ASSEMBLY_VIEW_SECTION));
    };
    view.validate_content()?;
    let (content, digest) = view.content_digest()?;
    let env = serde_yaml_ng::to_string(&AssemblyViewEnvelope { content, digest })
        .map_err(|e| codec_err("expressView", e))?;
    Ok(pkg.with_stream(ASSEMBLY_VIEW_SECTION, env.as_bytes()))
}

fn read_occurrences(model: &YamlMapping) -> Result<Vec<AssemblyOccurrenceRecipe>, DomainError> {
    let Some(val) = model.get("occurrences").filter(|v| !v.is_null()) else {
        return Ok(Vec::new());
    };
    let rows: Vec<AssemblyOccurrenceRecipe> =
        serde_yaml_ng::from_value(val.clone()).map_err(|e| codec_err("occurrences", e))?;
    for row in &rows {
        row.validate().map_err(|e| codec_err("occurrence", e))?;
    }
    Ok(rows)
}

fn apply_saved_ids(
    model: &YamlMapping,
    rows: &mut [AssemblyOccurrenceRecipe],
) -> Result<u64, DomainError> {
    let mark = saved_high_water(model);
    let Some(raw_ids) = model.get("occurrenceIds").filter(|v| !v.is_null()) else {
        return Ok(mark);
    };
    let ids: Vec<u64> =
        serde_yaml_ng::from_value(raw_ids.clone()).map_err(|e| codec_err("occurrenceIds", e))?;
    if ids.len() != rows.len() {
        return Err(codec_err("occurrenceIds", "one session id per occurrence"));
    }
    rows.iter_mut()
        .zip(ids)
        .for_each(|(r, id)| r.session_id = id);
    Ok(mark)
}

fn saved_high_water(model: &YamlMapping) -> u64 {
    model
        .get("occurrenceHighWater")
        .and_then(YamlValue::as_u64)
        .unwrap_or(0)
}

fn read_ground_first(model: &YamlMapping) -> Result<bool, DomainError> {
    let Some(opts) = model.get("options").filter(|v| !v.is_null()) else {
        return Ok(true);
    };
    let map = opts
        .as_mapping()
        .ok_or_else(|| codec_err("options", "YAML mapping"))?;
    let Some(flag) = map.get("placeAndGroundFirstComponentAtOrigin") else {
        return Ok(false);
    };
    flag.as_bool()
        .ok_or_else(|| codec_err("groundFirst", "boolean"))
}

/// The option for the first component has its own key, which the Go application also reads.
fn read_wire_state(
    model: &YamlMapping,
) -> Result<crate::document_ops::AssemblyWireState, DomainError> {
    let mut state = crate::wire_state_codec::read(model)?;
    state.options.place_and_ground_first_component_at_origin = read_ground_first(model)?;
    Ok(state)
}

fn read_asset_overrides(
    model: &YamlMapping,
) -> Result<BTreeMap<u64, OccurrenceAssetOverride>, DomainError> {
    let Some(val) = model
        .get("occurrenceAssetOverrides")
        .filter(|v| !v.is_null())
    else {
        return Ok(BTreeMap::new());
    };
    serde_yaml_ng::from_value(val.clone()).map_err(|e| codec_err("assetOverrides", e))
}

fn read_express_stream(pkg: &RawDocumentPackage) -> Result<Option<SavedAssemblyView>, DomainError> {
    let Some(bytes) = pkg.streams().get(ASSEMBLY_VIEW_SECTION) else {
        return Ok(None);
    };
    let env: AssemblyViewEnvelope =
        serde_yaml_ng::from_slice(bytes).map_err(|e| codec_err("expressEnvelope", e))?;
    require_sha256("expressDigest", &env.digest)?;
    let actual = RecipeDigest::of_recipe(env.content.as_bytes()).to_string();
    if actual != env.digest {
        return Err(codec_err(
            "expressDigest",
            format!("digest matching {actual}"),
        ));
    }
    let view: SavedAssemblyView =
        serde_yaml_ng::from_str(&env.content).map_err(|e| codec_err("expressView", e))?;
    view.validate_content()?;
    Ok(Some(view))
}

fn codec_err(subject: &str, detail: impl std::fmt::Display) -> DomainError {
    DomainError::Validation {
        subject: format!("assembly.codec.{subject}"),
        expected: detail.to_string(),
    }
}
