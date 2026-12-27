// SPDX-License-Identifier: GPL-2.0-only
//! Headless wire service for materials, appearances, assignments, and color schemes.

mod assignment_request;
mod color_schemes;
mod prepare;
pub(crate) use prepare::asset_slug;
mod queries;

use crate::assets::{
    AppearanceAsset, BuiltinAssetCatalog, DocumentAssets, MaterialAsset, ProjectAssetLibrary,
    ScopedAssets,
};
use assignment_request::AssignmentChange;
use oblikovati_api::{
    Error,
    contract::{Appearance, Material},
    types::AssetSource,
    wire::*,
};
use oblikovati_command_core::ColorSchemeRegistry;
use serde::{Serialize, de::DeserializeOwned};

pub(super) const ASSET_QUERY_METHODS: [&str; 4] = [
    METHOD_MATERIALS_LIST,
    METHOD_MATERIALS_GET,
    METHOD_APPEARANCES_LIST,
    METHOD_APPEARANCES_GET,
];

pub(super) const ASSET_COMMAND_METHODS: [&str; 4] = [
    METHOD_MATERIALS_CREATE,
    METHOD_MATERIALS_UPDATE,
    METHOD_APPEARANCES_CREATE,
    METHOD_APPEARANCES_UPDATE,
];

pub(super) const ASSET_ASSIGNMENT_METHODS: [&str; 2] =
    [METHOD_MODEL_ASSIGN_MATERIAL, METHOD_MODEL_ASSIGN_APPEARANCE];

/// Prepared material or appearance edit awaiting project persistence or document history commit.
#[derive(Clone, Debug, PartialEq)]
pub enum AssetChange {
    Material(MaterialAsset),
    Appearance(AppearanceAsset),
}

impl AssetChange {
    /// Encode the canonical wire response for this prepared asset change.
    pub fn response(&self) -> Result<Vec<u8>, Error> {
        match self {
            Self::Material(asset) => queries::material_response(asset),
            Self::Appearance(asset) => encode(&asset.info()),
        }
    }

    /// Return the owning scope (`builtin`, `project`, or `document`) of this asset change.
    pub fn source(&self) -> AssetSource {
        match self {
            Self::Material(asset) => asset.source(),
            Self::Appearance(asset) => asset.source(),
        }
    }
}

/// Cohesive wire service owned by `oblikovati-assets`.
pub struct AssetWireService;

impl AssetWireService {
    pub const QUERY_METHODS: [&'static str; 4] = ASSET_QUERY_METHODS;
    pub const COMMAND_METHODS: [&'static str; 4] = ASSET_COMMAND_METHODS;
    pub const ASSIGNMENT_METHODS: [&'static str; 2] = ASSET_ASSIGNMENT_METHODS;
    pub const COLOR_SCHEME_METHODS: [&'static str; 3] = color_schemes::COLOR_SCHEME_METHODS;

    /// Validate that `method` and `request` form a supported asset query before catalog access.
    pub fn validate_query(method: &str, request: &[u8]) -> Result<(), Error> {
        queries::classify_query(method, request)
    }

    /// Execute one read-only material or appearance query across document, project, and built-in scopes.
    pub fn query(
        assets: &DocumentAssets,
        project: &ProjectAssetLibrary,
        catalog: &BuiltinAssetCatalog,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        let (materials, appearances) = scoped_views(assets, project, catalog);
        queries::query(&materials, &appearances, method, request)
    }

    /// Encode one canonical `MaterialInfo` response with resolved isotropy class.
    pub fn material_response(asset: &MaterialAsset) -> Result<Vec<u8>, Error> {
        queries::material_response(asset)
    }

    /// Prepare one material or appearance create/update command across document, project, and built-in scopes.
    pub fn prepare_command(
        assets: &DocumentAssets,
        project: &ProjectAssetLibrary,
        catalog: &BuiltinAssetCatalog,
        method: &str,
        request: &[u8],
    ) -> Result<AssetChange, Error> {
        let (materials, appearances) = scoped_views(assets, project, catalog);
        prepare::command(&materials, &appearances, method, request)
    }

    /// Parse, verify entity topology via callback `(key_bytes, is_face)`, and compute updated [`DocumentAssets`].
    pub fn prepare_assignment(
        assets: &DocumentAssets,
        project: &ProjectAssetLibrary,
        catalog: &BuiltinAssetCatalog,
        method: &str,
        encoded: &[u8],
        mut verify_entity: impl FnMut(&[u8], bool) -> Result<(), Error>,
    ) -> Result<DocumentAssets, Error> {
        let change = assignment_request::parse(method, encoded)?;
        if let Some((key, is_face)) = change.entity_key()? {
            verify_entity(&key, is_face)?;
        }
        apply_assignment_change(assets, project, catalog, &change)
    }

    /// Execute one application color-scheme wire method directly against `registry`.
    pub fn apply_color_scheme(
        registry: &mut ColorSchemeRegistry,
        method: &str,
        request: &[u8],
    ) -> Result<Vec<u8>, Error> {
        color_schemes::apply(registry, method, request)
    }
}

type ScopedPair<'a> = (
    ScopedAssets<'a, MaterialAsset>,
    ScopedAssets<'a, AppearanceAsset>,
);

fn scoped_views<'a>(
    a: &'a DocumentAssets,
    p: &'a ProjectAssetLibrary,
    c: &'a BuiltinAssetCatalog,
) -> ScopedPair<'a> {
    let mats = ScopedAssets {
        document: a.materials(),
        project: p.materials(),
        builtin: c.materials(),
    };
    let apps = ScopedAssets {
        document: a.appearances(),
        project: p.appearances(),
        builtin: c.appearances(),
    };
    (mats, apps)
}

fn apply_assignment_change(
    assets: &DocumentAssets,
    project: &ProjectAssetLibrary,
    catalog: &BuiltinAssetCatalog,
    change: &AssignmentChange,
) -> Result<DocumentAssets, Error> {
    match change {
        AssignmentChange::Material(target, id) => {
            assets.with_material_assignment(project, catalog, target, id)
        }
        AssignmentChange::Appearance(target, id) => {
            assets.with_appearance_assignment(project, catalog, target, id)
        }
    }
    .map_err(Error)
}

pub(super) fn encode<T: Serialize>(value: &T) -> Result<Vec<u8>, Error> {
    serde_json::to_vec(value).map_err(|error| Error(format!("encode response: {error}")))
}

pub(super) fn decode<T: DeserializeOwned>(method: &str, bytes: &[u8]) -> Result<T, Error> {
    let payload = if bytes.is_empty() { b"{}" } else { bytes };
    serde_json::from_slice(payload).map_err(|error| Error(format!("{method}: {error}")))
}
