// SPDX-License-Identifier: GPL-2.0-only
//! Find in Browser (#4430): the model browser shows the row of the selected item.

use super::DesktopRuntime;
use oblikovati_foundation::{DatumFeatureId, DocumentId, SketchLocalEntityId};
use oblikovati_gui::{GuiBrowserRow, GuiFoundRow, GuiModelBrowser};
use oblikovati_workspace::DocumentFiles;

pub(super) const FIND_IN_BROWSER: &str = "View.FindInBrowser";
/// The browser opens its panel and its branches in the first of these frames, and the scroll needs
/// the places of the rows after that.
const NEW_FRAMES: u8 = 3;

/// The found row stays marked while the user has the same selection.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct BrowserFind {
    row: GuiBrowserRow,
    document: Option<DocumentId>,
    items: Vec<String>,
    new_frames: u8,
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Show the row of the selected item; false for each other command.
    pub(super) fn try_find_in_browser(&mut self, command: &str) -> Result<bool, String> {
        if command != FIND_IN_BROWSER {
            return Ok(false);
        }
        let row = self.row_of_selection().ok_or_else(|| {
            format!("{FIND_IN_BROWSER}: expected a selected item with a row in the browser")
        })?;
        self.frame.browser_find = Some(BrowserFind {
            row,
            document: self.workspace.active_document_id(),
            items: self.items_to_find(),
            new_frames: NEW_FRAMES,
        });
        self.status_message = "The browser shows the selected item".into();
        Ok(true)
    }

    /// The picks of the active command, or the selected items of the open sketch or of the model.
    fn items_to_find(&self) -> Vec<String> {
        let picks = self.sketch_picks("");
        if !picks.is_empty() {
            return picks;
        }
        if self.active_sketch().is_some() {
            let entities = self.workspace.selected_sketch_entities().into_iter();
            // A relation has no row, thus the browser shows its sketch.
            let relations = self.workspace.selected_sketch_constraints().into_iter();
            let relations = relations.map(|id| format!("constraint:{id}"));
            let entities = entities.map(|id| id.to_string());
            return relations.chain(entities).collect();
        }
        self.selected_model_items().to_vec()
    }

    fn row_of_selection(&self) -> Option<GuiBrowserRow> {
        let item = self.items_to_find().pop()?;
        let browser = self.frame.projection.browser()?;
        if let Some(sketch) = self.active_sketch() {
            let entity = item.split('@').next().and_then(|id| id.parse().ok());
            let blocks = self.workspace.selected_sketch_blocks();
            let entity = blocks.first().copied().or(entity);
            return Some(row_in_sketch(browser, (sketch, entity)));
        }
        let number = item.rsplit([':', '/']).next()?.parse().ok();
        match self.edited_spatial_sketch() {
            Some(sketch) => Some(row_in_sketch(browser, (sketch, number))),
            None => row_in_model(browser, &item, number?),
        }
    }

    /// Mark the found row in the browser of this frame.
    pub(super) fn mark_found_row(&self, browser: &mut GuiModelBrowser) {
        let is_same = |find: &&BrowserFind| {
            find.document == self.workspace.active_document_id()
                && find.items == self.items_to_find()
        };
        let find = self.frame.browser_find.as_ref().filter(is_same);
        browser.found_row = find.map(|find| GuiFoundRow {
            row: find.row,
            is_new: find.new_frames > 0,
        });
    }

    /// After some frames the row is in the view, and the user can scroll again.
    pub(super) fn age_found_row(&mut self) {
        if let Some(find) = &mut self.frame.browser_find {
            find.new_frames = find.new_frames.saturating_sub(1);
        }
    }
}

type SketchPlace = (oblikovati_foundation::DocumentSketchId, Option<u64>);

/// The own row of an entity, or the row of its sketch.
fn row_in_sketch(browser: &GuiModelBrowser, (sketch, entity): SketchPlace) -> GuiBrowserRow {
    let blocks = browser.block_instances.iter().map(|it| (it.sketch, it.id));
    let images = browser.images.iter().map(|it| (it.sketch, it.id));
    let equations = browser.equation_curves.iter().map(|it| (it.sketch, it.id));
    let on_faces = browser.curves_on_face.iter().map(|it| (it.sketch, it.id));
    let mut rows = blocks.chain(images).chain(equations).chain(on_faces);
    let item = entity.map(|id| (sketch, SketchLocalEntityId(id)));
    match item.filter(|item| rows.any(|row| row == *item)) {
        Some((sketch, id)) => GuiBrowserRow::SketchItem(sketch, id),
        None => GuiBrowserRow::Sketch(sketch),
    }
}

fn row_in_model(browser: &GuiModelBrowser, item: &str, number: u64) -> Option<GuiBrowserRow> {
    if item.starts_with("sketch:") {
        let mut rows = browser.sketches.iter();
        let row = rows.find(|row| row.id.0 == number)?;
        return Some(GuiBrowserRow::Sketch(row.id));
    }
    let of_feature = ["feature:", "plane/", "axis/", "point/"];
    let is_feature = of_feature.iter().any(|kind| item.starts_with(kind));
    let id = DatumFeatureId(number);
    let mut rows = browser.features.iter();
    (is_feature && rows.any(|row| row.id == id)).then_some(GuiBrowserRow::Feature(id))
}
