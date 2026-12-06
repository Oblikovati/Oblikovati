// SPDX-License-Identifier: GPL-2.0-only
//! Backward-compatible `.opd`/`.obk` package codec for [`AssemblyDocument`].

use crate::{
    assembly::AssemblyOccurrenceRecipe,
    document::{AssemblyDocument, OccurrenceAssetOverride, RestoredAssemblyFields},
    express::{ASSEMBLY_VIEW_SECTION, SavedAssemblyView, require_sha256},
};
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_foundation::{
    Document, DocumentBase, DocumentId, DocumentKind, DomainError, RecipeDigest,
};
use oblikovati_storage::RawDocumentPackage;
use serde::{Deserialize, Serialize};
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
        let mut pkg = doc.preserved_package().cloned().unwrap_or_else(|| {
            RawDocumentPackage::empty(
                DocumentKind::Assembly,
                doc.base().metadata().display_name.clone(),
            )
        });
        let mut model = model_mapping(&pkg);
        write_occurrences(&mut model, doc)?;
        write_options(&mut model, doc.ground_first_component());
        write_asset_overrides(&mut model, doc.occurrence_asset_overrides())?;
        pkg.root_mut()
            .insert("model".into(), YamlValue::Mapping(model));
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

fn require_assembly_type(pkg: &RawDocumentPackage) -> Result<(), DomainError> {
    if pkg.manifest().document_type != DOCUMENT_ASSEMBLY.0 {
        return Err(codec_err(
            "documentType",
            format!("assembly ({})", DOCUMENT_ASSEMBLY.0),
        ));
    }
    Ok(())
}

fn decode_restored_fields(
    id: DocumentId,
    pkg: &RawDocumentPackage,
) -> Result<RestoredAssemblyFields, DomainError> {
    let model = model_mapping(pkg);
    let mut occurrences = read_occurrences(&model)?;
    let occurrence_high_water = apply_saved_ids(&model, &mut occurrences)?;
    Ok(RestoredAssemblyFields {
        base: DocumentBase::new(id, pkg.manifest().display_name.clone()),
        occurrences,
        occurrence_high_water,
        ground_first_component: read_ground_first(&model)?,
        express_view: read_express_stream(pkg)?,
        occurrence_assets: read_asset_overrides(&model)?,
        preserved_package: Some(pkg.clone()),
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
