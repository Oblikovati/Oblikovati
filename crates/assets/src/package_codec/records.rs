// SPDX-License-Identifier: GPL-2.0-only
use super::assignments::AssignmentRecipe;
use crate::assets::{
    AppearanceAsset, AppearanceMetadata, DocumentAssets, MaterialAsset, MaterialMetadata,
};
use crate::surface::OlderSettings;
use oblikovati_api::{
    types::ASSET_DOCUMENT,
    wire::{AppearanceInfo, MaterialInfo},
};
use serde::{Deserialize, Serialize};
use serde_yaml_ng::{Mapping, Value};
use std::collections::{BTreeMap, BTreeSet};
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct AssetRecipe {
    #[serde(deserialize_with = "null_record")]
    pub appearances: Vec<Value>,
    #[serde(
        rename = "appearanceMetadata",
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "null_record"
    )]
    pub appearance_metadata: BTreeMap<String, AppearanceRecord>,
    #[serde(deserialize_with = "null_record")]
    pub materials: Vec<Value>,
    #[serde(
        rename = "materialMetadata",
        skip_serializing_if = "BTreeMap::is_empty",
        deserialize_with = "null_record"
    )]
    pub material_metadata: BTreeMap<String, MaterialMetadata>,
    pub assignments: Option<AssignmentRecipe>,
}
/// The metadata of one appearance, with the settings of older versions for the reader.
#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub(super) struct AppearanceRecord {
    #[serde(flatten)]
    metadata: AppearanceMetadata,
    #[serde(flatten, skip_serializing)]
    older: OlderSettings,
}
impl AppearanceRecord {
    fn new(metadata: &AppearanceMetadata) -> Self {
        Self {
            metadata: metadata.clone(),
            older: OlderSettings::default(),
        }
    }
    fn metadata(&self, assets: &DocumentAssets, id: &str) -> Result<AppearanceMetadata, String> {
        let mut metadata = self.metadata.clone();
        let owner = assets.appearances().get(id);
        if let (None, Some(owner)) = (&metadata.surface, owner) {
            metadata.surface = self.older.upgrade(&owner.info())?;
        }
        Ok(metadata)
    }
}
impl AssetRecipe {
    /// Restore embedded document assets, metadata, and assignments from this recipe.
    pub fn restore(&self, schema: u32) -> Result<DocumentAssets, String> {
        let mut assets = DocumentAssets::default();
        for asset in decode_material_definitions(&self.materials, ASSET_DOCUMENT)? {
            assets.embed_material(&asset)?;
        }
        for asset in decode_appearance_definitions(&self.appearances, ASSET_DOCUMENT)? {
            assets.embed_appearance(&asset)?;
        }
        for (id, record) in &self.appearance_metadata {
            let metadata = record.metadata(&assets, id)?;
            assets.set_appearance_metadata(id, metadata)?;
        }
        for (id, metadata) in &self.material_metadata {
            assets.set_material_metadata(id, metadata.clone())?;
        }
        if let Some(assignments) = &self.assignments {
            assets.assignments = assignments.restore(schema)?;
        }
        Ok(assets)
    }

    /// Capture embedded document assets, metadata, and assignments into a recipe.
    pub fn capture(assets: &DocumentAssets) -> Result<Self, String> {
        Ok(Self {
            materials: capture_records(assets.materials().ordered().map(|a| a.info()), true)?,
            appearances: capture_records(assets.appearances().ordered().map(|a| a.info()), false)?,
            appearance_metadata: assets
                .appearance_metadata_entries()
                .map(|(id, metadata)| (id.to_owned(), AppearanceRecord::new(metadata)))
                .collect(),
            material_metadata: assets
                .material_metadata_entries()
                .map(|(id, metadata)| (id.to_owned(), metadata.clone()))
                .collect(),
            assignments: Some(AssignmentRecipe::capture(&assets.assignments)?),
        })
    }
}

fn capture_records<T: Serialize>(
    items: impl Iterator<Item = T>,
    material: bool,
) -> Result<Vec<Value>, String> {
    items.map(|info| stored_record(&info, material)).collect()
}

const MATERIAL_FIELD_ALIASES: &[(&str, &str)] = &[
    ("name", "displayName"),
    ("appearance", "appearanceId"),
    ("isotropy", "isotropyClass"),
    ("orthotropic", "anisotropic"),
];

pub(crate) fn decode_material_definitions(
    records: &[Value],
    source: oblikovati_api::types::AssetSource,
) -> Result<Vec<MaterialAsset>, String> {
    let mut decoded = Vec::new();
    let mut seen = BTreeSet::new();
    for record in records {
        let info: MaterialInfo = crate::storage_assets::stored_asset_record(
            "document materials",
            record.clone(),
            MATERIAL_FIELD_ALIASES,
            source.clone(),
        )?;
        require_unique_asset(&mut seen, &info.id)?;
        decoded.push(MaterialAsset::from_info(info)?);
    }
    Ok(decoded)
}
pub(crate) fn decode_appearance_definitions(
    records: &[Value],
    source: oblikovati_api::types::AssetSource,
) -> Result<Vec<AppearanceAsset>, String> {
    let mut decoded = Vec::new();
    let mut seen = BTreeSet::new();
    for record in records {
        let info: AppearanceInfo = crate::storage_assets::stored_appearance_record(
            "document appearances",
            record.clone(),
            source.clone(),
        )?;
        require_unique_asset(&mut seen, &info.id)?;
        decoded.push(AppearanceAsset::from_info(info)?);
    }
    Ok(decoded)
}
fn require_unique_asset(seen: &mut BTreeSet<String>, id: &str) -> Result<(), String> {
    if !seen.insert(id.into()) {
        return Err(format!(
            "embedded asset {id:?}: expected a unique identity within its asset family"
        ));
    }
    Ok(())
}
pub(crate) fn stored_record<T: Serialize>(record: &T, material: bool) -> Result<Value, String> {
    let value = serde_yaml_ng::to_value(record).map_err(|cause| cause.to_string())?;
    let mut fields = value
        .as_mapping()
        .cloned()
        .ok_or_else(|| format!("asset {value:?}: expected a typed record mapping"))?;
    fields.remove("source");
    rename_stored_field(&mut fields, "displayName", "name");
    if material {
        rename_material_fields(&mut fields);
    }
    Ok(Value::Mapping(fields))
}
fn rename_material_fields(fields: &mut Mapping) {
    for (api, stored) in [
        ("appearanceId", "appearance"),
        ("isotropyClass", "isotropy"),
        ("anisotropic", "orthotropic"),
    ] {
        rename_stored_field(fields, api, stored);
    }
}
fn rename_stored_field(fields: &mut Mapping, api: &str, stored: &str) {
    if let Some(value) = fields.remove(api) {
        fields.insert(stored.into(), value);
    }
}

pub(super) fn null_record<'de, T: Deserialize<'de> + Default, D: serde::Deserializer<'de>>(
    deserializer: D,
) -> Result<T, D::Error> {
    Option::<T>::deserialize(deserializer).map(Option::unwrap_or_default)
}
