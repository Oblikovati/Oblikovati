// SPDX-License-Identifier: GPL-2.0-only
//! The layers of a part and their folders in the Model Browser (#4260, #4429, #4405).

use crate::runtime::{DesktopRuntime, shell_actions::layer_tools::folders::folder_rgb};
use oblikovati_api::wire::{BodyCollectionInfo, CollectionFolder};
use oblikovati_gui::{GuiBrowserLayer, GuiModelBrowser};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

/// The keys of the bodies that the part has now. A layer can keep the key of a deleted body.
fn live_bodies(browser: &GuiModelBrowser) -> BTreeSet<String> {
    let lists = [
        &browser.bodies,
        &browser.surface_bodies,
        &browser.curve_bodies,
    ];
    let members = browser.groups.iter().flat_map(|group| &group.members);
    let bodies = lists.into_iter().flatten().chain(members);
    bodies.map(|body| body.key.to_ascii_lowercase()).collect()
}

fn row_of(
    (depth, id): (usize, &str),
    (folders, layers): (&[CollectionFolder], &[BodyCollectionInfo]),
    live: &BTreeSet<String>,
) -> Option<GuiBrowserLayer> {
    if let Some(folder) = folders.iter().find(|it| it.id == id) {
        return Some(folder_row(depth, folder));
    }
    let layer = layers.iter().find(|it| it.id == id)?;
    Some(layer_row(depth, layer, live))
}

fn folder_row(depth: usize, folder: &CollectionFolder) -> GuiBrowserLayer {
    GuiBrowserLayer {
        id: folder.id.clone(),
        name: folder.name.clone(),
        visible: true,
        member_count: folder.members.as_deref().unwrap_or_default().len(),
        is_folder: true,
        depth,
        color: folder_rgb(folder.color.as_deref()),
        ..Default::default()
    }
}

fn layer_row(
    depth: usize,
    collection: &BodyCollectionInfo,
    live: &BTreeSet<String>,
) -> GuiBrowserLayer {
    let keys = collection.body_keys.iter().flatten();
    let bodies = keys.filter(|key| live.contains(&key.to_ascii_lowercase()));
    GuiBrowserLayer {
        id: collection.id.clone(),
        name: collection.name.clone(),
        visible: collection.visible,
        is_locked: collection.reference_lock,
        member_count: bodies.count(),
        depth,
        color: folder_rgb(collection.color.as_deref()),
        ..Default::default()
    }
}

/// Remove each layer without a body, and each folder without a row in it.
fn without_unused(rows: Vec<GuiBrowserLayer>) -> Vec<GuiBrowserLayer> {
    let mut kept = Vec::<GuiBrowserLayer>::new();
    // A folder is before its content, thus the last row comes first here.
    for row in rows.into_iter().rev() {
        let has_content = kept.last().is_some_and(|below| below.depth > row.depth);
        if has_content || (!row.is_folder && row.member_count > 0) {
            kept.push(row);
        }
    }
    kept.reverse();
    kept
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    pub(super) fn layer_rows(
        &mut self,
        browser: &GuiModelBrowser,
    ) -> Result<Vec<GuiBrowserLayer>, String> {
        if self.frame.layer_bar.is_hidden {
            return Ok(Vec::new());
        }
        let (folders, chosen) = (self.layer_folders(), self.chosen_layer_rows()?);
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let layers = part.map_or(&[][..], |part| part.document().collections());
        let live = live_bodies(browser);
        let row_of = |(depth, id): (usize, String)| {
            let mut row = row_of((depth, &id), (&folders, layers), &live)?;
            row.is_selected = chosen.contains(&id);
            Some(row)
        };
        let rows = self.layer_browser_rows().into_iter().filter_map(row_of);
        Ok(self.without_hidden_rows(rows.collect()))
    }

    fn without_hidden_rows(&self, rows: Vec<GuiBrowserLayer>) -> Vec<GuiBrowserLayer> {
        match self.frame.layer_bar.hides_unused {
            true => without_unused(rows),
            false => rows,
        }
    }

    /// Show a change of the selected rows, which does not change the document.
    pub(in crate::runtime) fn refresh_layer_rows(&mut self) {
        let Some(mut browser) = self.frame.projection.browser.take() else {
            return;
        };
        match self.layer_rows(&browser) {
            Ok(rows) => browser.layers = rows,
            Err(issue) => self.status_message = issue,
        }
        self.frame.projection.browser = Some(browser);
    }
}

#[cfg(test)]
#[path = "layers_tests.rs"]
mod tests;
