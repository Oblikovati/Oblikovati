// SPDX-License-Identifier: GPL-2.0-only
//! The locators as items of the selection: where they are in the view, and the Delete key (#4405).

use super::DesktopRuntime;
use oblikovati_workspace::DocumentFiles;

/// The start of the text of a selected locator.
pub(in crate::runtime) const LOCATOR: &str = "locator/";

/// The item of a locator, and its lines in pixels. A mark is a line without a length.
pub(in crate::runtime) type LocatorLines = (String, Vec<[[i32; 2]; 2]>);

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The selected locators that the document in front has.
    pub(super) fn picked_locators(&self) -> Vec<u64> {
        let items = self.selected_model_items().iter();
        let picked = items.filter_map(|item| item.strip_prefix(LOCATOR)?.parse().ok());
        let known = self.known_locators();
        picked.filter(|id| known.contains(id)).collect()
    }

    fn known_locators(&self) -> Vec<u64> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let names = part.map(|part| part.document().locator_names());
        names.into_iter().flatten().map(|(id, _)| id).collect()
    }

    /// The locators of the types that the panel of Pick Locator had on.
    fn pickable_locators(&self) -> Vec<u64> {
        let part = self.workspace.active_document().and_then(|it| it.as_part());
        let fields = &self.frame.locators.pickable;
        part.map_or_else(Vec::new, |part| part.document().pickable_locators(fields))
    }

    /// The item of the locator whose text is at the pixel.
    pub(in crate::runtime) fn locator_label_at(&self, at: [i32; 2]) -> Option<String> {
        let id = self.locator_below(at)?;
        let is_taken = self.pickable_locators().contains(&id);
        is_taken.then(|| format!("{LOCATOR}{id}"))
    }

    /// The curves, the marks, and the leaders of the visible locators that a click can take.
    pub(in crate::runtime) fn pickable_locator_lines(&self) -> Vec<LocatorLines> {
        let taken = self.pickable_locators();
        let shown = self.visible_locators();
        let shown = shown.filter(|locator| taken.contains(&locator.row.id));
        shown
            .map(|it| {
                (
                    format!("{LOCATOR}{}", it.row.id),
                    self.locator_pixel_lines(it),
                )
            })
            .collect()
    }

    /// Delete the selected locators as one step; `false` when no locator is selected.
    pub(in crate::runtime) fn delete_picked_locators(&mut self) -> Result<bool, String> {
        if self.clear_rulers() {
            return Ok(true);
        }
        let picked = self.picked_locators();
        let document = self.workspace.active_document_id();
        let Some(document) = document.filter(|_| !picked.is_empty()) else {
            return Ok(false);
        };
        let deleted = self
            .workspace
            .edit_part(document, "Delete Locators", |part| {
                picked.iter().try_for_each(|id| part.delete_locator(*id))
            });
        deleted.map_err(|cause| cause.to_string())?;
        self.forget_deleted_locators();
        self.status_message = format!("{} locators deleted", picked.len());
        self.refresh_locators();
        Ok(true)
    }

    /// The selection keeps only the locators that are still there, and all other items.
    pub(super) fn forget_deleted_locators(&mut self) {
        let known = self.known_locators();
        let is_there = |item: &String| match item.strip_prefix(LOCATOR) {
            Some(id) => id.parse().is_ok_and(|id| known.contains(&id)),
            None => true,
        };
        let before = self.selected_model_items().to_vec();
        let kept: Vec<_> = before.iter().filter(|it| is_there(it)).cloned().collect();
        if kept.len() < before.len() {
            self.select_items(kept);
            self.report_model_selection();
        }
    }
}

#[cfg(test)]
#[path = "locator_picks_tests.rs"]
mod tests;
