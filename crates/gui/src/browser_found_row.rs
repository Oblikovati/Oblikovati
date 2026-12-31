// SPDX-License-Identifier: GPL-2.0-only
//! The row that Find in Browser shows (#4430): its branches open, and the browser scrolls to it.
use super::{BrowserView, GuiCommandState};
use imgui::Ui;
use oblikovati_foundation::{DatumFeatureId as FeatureId, DocumentSketchId, SketchLocalEntityId};

/// The branches that can hold the row of a sketch or of a feature.
const HOLDERS: [&str; 3] = ["Folded Model", "Sketches", "Features"];

/// A row of the model browser.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GuiBrowserRow {
    Sketch(DocumentSketchId),
    /// A block, an image, or a curve with a row of its own below its sketch.
    SketchItem(DocumentSketchId, SketchLocalEntityId),
    Feature(FeatureId),
}

/// The row that the user looks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GuiFoundRow {
    pub row: GuiBrowserRow,
    /// The browser must still open the branches and scroll. Later the user can move it away.
    pub is_new: bool,
}

/// True when `row` is the found one; it has the look of a selected row.
pub(super) fn is_found(state: &GuiCommandState, row: GuiBrowserRow) -> bool {
    found(state).is_some_and(|found| found.row == row)
}

/// Bring a new found row into the view; call this directly after the row is drawn.
pub(crate) fn scroll_to(ui: &Ui, state: &GuiCommandState, row: GuiBrowserRow) {
    if new_row(state) == Some(row) {
        ui.set_scroll_here_y();
    }
}

fn found(state: &GuiCommandState) -> Option<GuiFoundRow> {
    state.browser.as_ref()?.found_row
}

/// The row that the browser must bring into the view now.
pub(crate) fn new_row(state: &GuiCommandState) -> Option<GuiBrowserRow> {
    let found = found(state).filter(|found| found.is_new);
    found.map(|found| found.row)
}

/// The branch `label` must open for the found row.
pub(super) fn opens(state: &GuiCommandState, label: &str) -> bool {
    new_row(state).is_some() && HOLDERS.contains(&label)
}

/// A search hides the tree, and the sketch of a feature is below its feature.
pub(super) fn prepare(state: &GuiCommandState, view: &mut BrowserView) {
    if new_row(state).is_none() {
        return;
    }
    view.close_search();
    if let Some(feature) = consumer(state) {
        view.feature_expansion = Some((feature, true));
    }
}

/// The feature that has the sketch of the new row.
fn consumer(state: &GuiCommandState) -> Option<FeatureId> {
    let sketch = match new_row(state)? {
        GuiBrowserRow::Sketch(sketch) | GuiBrowserRow::SketchItem(sketch, _) => sketch,
        GuiBrowserRow::Feature(_) => return None,
    };
    let mut rows = state.browser.as_ref()?.sketches.iter();
    rows.find(|row| row.id == sketch)?.consumed_by
}

#[cfg(test)]
#[path = "browser_found_row_tests.rs"]
mod tests;
