// SPDX-License-Identifier: GPL-2.0-only
//! The items that the user selects in the Model Browser and in the model (#4308).
//!
//! An open panel takes each item for its active selection field. Without a panel, the window
//! keeps the items here and draws their outlines.

use super::{
    DesktopRuntime,
    model_item::{ModelItem, origin_reference},
};
use oblikovati_command_core::OriginItem;
use oblikovati_foundation::{DatumFeatureId, DocumentId, DocumentKind, DocumentSketchId};
use oblikovati_gui::{GuiCommandState, GuiModelBrowser, GuiShellAction};
use oblikovati_workspace::DocumentFiles;

/// Selected items of one document, in the text that a panel selector takes.
#[derive(Default)]
pub(super) struct ModelSelection {
    document: Option<DocumentId>,
    items: Vec<String>,
    whole_document: bool,
    /// Model position of the click that selected a face.
    face_point: Option<[f64; 3]>,
    /// The row that stays marked after a click beside the model, as the place in the browser.
    last_component: Option<String>,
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
        self.face_point = None;
        self.last_component = None;
    }

    fn marks_component(&self, item: &String) -> bool {
        self.items.contains(item) || self.last_component.as_ref() == Some(item)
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
            } => {
                let done = self.click_view(*document, *pixel, mode_of(*toggle));
                // A click that picks nothing must not leave the ribbon in wait.
                self.shell.resolve_ribbon_model_pick(false);
                done
            }
            GuiShellAction::ContextClickModel { document, pixel } => {
                if self.is_active_kind(DocumentKind::Assembly) {
                    return Some(self.context_click_assembly(*document, *pixel));
                }
                let done = self.click_view(*document, *pixel, ClickMode::Keep);
                self.open_part_menu();
                done
            }
            _ => return None,
        })
    }

    fn context_click_assembly(&mut self, document: u64, pixel: [i32; 2]) -> Result<(), String> {
        if !self.places_component() {
            self.click_model(document, pixel, ClickMode::Keep)?;
        }
        self.open_assembly_menu(document, pixel)
    }

    /// A click on a browser row; an open panel takes the row for its active field.
    pub(super) fn click_row(
        &mut self,
        document: u64,
        row: String,
        mode: ClickMode,
    ) -> Result<(), String> {
        self.require_active(document)?;
        if self.waits_for_base_plane() {
            return self.place_waiting_component(&row);
        }
        if self.takes_relationship_items() {
            return self.offer_relationship_item(&row);
        }
        if self.takes_pattern_items() {
            return self.offer_pattern_item(&row);
        }
        if self.takes_copy_items() {
            return self.offer_copy_item(&row);
        }
        if self.takes_simplify_items() {
            return self.offer_simplify_item(&row);
        }
        if self.panel_takes_items() {
            return self.offer_row_to_panel(&row);
        }
        self.model_selection().click(row, mode);
        self.report_model_selection();
        Ok(())
    }

    /// The items of the open 3D sketch are in front of the model.
    fn click_view(
        &mut self,
        document: u64,
        pixel: [i32; 2],
        mode: ClickMode,
    ) -> Result<(), String> {
        self.require_active(document)?;
        if self.select_in_spatial_sketch(pixel, mode)? {
            return Ok(());
        }
        self.click_model(document, pixel, mode)
    }

    pub(super) fn click_model_item(&mut self, item: String, mode: ClickMode) {
        self.model_selection().click(item, mode);
        self.report_model_selection();
    }

    /// A click on the model without a panel selects the curve, the edge, or the face there, and in
    /// an assembly the component.
    fn click_model(
        &mut self,
        document: u64,
        pixel: [i32; 2],
        mode: ClickMode,
    ) -> Result<(), String> {
        self.require_active(document)?;
        if self.places_component() {
            return self.place_component_at(pixel);
        }
        if self.places_copies() {
            return self.place_copies_at(pixel);
        }
        self.close_select_other();
        let shows_items = self.is_active_part() || self.is_active_kind(DocumentKind::Assembly);
        if self.panel_takes_items() || !shows_items {
            return Ok(());
        }
        let adds = mode == ClickMode::Replace && self.measure_takes_second_item();
        let mode = if adds { ClickMode::Toggle } else { mode };
        self.select_at(pixel, mode)?;
        self.report_model_selection();
        Ok(())
    }

    fn select_at(&mut self, pixel: [i32; 2], mode: ClickMode) -> Result<(), String> {
        let item = self.filtered_item_at(pixel)?;
        let read = item.as_deref().map(ModelItem::of);
        // Commands that the keys opened stay open over a selected face (#4099).
        let is_face = read.is_some_and(|it| it.is_own_face());
        self.shell.resolve_ribbon_model_pick(is_face);
        match item {
            Some(item) => self.select_model_item(item, pixel, mode)?,
            None if mode == ClickMode::Replace => self.leave_component_row(),
            None => {}
        }
        Ok(())
    }

    fn select_model_item(
        &mut self,
        item: String,
        pixel: [i32; 2],
        mode: ClickMode,
    ) -> Result<(), String> {
        let is_face = ModelItem::of(&item).is_own_face();
        let pick = is_face.then(|| self.pick_surface_at(pixel)).transpose()?;
        let selection = self.model_selection();
        selection.click(item, mode);
        selection.face_point = pick.flatten().map(|pick| pick.point);
        Ok(())
    }

    pub(super) fn selected_face_point(&self) -> Option<[f64; 3]> {
        let selection = &self.frame.selection;
        let is_active = selection.document == self.workspace.active_document_id();
        selection.face_point.filter(|_| is_active)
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

    /// The sketch that is selected in the browser, when it is the only one.
    pub(super) fn selected_browser_sketch(&mut self) -> Option<u64> {
        let mut sketches = self.model_selection().numbers("sketch:");
        let only = sketches.next()?;
        sketches.next().is_none().then_some(only)
    }

    pub(super) fn select_whole_document(&mut self) {
        self.clear_model_items();
        self.model_selection().whole_document = true;
    }

    /// Show one item in the view and in the browser as the selected one.
    pub(super) fn show_selected_item(&mut self, item: String) {
        self.model_selection().click(item, ClickMode::Replace);
        self.tell_model_selection();
    }

    /// An add-in reads the selected items of the window with `model.selection` (#4378, #4429).
    fn tell_model_selection(&mut self) {
        let items = self.selected_model_items().to_vec();
        self.workspace.show_window_selection(&items);
    }

    pub(super) fn clear_model_items(&mut self) {
        let before = std::mem::take(&mut self.frame.selection);
        // The curves of an open sketch are also a selection; without a choice here they stay.
        if !before.items.is_empty() {
            self.workspace.show_window_selection(&[]);
        }
    }

    /// A click beside the model selects nothing, but the browser keeps its place.
    fn leave_component_row(&mut self) {
        let selection = self.model_selection();
        let last = match selection.items.as_slice() {
            [only] if ModelItem::of(only).component_path().is_some() => Some(only.clone()),
            _ => None,
        };
        self.clear_model_items();
        self.model_selection().last_component = last;
    }

    /// Escape without a panel; false when nothing was selected.
    pub(super) fn clear_model_selection(&mut self) -> bool {
        let selection = &self.frame.selection;
        let empty = selection.items.is_empty() && !selection.whole_document;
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
        self.tell_model_selection();
        self.report_measured_items();
    }

    /// Mark the selected rows in the browser of this frame.
    pub(super) fn apply_model_selection(&self, commands: &mut GuiCommandState) {
        let selection = &self.frame.selection;
        let is_active = selection.document == self.workspace.active_document_id();
        let Some(browser) = commands.browser.as_mut().filter(|_| is_active) else {
            return;
        };
        mark_rows(browser, selection);
        let mut components = self.frame.projection.components().iter();
        let chosen = components.find(|(item, _)| selection.marks_component(item));
        browser.selected_occurrence = chosen.map(|(_, path)| path.clone());
        browser
            .focused_occurrence
            .clone_from(&browser.selected_occurrence);
        let is_body = |index: i64| selection.items.contains(&format!("body/{index}"));
        let bodies = browser.bodies.iter().chain(&browser.surface_bodies);
        let bodies = bodies.chain(&browser.curve_bodies);
        let chosen = bodies.filter(|body| is_body(body.index));
        commands.selected_body_keys = chosen.map(|body| body.key.clone()).collect();
        let mut items = selection.items.iter();
        commands.model_face_chosen = items.any(|item| ModelItem::of(item).is_own_face());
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
    let origin = OriginItem::ALL.into_iter().enumerate();
    let is_chosen = |item| {
        selection
            .items
            .iter()
            .any(|it| it == origin_reference(item))
    };
    let chosen = origin.filter(|(_, item)| is_chosen(*item));
    browser.selected_origin_rows = chosen.map(|(row, _)| row).collect();
    browser.root_selected = selection.whole_document;
}
