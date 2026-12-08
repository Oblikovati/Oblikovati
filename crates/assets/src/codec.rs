// SPDX-License-Identifier: GPL-2.0-only
//! Private `.opd` asset section codec, embedded builtin catalog loader, and project YAML storage.

use crate::{
    assets::{BuiltinAssetCatalog, DocumentAssets, ProjectAssetLibrary},
    package_codec,
    storage_assets::{self, CatalogSource, ProjectAssetFamily},
};
use oblikovati_storage::{AtomicFiles, PackageCodecError, PackageFileReader, RawDocumentPackage};
use std::path::Path;

/// Cohesive codec facade owned by `oblikovati-assets`.
pub struct AssetCodec;

impl AssetCodec {
    /// Restore portable asset definitions and assignment intent from one `.opd` package.
    pub fn restore_assets(
        package: &RawDocumentPackage,
    ) -> Result<DocumentAssets, PackageCodecError> {
        package_codec::restore_assets(package)
    }

    /// Capture asset definitions and assignments into an `.opd` package without dropping other sections.
    pub fn with_assets(
        package: &RawDocumentPackage,
        assets: &DocumentAssets,
    ) -> Result<RawDocumentPackage, PackageCodecError> {
        package_codec::with_assets(package, assets)
    }

    /// Decode the embedded built-in material and appearance catalog.
    pub fn load_builtin_catalog() -> Result<BuiltinAssetCatalog, String> {
        storage_assets::load_builtin_catalog()
    }

    /// Decode an injected `(name, text)` built-in catalog in caller order.
    pub fn decode_catalog_sources(sources: &[(&str, &str)]) -> Result<BuiltinAssetCatalog, String> {
        let mapped: Vec<CatalogSource<'_>> = sources
            .iter()
            .map(|&(name, text)| CatalogSource { name, text })
            .collect();
        storage_assets::decode_catalog_sources(&mapped)
    }

    /// Load a project's `materials.yaml` and `appearances.yaml` files through an injected reader.
    pub fn load_project_asset_library(
        directory: Option<&Path>,
        reader: &mut dyn PackageFileReader,
    ) -> Result<ProjectAssetLibrary, String> {
        storage_assets::load_project_asset_library(directory, reader)
    }

    /// Atomically persist an edited project `materials.yaml` library.
    pub fn persist_project_materials<F: PackageFileReader + AtomicFiles>(
        directory: &Path,
        before: &ProjectAssetLibrary,
        after: &ProjectAssetLibrary,
        files: &mut F,
    ) -> Result<(), String> {
        storage_assets::persist_project_asset_family(
            directory,
            ProjectAssetFamily::Material,
            before,
            after,
            files,
        )
    }

    /// Atomically persist an edited project `appearances.yaml` library.
    pub fn persist_project_appearances<F: PackageFileReader + AtomicFiles>(
        directory: &Path,
        before: &ProjectAssetLibrary,
        after: &ProjectAssetLibrary,
        files: &mut F,
    ) -> Result<(), String> {
        storage_assets::persist_project_asset_family(
            directory,
            ProjectAssetFamily::Appearance,
            before,
            after,
            files,
        )
    }
}
