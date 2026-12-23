// SPDX-License-Identifier: GPL-2.0-only
//! The items that the user selects in the Model Browser and in the model (#4308).
//!
//! An open panel takes each item for its active selection field. Without a panel, the window
//! keeps the items here and draws their outlines.

use super::DesktopRuntime;
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{DatumFeatureId, DocumentId, DocumentSketchId};
use oblikovati_gui::{GuiCommandState, GuiModelBrowser, GuiOccurrencePath, GuiShellAction};
use oblikovati_workspace::DocumentFiles;

/// Selected items of one document, in the text that a panel selector takes.
#[derive(Default)]
pub(super) struct ModelSelection {
    document: Option<DocumentId>,
    items: Vec<String>,
    whole_document: bool,
    component: Option<GuiOccurrencePath>,
}

/// How a click changes the items that are selected already.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum ClickMode {
    Replace,
    Toggle,
    /// Keep a selection that has the item, as the click that opens a menu does.
    Keep,
}

impl ModelSelection {
    fn click(&mut self, item: String, mode: ClickMode) {
        let index = self.items.iter().position(|selected| *selected == item);
        match (mode, index) {
            (ClickMode::Toggle, Some(index)) => {
                self.items.remove(index);
            }
            (ClickMode::Toggle, None) => self.items.push(item),
            (ClickMode::Keep, Some(_)) => {}
            _ => self.items = vec![item],
        }
        self.whole_document = false;
        self.component = None;
    }

    fn numbers(&self, prefix: &str) -> impl Iterator<Item = u64> {
        let numbers = self
            .items
            .iter()
            .filter_map(move |item| item.strip_prefix(prefix));
        numbers.filter_map(|number| number.parse().ok())
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// The actions that select; `None` for each other action.
    pub(super) fn selection_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        Some(match action {
            GuiShellAction::SelectBrowserFeature { document, feature } => self.click_row(
                *document,
                format!("feature:{}", feature.0),
                ClickMode::Replace,
            ),
            GuiShellAction::SelectBrowserSketch {
                document,
                sketch,
                toggle,
            } => self.click_row(*document, format!("sketch:{}", sketch.0), mode_of(*toggle)),
            GuiShellAction::ClickModel {
                document,
                pixel,
                toggle,
                ..
            } => self.click_model(*document, *pixel, mode_of(*toggle)),
            GuiShellAction::ContextClickModel { document, pixel } => {
                self.click_model(*document, *pixel, ClickMode::Keep)
            }
            _ => return None,
        })
    }

    /// A click on a browser row; an open panel takes the row for its active field.
    pub(super) fn click_row(
        &mut self,
        document: u64,
        row: String,
        mode: ClickMode,
    ) -> Result<(), String> {
        self.require_active(document)?;
        if self.panel_takes_items() {
            return self.offer_row_to_panel(&row);
        }
        self.model_selection().click(row, mode);
        self.report_model_selection();
        Ok(())
    }

    /// A click on the model without a panel selects the curve, the edge, or the face there.
    fn click_model(
        &mut self,
        document: u64,
        pixel: [i32; 2],
        mode: ClickMode,
    ) -> Result<(), String> {
        self.require_active(document)?;
        if self.panel_takes_items() || !self.is_active_part() {
            return Ok(());
        }
        match self.item_at(SelectorKind::AnyEntity, pixel)? {
            Some(item) => self.model_selection().click(item, mode),
            None if mode == ClickMode::Replace => self.clear_model_items(),
            None => {}
        }
        self.report_model_selection();
        Ok(())
    }

    fn panel_takes_items(&self) -> bool {
        self.part_panel.is_active() && self.workspace.repl().active_tool().is_some()
    }

    /// The selection of the active document; another document starts with nothing selected.
    fn model_selection(&mut self) -> &mut ModelSelection {
        let active = self.workspace.active_document_id();
        let selection = &mut self.frame.selection;
        if selection.document != active {
            *selection = ModelSelection {
                document: active,
                ..ModelSelection::default()
            };
        }
        selection
    }

    pub(super) fn select_whole_document(&mut self) {
        self.clear_model_items();
        self.model_selection().whole_document = true;
    }

    pub(super) fn select_component(&mut self, path: &GuiOccurrencePath) {
        self.clear_model_items();
        self.model_selection().component = Some(path.clone());
    }

    pub(super) fn clear_model_items(&mut self) {
        self.frame.selection = ModelSelection::default();
    }

    /// Escape without a panel; false when nothing was selected.
    pub(super) fn clear_model_selection(&mut self) -> bool {
        let selection = &self.frame.selection;
        let empty = selection.items.is_empty()
            && !selection.whole_document
            && selection.component.is_none();
        self.clear_model_items();
        !empty
    }

    /// The items to outline; the items of another document stay out of the picture.
    pub(super) fn selected_model_items(&self) -> &[String] {
        let selection = &self.frame.selection;
        let is_active = selection.document == self.workspace.active_document_id();
        if is_active { &selection.items } else { &[] }
    }

    fn report_model_selection(&mut self) {
        self.status_message = match self.selected_model_items().len() {
            0 => "Ready".into(),
            1 => "1 item selected".into(),
            count => format!("{count} items selected"),
        };
    }

    /// Mark the selected rows in the browser of this frame.
    pub(super) fn apply_model_selection(&self, commands: &mut GuiCommandState) {
        let selection = &self.frame.selection;
        let is_active = selection.document == self.workspace.active_document_id();
        let Some(browser) = commands.browser.as_mut().filter(|_| is_active) else {
            return;
        };
        mark_rows(browser, selection);
        let is_body = |index: i64| selection.items.contains(&format!("body/{index}"));
        let bodies = browser.bodies.iter().chain(&browser.surface_bodies);
        let bodies = bodies.chain(&browser.curve_bodies);
        let chosen = bodies.filter(|body| is_body(body.index));
        commands.selected_body_keys = chosen.map(|body| body.key.clone()).collect();
        commands.model_face_chosen = selection.items.iter().any(|item| item.starts_with("face:"));
    }
}

const fn mode_of(toggle: bool) -> ClickMode {
    if toggle {
        ClickMode::Toggle
    } else {
        ClickMode::Replace
    }
}

/// A click on a work feature in the model selects also its row.
fn mark_rows(browser: &mut GuiModelBrowser, selection: &ModelSelection) {
    let prefixes = ["feature:", "plane/", "axis/", "point/"];
    let features = prefixes.into_iter().flat_map(|it| selection.numbers(it));
    let features = features.map(DatumFeatureId);
    let listed = |id: &DatumFeatureId| browser.features.iter().any(|row| row.id == *id);
    browser.selected_features = features.filter(listed).collect();
    browser.selected_feature = match browser.selected_features.as_slice() {
        [only] => Some(*only),
        _ => None,
    };
    let sketches = selection.numbers("sketch:").map(DocumentSketchId);
    let listed = |id: &DocumentSketchId| browser.sketches.iter().any(|row| row.id == *id);
    browser.selected_sketches = sketches.filter(listed).collect();
    browser.root_selected = selection.whole_document;
    browser.selected_occurrence.clone_from(&selection.component);
    browser.focused_occurrence.clone_from(&selection.component);
}
