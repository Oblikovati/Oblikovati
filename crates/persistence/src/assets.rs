// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler delegation; canonical asset catalog & project storage live in `oblikovati-assets`.
use crate::{atomic::AtomicFiles, load::PackageFileReader};
use oblikovati_assets::AssetCodec;
pub use oblikovati_assets::{CatalogSource, ProjectAssetFamily};
use oblikovati_model::assets::{BuiltinAssetCatalog, ProjectAssetLibrary};
use std::path::Path;

pub fn load_builtin_catalog() -> Result<BuiltinAssetCatalog, String> {
    AssetCodec::load_builtin_catalog()
}

pub fn decode_catalog_sources(
    sources: &[CatalogSource<'_>],
) -> Result<BuiltinAssetCatalog, String> {
    AssetCodec::decode_catalog_sources(sources)
}

pub fn load_project_asset_library(
    directory: Option<&Path>,
    reader: &mut dyn PackageFileReader,
) -> Result<ProjectAssetLibrary, String> {
    AssetCodec::load_project_asset_library(directory, reader)
}

pub fn persist_project_asset_family<F: PackageFileReader + AtomicFiles>(
    directory: &Path,
    family: ProjectAssetFamily,
    before: &ProjectAssetLibrary,
    after: &ProjectAssetLibrary,
    files: &mut F,
) -> Result<(), String> {
    AssetCodec::persist_project_asset_family(directory, family, before, after, files)
}
