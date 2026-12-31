// SPDX-License-Identifier: GPL-2.0-only
//! The items that the user selects in the Model Browser and in the model (#4308).
//!
//! An open panel takes each item for its active selection field. Without a panel, the window
//! keeps the items here and draws their outlines.

mod api_selection;
pub(super) mod tool_clicks;
mod wire_bodies;

use super::DesktopRuntime;
use oblikovati_command_core::{ModelItem, OriginItem};
use oblikovati_foundation::{DatumFeatureId, DocumentId, DocumentKind, DocumentSketchId};
use oblikovati_gui::{GuiBrowserChoice, GuiCommandState, GuiModelBrowser, GuiShellAction};
use oblikovati_workspace::DocumentFiles;
use tool_clicks::ToolPick;

/// Selected items of one document, in the text that a panel selector takes.
#[derive(Default)]
pub(super) struct ModelSelection {
    document: Option<DocumentId>,
    items: Vec<String>,
    whole_document: bool,
    /// The visible bodies or components while the root row is the selection.
    document_items: Vec<String>,
    /// Model position of the click that selected a face.
    face_point: Option<[f64; 3]>,
    /// Viewport pixel of the click that selected a face, for the `"1. Face"` pick cue (#4429).
    face_pixel: Option<[i32; 2]>,
    /// The row that stays marked after a click beside the model, as the place in the browser.
    last_component: Option<String>,
    /// The selection of the workspace that the window knows already.
    known: Vec<String>,
    /// The places of the wires that have a selected edge.
    wire_bodies: Vec<i64>,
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
    pub(super) fn click(&mut self, item: String, mode: ClickMode) {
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
        self.document_items.clear();
        self.face_point = None;
        self.face_pixel = None;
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
        if let Some(done) = self.browser_selection_action(action) {
            return Some(done);
        }
        self.model_click_action(action)
    }

    fn browser_selection_action(&mut self, action: &GuiShellAction) -> Option<Result<(), String>> {
        use GuiShellAction as A;
        Some(match action {
            A::SelectBrowserFeature { document, feature } => {
                self.click_feature_row(*document, *feature)
            }
            A::SelectBrowserSketch {
                document,
                sketch,
                toggle,
            } => {
                let row = format!("sketch:{}", sketch.0);
                self.click_row(*document, row, mode_of(*toggle))
            }
            _ => return None,
        })
    }

    fn click_feature_row(&mut self, document: u64, feature: DatumFeatureId) -> Result<(), String> {
        let row = GuiBrowserChoice::ToggleFeatureSelection(feature);
        let taken = self.take_pick_for_open_tool(ToolPick::Row(&row));
        taken.unwrap_or_else(|| {
            let row = format!("feature:{}", feature.0);
            self.click_row(document, row, ClickMode::Replace)
        })
    }

    fn model_click_action(&mut self, action: &GuiShellAction) -> Option<Result<(), String>> {
        use GuiShellAction as A;
        Some(match action {
            A::ClickModel {
                document,
                pixel,
                toggle,
                ..
            } => self.click_model_action(*document, *pixel, *toggle),
            A::ContextClickModel { document, pixel } => self.context_click_model(*document, *pixel),
            _ => return None,
        })
    }

    fn click_model_action(
        &mut self,
        doc: u64,
        pixel: [i32; 2],
        toggle: bool,
    ) -> Result<(), String> {
        let done = self.click_view(doc, pixel, mode_of(toggle));
        self.shell.resolve_ribbon_model_pick(false);
        done
    }

    fn context_click_model(&mut self, doc: u64, pixel: [i32; 2]) -> Result<(), String> {
        if self.is_active_kind(DocumentKind::Assembly) {
            return self.context_click_assembly(doc, pixel);
        }
        let done = self.click_view(doc, pixel, ClickMode::Keep);
        self.open_part_menu();
        done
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
        if let Some(handled) = self.try_offer_row_to_active_tool(&row) {
            return handled;
        }
        self.model_selection().click(row, mode);
        self.report_model_selection();
        Ok(())
    }

    fn try_offer_row_to_active_tool(&mut self, row: &str) -> Option<Result<(), String>> {
        if let Some(handled) = self.offer_row_to_projection(row) {
            return Some(handled);
        }
        if self.section_view_awaits_plane()
            && let Some(handled) = self.try_pick_section_plane_row(row)
        {
            return Some(handled);
        }
        if let Some(handled) = self.try_offer_assembly_row(row) {
            return Some(handled);
        }
        if let Some(handled) = self.offer_primitive_plane(row) {
            return Some(handled);
        }
        self.panel_takes_items()
            .then(|| self.offer_row_to_panel(row))
    }

    fn try_offer_assembly_row(&mut self, row: &str) -> Option<Result<(), String>> {
        if self.waits_for_base_plane() {
            return Some(self.place_waiting_component(row));
        }
        if self.takes_relationship_items() {
            return Some(self.offer_relationship_item(row));
        }
        if self.takes_pattern_items() {
            return Some(self.offer_pattern_item(row));
        }
        if self.takes_copy_items() {
            return Some(self.offer_copy_item(row));
        }
        self.takes_simplify_items()
            .then(|| self.offer_simplify_item(row))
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
        if let Some(placed) = self.take_pick_for_open_tool(ToolPick::Pixel(pixel, mode)) {
            return placed;
        }
        self.close_select_other();
        let shows_items = self.is_active_part() || self.is_active_kind(DocumentKind::Assembly);
        if self.panel_takes_items() || !shows_items {
            return Ok(());
        }
        let adds = mode == ClickMode::Replace && self.measure_takes_second_item();
        self.select_at(pixel, if adds { ClickMode::Toggle } else { mode })?;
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

    pub(super) fn select_model_item(
        &mut self,
        item: String,
        pixel: [i32; 2],
        mode: ClickMode,
    ) -> Result<(), String> {
        let is_face = ModelItem::of(&item).is_own_face();
        let pick = is_face.then(|| self.pick_surface_at(pixel)).transpose()?;
        let point = pick.flatten().map(|pick| pick.point);
        let selection = self.model_selection();
        selection.click(item.clone(), mode);
        selection.face_point = point;
        selection.face_pixel = is_face.then_some(pixel);
        if is_face && self.section_view_awaits_plane() {
            self.pick_section_plane_from_face(&item, point);
        }
        Ok(())
    }

    pub(super) fn has_selected_face(&self) -> bool {
        self.selected_model_items()
            .iter()
            .any(|it| ModelItem::of(it).is_own_face())
    }

    pub(super) fn selected_face_pixel(&self) -> Option<[i32; 2]> {
        let selection = &self.frame.selection;
        let is_active = selection.document == self.workspace.active_document_id();
        selection
            .face_pixel
            .filter(|_| is_active && self.has_selected_face())
    }

    pub(super) fn selected_face_point(&self) -> Option<[f64; 3]> {
        let selection = &self.frame.selection;
        let is_active = selection.document == self.workspace.active_document_id();
        selection.face_point.filter(|_| is_active)
    }

    /// The selection of the active document; another document starts with nothing selected.
    pub(super) fn model_selection(&mut self) -> &mut ModelSelection {
        let active = self.workspace.active_document_id();
        let selection = &mut self.frame.selection;
        if selection.document != active {
            *selection = ModelSelection {
                document: active,
                known: std::mem::take(&mut selection.known),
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
        self.follow_document_items();
    }

    /// The root row stands for each visible body of a part or component of an assembly. A change
    /// of the document can bring others.
    pub(super) fn follow_document_items(&mut self) {
        if !self.model_selection().whole_document {
            return;
        }
        let items = match self.is_active_part() {
            true => self.visible_body_items(),
            false => self.component_items(),
        };
        self.model_selection().document_items = items;
    }

    fn visible_body_items(&mut self) -> Vec<String> {
        // The Model Browser reports a part whose bodies cannot be read.
        let bodies = self.active_body_rows().unwrap_or_default().into_iter();
        let shown = bodies.filter(|body| body.visible);
        shown.map(|body| format!("body/{}", body.index)).collect()
    }

    fn component_items(&self) -> Vec<String> {
        let components = self.frame.projection.components().iter();
        components.map(|(item, _)| item.clone()).collect()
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
        self.frame.selection.known = items;
        self.note_wire_bodies();
    }

    pub(super) fn clear_model_items(&mut self) {
        let before = std::mem::take(&mut self.frame.selection);
        // The curves of an open sketch are also a selection; without a choice here they stay.
        if before.items.is_empty() {
            self.frame.selection.known = before.known;
        } else {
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
        match is_active {
            true if selection.whole_document => &selection.document_items,
            true => &selection.items,
            false => &[],
        }
    }

    pub(super) fn report_model_selection(&mut self) {
        self.status_message = match self.selected_model_items().len() {
            0 => "Ready".into(),
            1 => "1 item selected".into(),
            count => format!("{count} items selected"),
        };
        let has_tool = self.workspace.repl().active_tool().is_some();
        if let Some(prompt) = self.feature_pick_prompt().filter(|_| has_tool) {
            self.status_message = prompt.into();
        }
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
        self.mark_spatial_rows(browser);
        browser.selected_occurrence = self.selected_occurrence_path(selection);
        browser
            .focused_occurrence
            .clone_from(&browser.selected_occurrence);
        commands.selected_body_keys = selected_body_keys(browser, selection);
        commands.model_face_chosen = selection
            .items
            .iter()
            .any(|it| ModelItem::of(it).is_own_face());
    }

    fn selected_occurrence_path(
        &self,
        selection: &ModelSelection,
    ) -> Option<oblikovati_gui::GuiOccurrencePath> {
        self.frame
            .projection
            .components()
            .iter()
            .find(|(it, _)| selection.marks_component(it))
            .map(|(_, path)| path.clone())
    }
}

fn selected_body_keys(browser: &GuiModelBrowser, selection: &ModelSelection) -> Vec<String> {
    let is_body = |index: i64| {
        selection.wire_bodies.contains(&index) || selection.items.contains(&format!("body/{index}"))
    };
    browser
        .bodies
        .iter()
        .chain(&browser.surface_bodies)
        .chain(&browser.curve_bodies)
        .filter(|body| is_body(body.index))
        .map(|body| body.key.clone())
        .collect()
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
    let is_chosen = |item: OriginItem| selection.items.iter().any(|it| it == item.reference());
    let chosen = origin.filter(|(_, item)| is_chosen(*item));
    browser.selected_origin_rows = chosen.map(|(row, _)| row).collect();
    browser.root_selected = selection.whole_document;
}
