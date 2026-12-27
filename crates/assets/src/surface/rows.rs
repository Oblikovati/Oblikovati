// SPDX-License-Identifier: GPL-2.0-only
//! The appearances of a document and of the libraries for the Appearance Browser.

use super::{draft::AppearanceDraft, look::Look, picture::paint, picture::unit, render};
use crate::assets::{AppearanceAsset, BuiltinAssetCatalog, DocumentAssets, ProjectAssetLibrary};
use crate::storage_assets::display_channel;
use oblikovati_command_core::{AppearanceEditing, AppearanceRow, PreviewLight, PreviewScene};

const THUMBNAIL_SIDE: u32 = 24;
const NO_CATEGORY: &str = "Uncategorized";

/// The appearances of the document, each with its picture on a ball.
pub(crate) fn of_document(assets: &DocumentAssets) -> Result<Vec<AppearanceRow>, String> {
    let known = assets.appearances().ordered();
    known.map(|asset| document_row(assets, asset)).collect()
}

fn document_row(assets: &DocumentAssets, asset: &AppearanceAsset) -> Result<AppearanceRow, String> {
    let info = asset.info();
    let draft = AppearanceDraft::open(assets, &info.id)?;
    let look = Look::of(draft.definition());
    let light = PreviewLight::default();
    Ok(AppearanceRow {
        id: info.id,
        name: info.display_name,
        kind: draft.family().into(),
        category: NO_CATEGORY.into(),
        in_document: true,
        picture: render::picture(&look, PreviewScene::Sphere, light, THUMBNAIL_SIDE),
    })
}

/// The appearances of the project library and of the supplied library.
pub(crate) fn of_libraries(
    project: &ProjectAssetLibrary,
    supplied: &BuiltinAssetCatalog,
) -> Vec<AppearanceRow> {
    let own = project.appearances().ordered();
    let own = own.map(|asset| library_row(asset, "Project"));
    let known = supplied.appearances().ordered().map(|asset| {
        let category = supplied.appearance_category(&asset.info().id);
        library_row(asset, category.unwrap_or(NO_CATEGORY))
    });
    own.chain(known).collect()
}

/// A library has hundreds of appearances, thus a row shows only the color.
fn library_row(asset: &AppearanceAsset, category: &str) -> AppearanceRow {
    let info = asset.info();
    let color = &info.base.color;
    let color = [color.r, color.g, color.b].map(|it| unit(display_channel(it)));
    AppearanceRow {
        id: info.id,
        name: info.display_name,
        kind: "Generic".into(),
        category: category.into(),
        in_document: false,
        picture: paint([1, 1], |_| color),
    }
}
