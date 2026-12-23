// SPDX-License-Identifier: GPL-2.0-only
//! Materials and appearances that the property dialogs of a part offer (#4308).

use oblikovati_api::wire::{AppearanceInfo, MaterialInfo};
use oblikovati_gui::{GuiAssetChoice, GuiModelBrowser};

pub(super) fn materials(infos: Vec<MaterialInfo>) -> Vec<GuiAssetChoice> {
    let rows = infos.into_iter();
    rows.map(|info| choice(info.id, info.display_name))
        .collect()
}

pub(super) fn appearances(infos: Vec<AppearanceInfo>) -> Vec<GuiAssetChoice> {
    let rows = infos.into_iter();
    rows.map(|info| choice(info.id, info.display_name))
        .collect()
}

/// The body list of the API does not tell the appearance that belongs to one body.
pub(super) fn show_body_appearances<'a>(
    browser: &mut GuiModelBrowser,
    assigned: impl Iterator<Item = (&'a str, &'a str)>,
) {
    for (key, id) in assigned {
        let bodies = browser.bodies.iter_mut().chain(&mut browser.surface_bodies);
        for body in bodies.filter(|body| body.key == key) {
            body.appearance = id.to_owned();
        }
    }
}

fn choice(id: String, name: String) -> GuiAssetChoice {
    GuiAssetChoice {
        id,
        name,
        ..GuiAssetChoice::default()
    }
}
