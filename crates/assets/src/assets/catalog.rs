// SPDX-License-Identifier: GPL-2.0-only
use super::catalog_validation::{validate_builtin_appearance, validate_builtin_material};
use super::{AppearanceAsset, AssetCollection, MaterialAsset};
/// Stable neutral ID from the Go material subsystem; not a renderer's guessed color.
pub const DEFAULT_APPEARANCE_ID: &str = "default";
/// Complete immutable shipped assets, admitted together so missing links never escape.
#[derive(Clone, Debug)]
pub struct BuiltinAssetCatalog {
    materials: AssetCollection<MaterialAsset>,
    appearances: AssetCollection<AppearanceAsset>,
    categories: [std::collections::BTreeMap<String, &'static str>; 2],
}
impl BuiltinAssetCatalog {
    /// Stable neutral appearance ID from the material subsystem.
    pub const DEFAULT_APPEARANCE_ID: &'static str = DEFAULT_APPEARANCE_ID;

    /// Admit one complete catalog or refuse it; example: `BuiltinAssetCatalog::from_records(materials, appearances)?`.
    pub fn from_records(
        materials: Vec<MaterialAsset>,
        appearances: Vec<AppearanceAsset>,
    ) -> Result<Self, String> {
        for asset in &materials {
            validate_builtin_material(asset)?;
        }
        for asset in &appearances {
            validate_builtin_appearance(asset)?;
        }
        let result = Self {
            materials: AssetCollection::from_unique(materials)?,
            appearances: AssetCollection::from_unique(appearances)?,
            categories: Default::default(),
        };
        result.require_catalog_links()?;
        Ok(result)
    }
    /// Borrow physical snapshots for resolution; example: `catalog.materials().get("steel")`.
    pub fn materials(&self) -> &AssetCollection<MaterialAsset> {
        &self.materials
    }
    /// Borrow visual snapshots for resolution; example: `catalog.appearances().get("default")`.
    pub fn appearances(&self) -> &AssetCollection<AppearanceAsset> {
        &self.appearances
    }
    /// Retain browse categories from the shipped source groups.
    pub fn with_categories(
        mut self,
        materials: std::collections::BTreeMap<String, &'static str>,
        appearances: std::collections::BTreeMap<String, &'static str>,
    ) -> Self {
        self.categories = [materials, appearances];
        self
    }
    /// Look up a material's shipped catalog group.
    pub fn material_category(&self, id: &str) -> Option<&'static str> {
        self.categories[0].get(id).copied()
    }
    /// Look up an appearance's shipped catalog group.
    pub fn appearance_category(&self, id: &str) -> Option<&'static str> {
        self.categories[1].get(id).copied()
    }
    fn require_catalog_links(&self) -> Result<(), String> {
        if self.appearances.get(DEFAULT_APPEARANCE_ID).is_none() {
            return Err(format!(
                "catalog appearance {DEFAULT_APPEARANCE_ID:?}: expected the neutral shipped asset"
            ));
        }
        for asset in self.materials.ordered() {
            require_material_appearance(asset, &self.appearances)?;
        }
        Ok(())
    }
}
fn require_material_appearance(
    asset: &MaterialAsset,
    appearances: &AssetCollection<AppearanceAsset>,
) -> Result<(), String> {
    use oblikovati_api::contract::Material;
    if appearances.get(&asset.appearance_id()).is_none() {
        return Err(format!(
            "catalog material {:?} appearance {:?}: expected a shipped appearance identity",
            asset.id(),
            asset.appearance_id()
        ));
    }
    Ok(())
}
