// SPDX-License-Identifier: GPL-2.0-only
//! Pure read-only wire queries for materials and appearances over [`ScopedAssets`].

use super::{ASSET_QUERY_METHODS, decode, encode};
use crate::assets::{AppearanceAsset, MaterialAsset, ScopedAssets};
use oblikovati_api::{Error, contract::Material, wire::*};

enum AssetQuery {
    Materials,
    Appearances,
    Material(AssetRefArgs),
    Appearance(AssetRefArgs),
}

pub(super) fn query(
    materials: &ScopedAssets<'_, MaterialAsset>,
    appearances: &ScopedAssets<'_, AppearanceAsset>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    match classify(method, request)? {
        AssetQuery::Materials => list_materials(materials),
        AssetQuery::Appearances => list_appearances(appearances),
        AssetQuery::Material(reference) => get_material(materials, reference),
        AssetQuery::Appearance(reference) => get_appearance(appearances, reference),
    }
}

pub(super) fn classify_query(method: &str, request: &[u8]) -> Result<(), Error> {
    classify(method, request).map(|_| ())
}

fn classify(method: &str, request: &[u8]) -> Result<AssetQuery, Error> {
    match method {
        METHOD_MATERIALS_LIST => Ok(AssetQuery::Materials),
        METHOD_APPEARANCES_LIST => Ok(AssetQuery::Appearances),
        METHOD_MATERIALS_GET => Ok(AssetQuery::Material(decode(method, request)?)),
        METHOD_APPEARANCES_GET => Ok(AssetQuery::Appearance(decode(method, request)?)),
        _ => Err(Error(format!(
            "asset query {method:?}: expected one of {ASSET_QUERY_METHODS:?}"
        ))),
    }
}

fn list_materials(materials: &ScopedAssets<'_, MaterialAsset>) -> Result<Vec<u8>, Error> {
    let rows = materials
        .display_order()
        .map_err(Error)?
        .into_iter()
        .map(material_info)
        .collect();
    encode(&ListMaterialsResult {
        materials: Some(rows),
    })
}

fn list_appearances(appearances: &ScopedAssets<'_, AppearanceAsset>) -> Result<Vec<u8>, Error> {
    let rows = appearances
        .display_order()
        .map_err(Error)?
        .into_iter()
        .map(|asset| asset.info())
        .collect();
    encode(&ListAppearancesResult {
        appearances: Some(rows),
    })
}

fn get_material(
    materials: &ScopedAssets<'_, MaterialAsset>,
    reference: AssetRefArgs,
) -> Result<Vec<u8>, Error> {
    material_response(materials.resolve(&reference.id).map_err(Error)?)
}

fn get_appearance(
    appearances: &ScopedAssets<'_, AppearanceAsset>,
    reference: AssetRefArgs,
) -> Result<Vec<u8>, Error> {
    encode(&appearances.resolve(&reference.id).map_err(Error)?.info())
}

pub(super) fn material_response(asset: &MaterialAsset) -> Result<Vec<u8>, Error> {
    encode(&material_info(asset))
}

fn material_info(asset: &MaterialAsset) -> MaterialInfo {
    let mut info = asset.info();
    info.isotropy_class = asset.isotropy_class().0.into_owned();
    info
}
