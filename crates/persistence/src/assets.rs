// SPDX-License-Identifier: GPL-2.0-only
//! Transitional strangler delegation; canonical asset catalog & project storage live in `oblikovati-assets`.
use crate::{atomic::AtomicFiles, load::PackageFileReader};
use oblikovati_assets::AssetCodec;
use oblikovati_model::assets::{BuiltinAssetCatalog, ProjectAssetLibrary};
use std::path::Path;

/// One YAML source entry passed to [`decode_catalog_sources`].
#[derive(Clone, Copy, Debug)]
pub struct CatalogSource<'a> {
    pub name: &'a str,
    pub text: &'a str,
}

/// Which project asset file (`materials.yaml` or `appearances.yaml`) is being persisted.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ProjectAssetFamily {
    Material,
    Appearance,
}

pub fn load_builtin_catalog() -> Result<BuiltinAssetCatalog, String> {
    AssetCodec::load_builtin_catalog()
}

pub fn decode_catalog_sources(
    sources: &[CatalogSource<'_>],
) -> Result<BuiltinAssetCatalog, String> {
    let pairs: Vec<(&str, &str)> = sources.iter().map(|s| (s.name, s.text)).collect();
    AssetCodec::decode_catalog_sources(&pairs)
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
    match family {
        ProjectAssetFamily::Material => {
            AssetCodec::persist_project_materials(directory, before, after, files)
        }
        ProjectAssetFamily::Appearance => {
            AssetCodec::persist_project_appearances(directory, before, after, files)
        }
    }
}
