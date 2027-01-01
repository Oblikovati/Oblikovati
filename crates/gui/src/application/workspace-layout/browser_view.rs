// SPDX-License-Identifier: GPL-2.0-only
//! The model browser's own commands: expanding its tree and searching its rows.
use crate::accessible_controls::AccessibleControls;
use crate::application::model_browser::{
    feature_properties::FeatureProperties, find_dialog::FindDialog,
    geometry_properties::GeometryProperties, relationships::RelationshipsDialog,
};
use crate::browser::{GuiBrowserKind, GuiModelBrowser, ORIGIN_ROWS, drawing_tree};
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

const BROWSER_MENU: &str = "##browser-menu";
const NO_RESULTS: &str = "No matching entries";
const SEARCH_HINT: &str = "Type Keyword";
const HIGHLIGHT: [f32; 4] = [0.95, 0.75, 0.2, 0.45];
const LISTED_DISPLAY_PREFERENCES: [&str; 4] = [
    "Hide Notes",
    "Hide Documents",
    "Hide Warnings",
    "Hide Blue Dot Indicator",
];

/// A row that has rows of its own under it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BrowserBranch {
    Origin,
    Feature(oblikovati_foundation::DatumFeatureId),
}
#[derive(Debug, Default)]
pub(crate) struct BrowserView {
    #[cfg(test)]
    pub(crate) test_sketch_bounds: std::collections::BTreeMap<u64, [[f32; 2]; 2]>,
    #[cfg(test)]
    pub(crate) test_edit_bounds: Option<[[f32; 2]; 2]>,
    #[cfg(test)]
    pub(crate) test_visibility_bounds: Option<[[f32; 2]; 2]>,
    #[cfg(test)]
    pub(crate) test_delete_bounds: Option<[[f32; 2]; 2]>,
    pub(crate) icons: Option<crate::icons::GuiRibbonIcons>,
    pub(super) menu_requested: bool,
    autoscroll: bool,
    /// Present while the field is open; an empty query still shows the whole tree.
    query: Option<String>,
    pub(super) focus_search: bool,
    search_focused_this_frame: bool,
    expansion: Option<bool>,
    pub(crate) layers: crate::declarative::browser_layers::LayerListView,
    /// The drawing tree row a click chose, as its branch and row.
    pub selected_row: Option<(usize, usize)>,
    /// The drawing view name selected from the sheet or browser.
    pub selected_drawing_view: Option<String>,
    /// The view that the user selected on the sheet, as this browser saw it last.
    followed_sheet_view: Option<String>,
    /// The selected change of a view, for example a break: the view and the name of the change.
    pub selected_drawing_item: Option<(String, String)>,
    /// The drawing sheet index selected in the drawing browser.
    pub selected_drawing_sheet: Option<usize>,
    /// Whether a drawing sheet has been copied for Paste on the drawing browser root.
    pub copied_drawing_sheet: bool,
    /// The origin row a click chose.
    pub selected_origin_row: Option<usize>,
    /// The origin row currently hovered by the pointer for viewport highlighting (#4194).
    pub hovered_origin_row: Option<usize>,
    /// The Work Plane / Work Axis / Work Point feature currently hovered in the browser (#4194).
    pub hovered_datum_feature: Option<oblikovati_foundation::DatumFeatureId>,
    last_sent_hovered_datum: Option<oblikovati_foundation::DatumFeatureId>,
    pub(super) picked_plane_reference: Option<String>,
    pub(super) picked_axis_reference: Option<oblikovati_foundation::WorkAxisReference>,
    /// The last origin row retains a focus outline after viewport selection clears.
    pub focused_origin_row: Option<usize>,
    pub arrow_consumed: bool,
    pub feature_keyboard_focus: bool,
    /// Origin or a row under it is chosen, and the browser has the keyboard.
    pub origin_keyboard_focus: bool,
    pub feature_rows: Vec<crate::application::model_browser::feature_keys::FeatureRow>,
    pub feature_open: std::collections::BTreeMap<oblikovati_foundation::DatumFeatureId, bool>,
    pub feature_expansion: Option<(oblikovati_foundation::DatumFeatureId, bool)>,
    pub sketch_delete: crate::sketch_delete::SketchDeleteConfirmation,
    pub hide_work_features: bool,
    /// Feature rows also say their operation and depth.
    pub show_extended_names: bool,
    pub body_properties: super::body_properties::BodyPropertiesDialog,
    /// A navigation command owns the next click on the view.
    pub view_clicks_taken: bool,
    /// The screen left for the document, the only place a click means the model.
    pub document_area: Option<crate::application::document_creation::workspaces::WorkspaceArea>,
    /// Framebuffer pixels per layout unit, for what a click reports.
    pub layout_scale: [f32; 2],
    /// The branch a row's Expand All Children opens on the next frame.
    opened_branch: Option<BrowserBranch>,
    /// What the Solid Bodies menu asked of everything under the folder.
    bodies_expansion: Option<bool>,
    /// The branch was just brought back: it opens closed, once.
    pub origin_closes_on_return: bool,
    /// Origin's own row is chosen, by the arrow keys.
    pub origin_folder_chosen: bool,
    /// The Origin branch shows its rows, as of the last drawn tree.
    pub origin_open: bool,
    /// What the arrow keys asked of the branch, for the next tree.
    origin_open_request: Option<bool>,
    /// Explicit non-automatic datum displays, scoped to each open document.
    origin_fixed_size: std::collections::BTreeSet<(u64, usize)>,
    design_view_expansion: bool,
    /// Transient selection, inline rename, and dialogs for model states and design views.
    pub representations: crate::declarative::browser_representations_dialogs::RepresentationUiState,
    auto_expand_representations: AutoExpandRepresentations,
    pub find: FindDialog,
    pub relationships: RelationshipsDialog,
    pub geometry: GeometryProperties,
    pub feature_properties: FeatureProperties,
}
#[derive(Debug)]
struct AutoExpandRepresentations(bool);
impl Default for AutoExpandRepresentations {
    fn default() -> Self {
        Self(true)
    }
}
impl BrowserView {
    /// Select the row of the view that the user selected on the sheet. A later click on a different
    /// row stays, because only a change on the sheet moves the selection.
    pub(crate) fn follow_sheet_selection(&mut self, selected: Option<&str>) {
        if self.followed_sheet_view.as_deref() == selected {
            return;
        }
        self.followed_sheet_view = selected.map(str::to_owned);
        self.selected_row = None;
        self.selected_drawing_view
            .clone_from(&self.followed_sheet_view);
    }
    pub(crate) fn select_drawing_view(&mut self, view: &str) {
        self.selected_row = None;
        self.selected_drawing_item = None;
        self.selected_drawing_view = Some(view.to_owned());
    }
    pub(crate) fn select_drawing_item(&mut self, view: &str, item: &str) {
        self.selected_row = None;
        self.selected_drawing_view = None;
        self.selected_drawing_item = Some((view.to_owned(), item.to_owned()));
    }
    /// Reset per-frame browser hover tracking before drawing tree rows (#4194).
    pub(crate) fn begin_frame_hover(&mut self) {
        self.hovered_origin_row = None;
        self.hovered_datum_feature = None;
    }
    /// Record hover on a Work Plane, Work Axis, or Work Point feature row (#4194).
    pub(crate) fn note_feature_hover(&mut self, hovered: bool, feature: &crate::GuiBrowserFeature) {
        if hovered && matches!(feature.kind, "Work Plane" | "Work Axis" | "Work Point") {
            self.hovered_datum_feature = Some(feature.id);
        }
    }
    /// Publish datum hover changes to the host owner only when the hovered feature changes (#4194).
    pub(crate) fn flush_hover_actions(
        &mut self,
        state: &crate::GuiCommandState,
        actions: &mut Vec<crate::GuiShellAction>,
    ) {
        let Some(document) = state.document else {
            self.last_sent_hovered_datum = None;
            return;
        };
        if self.hovered_datum_feature != self.last_sent_hovered_datum {
            self.last_sent_hovered_datum = self.hovered_datum_feature;
            actions.push(crate::GuiShellAction::BrowserChoice {
                document,
                choice: crate::GuiBrowserChoice::HoverDatumFeature(self.hovered_datum_feature),
            });
        }
    }
    /// Draw the menu and search controls above the tree; example: `view.header(ui)`.
    pub(crate) fn header(&mut self, ui: &Ui, drawing: bool) {
        if std::mem::take(&mut self.menu_requested) {
            ui.open_popup(BROWSER_MENU);
        }
        if !crate::widget_abi::window_is_docked(ui) {
            if crate::widget_abi::button(ui, "Menu", [0.; 2]) {
                ui.open_popup(BROWSER_MENU);
            }
            ui.same_line();
            if crate::widget_abi::button(ui, "Search", [0.; 2]) {
                self.open_search();
            }
        }
        self.menu(ui, drawing);
        self.search_field(ui);
    }
    fn menu(&mut self, ui: &Ui, drawing: bool) {
        let Some(_menu) = ui.popup_menu(BROWSER_MENU) else {
            return;
        };
        if !drawing {
            ui.check_row("Autoscroll", &mut self.autoscroll);
        }
        self.draw_expansion_menu_rows(ui);
        if !drawing {
            if ui.menu_row("Find") {
                self.find.request();
            }
            self.display_preferences(ui);
        }
        muted_menu_item(ui, "Help");
    }
    fn draw_expansion_menu_rows(&mut self, ui: &Ui) {
        if ui.menu_row("Expand All") {
            self.expansion = Some(true);
        }
        if ui.menu_row("Collapse All") {
            self.expansion = Some(false);
        }
    }
    /// Display preferences that control the browser tree; unsupported choices stay unavailable.
    fn display_preferences(&mut self, ui: &Ui) {
        let Some(_menu) = ui.sub_menu("Display Preferences") else {
            return;
        };
        muted_menu_item(ui, "Hide UCS");
        self.work_feature_preference(ui);
        let [notes, documents, warnings, rest @ ..] = LISTED_DISPLAY_PREFERENCES;
        for row in [notes, documents, warnings] {
            muted_menu_item(ui, row);
        }
        ui.menu_row_config("Show Extended Names")
            .build_with_ref(&mut self.show_extended_names);
        for row in rest {
            muted_menu_item(ui, row);
        }
        ui.menu_row_config("Auto expand Representations Folder on Open")
            .build_with_ref(&mut self.auto_expand_representations.0);
        ui.menu_row_config("Design View Expansion")
            .build_with_ref(&mut self.design_view_expansion);
    }
    fn work_feature_preference(&mut self, ui: &Ui) {
        let hidden = self.hide_work_features;
        let row = ui.menu_row_config("Hide Work Features").selected(hidden);
        if row.build() {
            self.hide_work_features = !hidden;
            self.origin_closes_on_return = hidden;
        }
    }
    /// The View branch of a part opens with the document.
    pub(crate) fn design_view_expansion(&self) -> bool {
        self.design_view_expansion
    }
    /// Read the initial representation-tree preference; example: `view.auto_expand_representations()`.
    pub(crate) fn auto_expand_representations(&self) -> bool {
        self.auto_expand_representations.0
    }
    /// Restore the saved representation-tree preference; example: `view.set_auto_expand_representations(false)`.
    pub(crate) fn set_auto_expand_representations(&mut self, enabled: bool) {
        self.auto_expand_representations.0 = enabled;
    }
    /// Read whether an origin datum follows scene bounds; example: `view.origin_auto_resize(1, 0)`.
    pub(crate) fn origin_auto_resize(&self, document: u64, row: usize) -> bool {
        !self.origin_fixed_size.contains(&(document, row))
    }
    /// Toggle an origin datum independently; example: `view.toggle_origin_auto_resize(1, 0)`.
    pub(crate) fn toggle_origin_auto_resize(&mut self, document: u64, row: usize) {
        let key = (document, row);
        if !self.origin_fixed_size.remove(&key) {
            self.origin_fixed_size.insert(key);
        }
    }
    /// Release overrides for documents that have closed; example: `view.prune_origin_sizes(&state)`.
    pub(crate) fn prune_origin_sizes(&mut self, state: &GuiCommandState) {
        self.origin_fixed_size.retain(|(document, _)| {
            state.document == Some(*document)
                || state.documents.iter().any(|row| row.id == *document)
        });
    }
    /// Open or fold the whole tree on the next frame; example: the root row's commands.
    pub(crate) fn set_expansion(&mut self, open: bool) {
        self.expansion = Some(open);
    }
    /// A frame must follow so a dialog opens without waiting for an event.
    pub(crate) fn needs_frame(&self) -> bool {
        self.feature_expansion.is_some()
            || self.body_properties.needs_frame()
            || self.find.needs_frame()
            || self.geometry.needs_frame()
            || self.feature_properties.needs_frame()
            || self.sketch_delete.needs_frame()
            || self.representations.needs_frame()
    }
    pub(crate) fn sync_before_docking(&mut self, state: &GuiCommandState) {
        let suspended = state.browser.is_none();
        self.body_properties.sync_before_docking(state, suspended);
        self.geometry.sync_before_docking(state, suspended);
        self.feature_properties
            .sync_before_docking(state, suspended);
        self.find.set_suspended(suspended);
        self.relationships.sync_before_docking(state, suspended);
        self.sketch_delete.sync_before_docking(state);
        self.representations
            .sync_document(state.document, suspended);
    }
    /// Draw browser-owned windows independently of the current tree filter.
    pub(crate) fn dialogs(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        browser: &GuiModelBrowser,
        actions: &mut Vec<GuiShellAction>,
    ) {
        self.body_properties.panel(ui, state, browser, actions);
        self.relationships.panel(ui, state, browser, actions);
        self.geometry.panel(ui, state, actions);
        self.feature_properties.panel(ui, state, browser, actions);
        self.sketch_delete.panel(ui, state.document, actions);
        self.representations.dialogs(ui, state, actions);
    }
    /// A row chosen in the Relationships dialog reads as chosen in the tree.
    pub(crate) fn follow_relationships(&mut self) {
        if let Some(row) = self.relationships.take_chosen_origin() {
            self.selected_origin_row = Some(row);
            self.focused_origin_row = Some(row);
        }
    }
    pub(crate) fn set_origin_open(&mut self, open: Option<bool>) {
        if open.is_some() {
            self.origin_open_request = open;
        }
    }
    #[cfg(test)]
    pub(crate) fn set_search_for_test(&mut self, query: &str) {
        self.query = Some(query.into());
    }
    pub(crate) fn take_origin_open(&mut self) -> Option<bool> {
        self.origin_open_request.take()
    }
    /// Open or fold everything under Solid Bodies on the next frame; example: from its menu.
    pub(crate) fn set_bodies_expansion(&mut self, open: bool) {
        self.bodies_expansion = Some(open);
    }
    pub(crate) fn take_bodies_expansion(&mut self) -> Option<bool> {
        self.bodies_expansion.take()
    }
    pub(crate) fn take_feature_expansion(
        &mut self,
        feature: oblikovati_foundation::DatumFeatureId,
    ) -> Option<bool> {
        if self.feature_expansion.is_some_and(|(id, _)| id == feature) {
            return self.feature_expansion.take().map(|(_, open)| open);
        }
        None
    }
    /// Open one branch on the next frame; example: from its menu's Expand All Children.
    pub(crate) fn open_branch(&mut self, branch: BrowserBranch) {
        self.opened_branch = Some(branch);
    }
    /// This frame's tree opens the branch, once: later a user may close it again.
    pub(crate) fn take_opened_branch(&mut self, branch: BrowserBranch) -> bool {
        let opened = self.opened_branch == Some(branch);
        if opened {
            self.opened_branch = None;
        }
        opened
    }
    pub(crate) fn open_search(&mut self) {
        self.query.get_or_insert_with(String::new);
        self.focus_search = true;
    }
    /// True from the frame search is requested until the search input loses focus (#4447).
    pub(crate) fn search_wants_text(&self) -> bool {
        self.focus_search || self.search_focused_this_frame || self.representations.wants_text()
    }
    /// True while an inline representation rename field is open and owns Escape (#4429).
    pub(crate) fn has_inline_rename(&self) -> bool {
        self.representations.inline_rename.is_some()
    }
    fn search_field(&mut self, ui: &Ui) {
        self.search_focused_this_frame = false;
        let Some(query) = &mut self.query else { return };
        let [left, top] = ui.cursor_screen_pos();
        let (w, h) = (ui.content_region_avail()[0], ui.frame_height());
        let bounds = [[left, top], [left + w, top + h]];
        let draw = ui.get_window_draw_list();
        let bg = ui.style_color(imgui::StyleColor::FrameBg);
        draw_search_rect(&draw, bounds, bg, true);
        let (req, active) = draw_search_input(ui, query, &mut self.focus_search, w - 24.);
        self.search_focused_this_frame = req || active;
        let clear = draw_search_clear_button(ui, query.is_empty(), h);
        draw_search_outline(ui, &draw, bounds, active);
        if clear {
            self.close_or_clear();
        }
    }
    /// Show the whole tree again.
    pub(crate) fn close_search(&mut self) {
        self.query = None;
    }
    /// The first press clears a query; a press on an empty field closes it.
    fn close_or_clear(&mut self) {
        match &mut self.query {
            Some(query) if !query.is_empty() => query.clear(),
            _ => self.query = None,
        }
    }
    /// The text to search for, when there is one.
    pub(crate) fn query(&self) -> Option<&str> {
        self.query.as_deref().filter(|query| !query.is_empty())
    }
    /// The state for this frame's tree, once: a later frame lets a user open branches again.
    pub(crate) fn take_expansion(&mut self) -> Option<bool> {
        self.expansion.take()
    }
}
pub(crate) fn muted_menu_item(ui: &Ui, label: &str) {
    ui.menu_row_config(label).enabled(false).build();
    if ui.is_item_hovered_with_flags(imgui::ItemHoveredFlags::ALLOW_WHEN_DISABLED) {
        ui.tip_text("This command is not available in this build.");
    }
}
fn draw_search_rect(
    draw: &imgui::DrawListMut<'_>,
    bounds: [[f32; 2]; 2],
    color: [f32; 4],
    filled: bool,
) {
    let rect = draw.add_rect(bounds[0], bounds[1], color).rounding(4.);
    if filled {
        rect.filled(true).build()
    } else {
        rect.build()
    }
}
fn draw_search_outline(
    ui: &Ui,
    draw: &imgui::DrawListMut<'_>,
    bounds: [[f32; 2]; 2],
    active: bool,
) {
    let color = if active {
        imgui::StyleColor::NavHighlight
    } else {
        imgui::StyleColor::Border
    };
    draw_search_rect(draw, bounds, ui.style_color(color), false);
}
fn draw_search_input(ui: &Ui, query: &mut String, focus: &mut bool, width: f32) -> (bool, bool) {
    use imgui::{StyleColor, StyleVar};
    let _border = ui.push_style_var(StyleVar::FrameBorderSize(0.));
    ui.set_next_item_width(width.max(1.));
    let _field = ui.push_style_color(StyleColor::FrameBg, [0.; 4]);
    let _hint = ui.push_style_color(StyleColor::TextDisabled, ui.style_color(StyleColor::Text));
    let requested = std::mem::take(focus);
    if requested {
        ui.set_keyboard_focus_here();
    }
    ui.input_text("##browser-search", query)
        .hint(SEARCH_HINT)
        .build();
    ui.tell_field("Search", query);
    (requested, ui.is_item_active())
}
fn draw_search_clear_button(ui: &Ui, empty: bool, height: f32) -> bool {
    ui.same_line_with_spacing(0., 0.);
    let _bg = ui.push_style_color(imgui::StyleColor::Button, [0.; 4]);
    let clear = crate::widget_abi::button(ui, "×##browser-search-close", [24., height]);
    if ui.is_item_hovered() {
        ui.tip_text(if empty {
            "Close search"
        } else {
            "Clear search"
        });
    }
    clear
}
/// Where the query starts in a row, ignoring case; its length in bytes is the query's.
pub(crate) fn match_start(row: &str, query: &str) -> Option<usize> {
    row.to_lowercase().find(&query.to_lowercase())
}
#[path = "browser_search.rs"]
mod search;
pub(crate) use search::search_results;
#[cfg(test)]
use search::{matching_branches, matching_rows};

#[cfg(test)]
#[path = "browser_view/tests.rs"]
mod tests;
