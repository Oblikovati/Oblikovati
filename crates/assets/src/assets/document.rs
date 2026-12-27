// SPDX-License-Identifier: GPL-2.0-only
mod assign;
mod material_metadata;
use super::{AppearanceAsset, AssetAssignments, AssetCollection, MaterialAsset};
pub use assign::{AppearanceAssignmentTarget, MaterialAssignmentTarget};
pub use material_metadata::{MaterialMetadata, MaterialType};
use oblikovati_api::{
    contract::{Appearance, Material},
    types::{ASSET_BUILTIN, ASSET_DOCUMENT},
};
/// Application-owned information and editor settings for one document appearance.
#[derive(Clone, Debug, Default, PartialEq, serde::Deserialize, serde::Serialize)]
#[serde(default)]
pub struct AppearanceMetadata {
    pub description: String,
    pub keywords: String,
    /// The settings of the Appearance Editor; an appearance from a library has none.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub surface: Option<crate::surface::SurfaceDefinition>,
}

/// A portable document owns asset snapshots and assignment intent together.
#[derive(Clone, Debug, Default)]
pub struct DocumentAssets {
    materials: AssetCollection<MaterialAsset>,
    appearances: AssetCollection<AppearanceAsset>,
    appearance_metadata: std::collections::BTreeMap<String, AppearanceMetadata>,
    material_metadata: std::collections::BTreeMap<String, MaterialMetadata>,
    pub assignments: AssetAssignments,
}
impl DocumentAssets {
    /// Embed an independent non-builtin physical definition; example: `assets.embed_material(&material)?`.
    pub fn embed_material(&mut self, asset: &MaterialAsset) -> Result<bool, String> {
        if asset.source() == ASSET_BUILTIN {
            return Ok(false);
        }
        let mut record = asset.info();
        record.source = ASSET_DOCUMENT.0.into_owned();
        self.materials.insert(MaterialAsset::from_info(record)?);
        Ok(true)
    }
    /// Embed an independent non-builtin visual definition; example: `assets.embed_appearance(&appearance)?`.
    pub fn embed_appearance(&mut self, asset: &AppearanceAsset) -> Result<bool, String> {
        if asset.source() == ASSET_BUILTIN {
            return Ok(false);
        }
        let mut record = asset.info();
        record.source = ASSET_DOCUMENT.0.into_owned();
        self.appearances.insert(AppearanceAsset::from_info(record)?);
        Ok(true)
    }
    /// Borrow document physical definitions; example: `assets.materials().get(id)`.
    pub fn materials(&self) -> &AssetCollection<MaterialAsset> {
        &self.materials
    }
    /// Borrow document visual definitions; example: `assets.appearances().get(id)`.
    pub fn appearances(&self) -> &AssetCollection<AppearanceAsset> {
        &self.appearances
    }
    /// Read the authored information; example: `assets.appearance_metadata("custom")`.
    pub fn appearance_metadata(&self, id: &str) -> Option<&AppearanceMetadata> {
        self.appearance_metadata.get(id)
    }

    /// Iterate persisted information; example: `assets.appearance_metadata_entries().count()`.
    pub fn appearance_metadata_entries(&self) -> impl Iterator<Item = (&str, &AppearanceMetadata)> {
        self.appearance_metadata
            .iter()
            .map(|(id, metadata)| (id.as_str(), metadata))
    }

    /// The appearances of the document for a browser, each with a picture; example:
    /// `assets.appearance_rows()?`.
    pub fn appearance_rows(&self) -> Result<Vec<oblikovati_command_core::AppearanceRow>, String> {
        crate::surface::document_rows(self)
    }

    /// Add an appearance with the first settings of a kind, and give its identity; example:
    /// `assets.create_appearance("Metal")?` adds `Default Metal`.
    pub fn create_appearance(&mut self, kind: &str) -> Result<String, String> {
        crate::surface::create_appearance(self, kind)
    }

    /// Add a copy of a document appearance, and give its identity; example:
    /// `assets.duplicate_appearance("custom-steel", true)?` adds a Generic copy.
    pub fn duplicate_appearance(&mut self, id: &str, as_generic: bool) -> Result<String, String> {
        crate::surface::duplicate_appearance(self, id, as_generic)
    }

    /// Set or clear a document appearance's information; example: `assets.set_appearance_metadata(id, metadata)?`.
    pub fn set_appearance_metadata(
        &mut self,
        id: &str,
        metadata: AppearanceMetadata,
    ) -> Result<(), String> {
        self.validate_appearance_metadata(id, &metadata)?;
        if metadata == AppearanceMetadata::default() {
            self.appearance_metadata.remove(id);
        } else {
            self.appearance_metadata.insert(id.into(), metadata);
        }
        Ok(())
    }

    fn validate_appearance_metadata(
        &self,
        id: &str,
        metadata: &AppearanceMetadata,
    ) -> Result<(), String> {
        if self.appearances.get(id).is_none() {
            return Err(format!(
                "appearance {id:?}: expected a document-owned definition for its information"
            ));
        }
        if metadata.description.contains('\0') || metadata.keywords.contains('\0') {
            return Err(format!(
                "appearance {id:?}: expected description and keywords without NUL characters"
            ));
        }
        Ok(())
    }

    /// Read the authored material metadata; example: `assets.material_metadata("custom")`.
    pub fn material_metadata(&self, id: &str) -> Option<&MaterialMetadata> {
        self.material_metadata.get(id)
    }

    /// Iterate persisted material metadata; example: `assets.material_metadata_entries().count()`.
    pub fn material_metadata_entries(&self) -> impl Iterator<Item = (&str, &MaterialMetadata)> {
        self.material_metadata
            .iter()
            .map(|(id, metadata)| (id.as_str(), metadata))
    }

    /// Set or clear a document material's metadata; example: `assets.set_material_metadata(id, metadata)?`.
    pub fn set_material_metadata(
        &mut self,
        id: &str,
        metadata: MaterialMetadata,
    ) -> Result<(), String> {
        if self.materials.get(id).is_none() {
            return Err(format!(
                "material {id:?}: expected a document-owned definition for its metadata"
            ));
        }
        metadata
            .validate()
            .map_err(|cause| format!("material {id:?}: {cause}"))?;
        if metadata == MaterialMetadata::default() {
            self.material_metadata.remove(id);
        } else {
            self.material_metadata.insert(id.into(), metadata);
        }
        Ok(())
    }

    /// Test whether the document has no authored asset content; example: `assets.is_empty()` for recipe omission.
    pub fn is_empty(&self) -> bool {
        self.materials.ordered().next().is_none()
            && self.appearances.ordered().next().is_none()
            && self.assignments == AssetAssignments::default()
    }

    /// Resolve a material across document, project, and built-in scopes in precedence order.
    pub fn resolve_material<'a>(
        &'a self,
        project: &'a crate::assets::ProjectAssetLibrary,
        catalog: &'a crate::assets::BuiltinAssetCatalog,
        id: &str,
    ) -> Result<&'a MaterialAsset, String> {
        crate::assets::ScopedAssets {
            document: self.materials(),
            project: project.materials(),
            builtin: catalog.materials(),
        }
        .resolve(id)
    }

    /// Resolve a material from document or project scopes without loading the built-in catalog.
    pub fn resolve_local_material<'a>(
        &'a self,
        project: &'a crate::assets::ProjectAssetLibrary,
        id: &str,
    ) -> Option<&'a MaterialAsset> {
        self.materials
            .get(id)
            .or_else(|| project.materials().get(id))
    }

    /// Resolve an appearance across document, project, and built-in scopes in precedence order.
    pub fn resolve_appearance<'a>(
        &'a self,
        project: &'a crate::assets::ProjectAssetLibrary,
        catalog: &'a crate::assets::BuiltinAssetCatalog,
        id: &str,
    ) -> Result<&'a AppearanceAsset, String> {
        crate::assets::ScopedAssets {
            document: self.appearances(),
            project: project.appearances(),
            builtin: catalog.appearances(),
        }
        .resolve(id)
    }

    /// Resolve the effective appearance for a body (and optional face) across all scopes.
    pub fn resolve_entity_appearance<'a>(
        &'a self,
        project: &'a crate::assets::ProjectAssetLibrary,
        catalog: &'a crate::assets::BuiltinAssetCatalog,
        body: &crate::assets::AssignmentReference,
        face: Option<&crate::assets::AssignmentReference>,
    ) -> Result<&'a AppearanceAsset, String> {
        let appearances = crate::assets::ScopedAssets {
            document: self.appearances(),
            project: project.appearances(),
            builtin: catalog.appearances(),
        };
        let materials = crate::assets::ScopedAssets {
            document: self.materials(),
            project: project.materials(),
            builtin: catalog.materials(),
        };
        self.assignments
            .resolve_appearance(&appearances, &materials, body, face)
    }
}
impl PartialEq for DocumentAssets {
    fn eq(&self, other: &Self) -> bool {
        // Document definitions are a set; category display order belongs to the shared catalog.
        self.materials.ordered().eq(other.materials.ordered())
            && self.appearances.ordered().eq(other.appearances.ordered())
            && self.appearance_metadata == other.appearance_metadata
            && self.material_metadata == other.material_metadata
            && self.assignments == other.assignments
    }
}
