// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the Material Browser (#4429).

use super::asset_display::{RowDisplay, RowOrder};
use crate::{GuiAssetChoice, GuiAssetLibrary, GuiModelBrowser};

/// One material, with the facts that the columns show.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct MaterialRow<'a> {
    pub(super) choice: &'a GuiAssetChoice,
    pub(super) is_used: bool,
}

impl MaterialRow<'_> {
    pub(super) fn category(&self) -> &str {
        self.choice.category.unwrap_or("Other")
    }

    pub(super) fn library(&self) -> &'static str {
        library_name(self.choice.library)
    }
}

/// The host tells no library for a material that comes with the application.
pub(super) fn library_name(library: Option<GuiAssetLibrary>) -> &'static str {
    match library {
        Some(GuiAssetLibrary::Project) => "Project Library",
        Some(GuiAssetLibrary::Shipped) | None => "Oblikovati Material Library",
    }
}

fn rows(part: &GuiModelBrowser) -> impl Iterator<Item = MaterialRow<'_>> {
    let assigned = part.part_material.as_deref();
    part.materials.iter().map(move |choice| MaterialRow {
        choice,
        is_used: choice.used || assigned == Some(choice.id.as_str()),
    })
}

/// The materials that the document has. The document has each material that it uses.
pub(super) fn of_document<'a>(
    part: &'a GuiModelBrowser,
    display: &RowDisplay,
    search: &str,
) -> Vec<MaterialRow<'a>> {
    let mut found: Vec<_> = rows(part)
        .filter(|row| row.choice.document || row.is_used)
        .filter(|row| display.usage.shows(row.is_used))
        .filter(|row| matches(row, search))
        .collect();
    sort(&mut found, display.order);
    found
}

/// The materials of one library.
pub(super) fn of_library<'a>(
    part: &'a GuiModelBrowser,
    display: &RowDisplay,
    library: &str,
    search: &str,
) -> Vec<MaterialRow<'a>> {
    let mut found: Vec<_> = rows(part)
        .filter(|row| row.library() == library)
        .filter(|row| matches(row, search))
        .collect();
    sort(&mut found, display.order);
    found
}

fn matches(row: &MaterialRow<'_>, search: &str) -> bool {
    let words = search.trim().to_lowercase();
    let has = |text: &str| text.to_lowercase().contains(&words);
    has(&row.choice.name) || has(row.category())
}

/// Rows with one color or one category stay in the order of their names.
fn sort(rows: &mut [MaterialRow<'_>], order: RowOrder) {
    rows.sort_by_cached_key(|row| {
        let first = match order {
            RowOrder::Name | RowOrder::Kind => String::new(),
            RowOrder::Color => format!("{:?}", row.choice.swatch),
            RowOrder::Category => row.category().to_owned(),
        };
        let name = row.choice.name.to_lowercase();
        (first, name, row.choice.id.clone())
    });
}
