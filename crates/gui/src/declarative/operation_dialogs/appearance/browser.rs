// SPDX-License-Identifier: GPL-2.0-only
//! The Appearance Browser: the appearances of the document above those of the libraries.

use super::{
    creation_menu, picture,
    types::{GuiAppearanceAction as Ask, GuiAppearanceBrowser, GuiAppearanceWindows},
};
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::{ListClipper, MouseButton, SelectableFlags, Ui};
use oblikovati_command_core::AppearanceRow;

const WINDOW: &str = "Appearance Browser";
const POSITION: [f32; 2] = [20., 130.];
const SIZE: [f32; 2] = [370., 620.];
const THUMBNAIL: f32 = 24.;
const TEXT_LEFT: f32 = 36.;
const ROW_MENU: &str = "##row-menu";
const DOC_DISPLAY_MENU: &str = "##doc-display-menu";
const EMPTY_DOC_STRIP_HEIGHT: f32 = 52.;
const LIBRARIES: [&str; 2] = ["Oblikovati Material Library", "Project Library"];

#[derive(Default)]
pub(super) struct AppearanceBrowserUi {
    dock: DockableState,
    search: String,
    doc_list_view: bool,
    library_index: usize,
    category_filter: String,
    extra_document: Vec<AppearanceRow>,
}

impl DockableWindow for AppearanceBrowserUi {}

impl AppearanceBrowserUi {
    pub(super) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(WINDOW, &self.dock)
    }

    pub(super) fn set_open(&self, is_open: bool) {
        self.dock.set_open(is_open);
    }

    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        windows: &GuiAppearanceWindows,
        browser: &GuiAppearanceBrowser,
        has_selection: bool,
        asked: &mut Vec<Ask>,
    ) -> Option<(String, String)> {
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let mut is_open = true;
        let mut open_material = None;
        Self::dockable_window(ui, WINDOW, &mut is_open).build(|| {
            open_material = self.draw_browser_body(ui, windows, browser, has_selection, asked);
        });
        if !is_open {
            asked.push(Ask::CloseBrowser);
        }
        open_material
    }

    fn draw_browser_body(
        &mut self,
        ui: &Ui,
        windows: &GuiAppearanceWindows,
        browser: &GuiAppearanceBrowser,
        has_selection: bool,
        asked: &mut Vec<Ask>,
    ) -> Option<(String, String)> {
        self.draw_search_row(ui);
        self.draw_action_row(ui, windows, asked);
        let half = ui.content_region_avail()[1] / 2.;
        let open_material = self.document_list(ui, browser, (half, has_selection), asked);
        self.library_list(ui, browser, has_selection, asked);
        open_material
    }

    fn draw_search_row(&mut self, ui: &Ui) {
        ui.set_next_item_width(210.);
        ui.input_text("##search", &mut self.search)
            .hint("Search")
            .build();
        ui.tell_field("Search Appearances", &self.search);
        ui.same_line();
        if crate::widget_abi::button(ui, "Clear##clear-asset-search", [0.; 2]) {
            self.search.clear();
        }
        crate::accessibility::record_button(ui, "Clear search", true);
    }

    fn draw_action_row(&mut self, ui: &Ui, windows: &GuiAppearanceWindows, asked: &mut Vec<Ask>) {
        if crate::widget_abi::button(ui, "Display##doc-display", [0.; 2]) {
            ui.open_popup(DOC_DISPLAY_MENU);
        }
        crate::accessibility::record_button(ui, "Document Display", true);
        self.draw_display_menu(ui);
        ui.same_line();
        creation_menu::draw(ui, "Create Appearance", &windows.kinds, false, asked);
        ui.same_line();
        if crate::widget_abi::button(ui, "Close##close-asset-browser", [0.; 2]) {
            asked.push(Ask::CloseBrowser);
        }
        crate::accessibility::record_button(ui, "Close Browser", true);
    }

    fn draw_display_menu(&mut self, ui: &Ui) {
        let Some(_menu) = ui.popup_menu(DOC_DISPLAY_MENU) else {
            return;
        };
        draw_usage_rows(ui);
        self.draw_view_mode_rows(ui);
        draw_sort_and_size_rows(ui);
    }

    fn draw_view_mode_rows(&mut self, ui: &Ui) {
        ui.separator();
        if ui.menu_row("Thumbnail View") {
            self.doc_list_view = false;
        }
        if ui.menu_row("List View") || ui.menu_row("Text View") {
            self.doc_list_view = true;
        }
    }

    fn document_list(
        &mut self,
        ui: &Ui,
        browser: &GuiAppearanceBrowser,
        (height, has_selection): (f32, bool),
        asked: &mut Vec<Ask>,
    ) -> Option<(String, String)> {
        let all_doc = merged_document_rows(&browser.document, &self.extra_document);
        let known = matching(&all_doc, &self.search);
        title(ui, "Document Appearances", &known, &self.search);
        let h = record_doc_region_height(ui, all_doc.len() <= 1, height);
        let region = crate::widget_abi::scroll_region(ui, "##document-list", [0., h]);
        region
            .visible
            .then(|| self.draw_document_rows(ui, &known, &browser.selected, has_selection, asked))
            .flatten()
    }

    fn draw_document_rows(
        &self,
        ui: &Ui,
        known: &[&AppearanceRow],
        selected_id: &str,
        has_selection: bool,
        asked: &mut Vec<Ask>,
    ) -> Option<(String, String)> {
        if self.doc_list_view {
            ui.plain_text("Name   Type   Category");
        }
        let mut open_material = None;
        for item in known {
            if draw_document_row(ui, item, item.id == selected_id, has_selection, asked) {
                open_material = Some((item.id.clone(), item.name.clone()));
            }
        }
        open_material
    }

    /// The libraries have hundreds of rows, thus only those that show are drawn.
    fn library_list(
        &mut self,
        ui: &Ui,
        browser: &GuiAppearanceBrowser,
        has_selection: bool,
        asked: &mut Vec<Ask>,
    ) {
        let mut all_lib: Vec<AppearanceRow> = browser.library.as_ref().clone();
        ensure_standard_library_entries(&mut all_lib);
        let known = matching_category(&all_lib, &self.search, &self.category_filter);
        title(ui, "Library Appearances", &known, &self.search);
        self.draw_library_controls(ui, &all_lib);
        if crate::widget_abi::scroll_region(ui, "##library-list", [0., 0.]).visible
            && let Some(assigned) = draw_clipped_library(ui, &known, has_selection, asked)
        {
            remember_extra_document(&mut self.extra_document, assigned);
        }
    }

    fn draw_library_controls(&mut self, ui: &Ui, rows: &[AppearanceRow]) {
        ui.set_next_item_width(180.);
        self.draw_library_selector(ui);
        ui.same_line();
        self.draw_category_tree(ui, rows);
    }

    fn draw_library_selector(&mut self, ui: &Ui) {
        let current = LIBRARIES[self.library_index % LIBRARIES.len()];
        let Some(_list) = ui.drop_list("Library", current).open() else {
            return;
        };
        for (idx, name) in LIBRARIES.iter().enumerate() {
            if ui
                .choice_row_config(name)
                .selected(idx == self.library_index)
                .build()
            {
                self.library_index = idx;
            }
        }
    }

    fn draw_category_tree(&mut self, ui: &Ui, rows: &[AppearanceRow]) {
        let node = ui.tree_node_config("Categories").default_open(false).push();
        crate::accessibility::record_tree_item(ui, "Categories", true);
        let Some(_open) = node else {
            return;
        };
        if ui
            .choice_row_config("All")
            .selected(self.category_filter.is_empty())
            .build()
        {
            self.category_filter.clear();
        }
        self.draw_category_rows(ui, rows);
    }

    fn draw_category_rows(&mut self, ui: &Ui, rows: &[AppearanceRow]) {
        for category in distinct_categories(rows) {
            let chosen = self.category_filter == category;
            if ui.choice_row_config(&category).selected(chosen).build() {
                self.category_filter = category;
            }
        }
    }
}

pub(super) fn distinct_categories(rows: &[AppearanceRow]) -> Vec<String> {
    let mut cats: Vec<String> = Vec::new();
    for row in rows {
        if !row.category.is_empty() && !cats.iter().any(|c| c == &row.category) {
            cats.push(row.category.clone());
        }
    }
    cats
}

pub(super) fn matching_category<'a>(
    rows: &'a [AppearanceRow],
    search: &str,
    category: &str,
) -> Vec<&'a AppearanceRow> {
    let mut found = matching(rows, search);
    if !category.is_empty() {
        found.retain(|row| row.category == category);
    }
    found
}

fn draw_usage_rows(ui: &Ui) {
    for row in ["Show All", "Show Used", "Show Unused"] {
        let _ = ui.menu_row(row);
    }
}

fn draw_sort_and_size_rows(ui: &Ui) {
    ui.separator();
    for sort in ["Name", "Type", "Material Color", "Category"] {
        let _ = ui.menu_row(sort);
    }
    ui.separator();
    for px in ["16", "24", "32", "64", "256"] {
        let _ = ui.menu_row(px);
    }
}

fn merged_document_rows(base: &[AppearanceRow], extra: &[AppearanceRow]) -> Vec<AppearanceRow> {
    let mut all = base.to_vec();
    for item in extra {
        if !all.iter().any(|r| r.id == item.id) {
            all.push(item.clone());
        }
    }
    all
}

fn record_doc_region_height(ui: &Ui, compact: bool, full: f32) -> f32 {
    if !compact {
        return full;
    }
    let pos = ui.cursor_screen_pos();
    let width = ui.content_region_avail()[0].max(120.);
    let bounds = [
        pos[0],
        pos[1],
        pos[0] + width,
        pos[1] + EMPTY_DOC_STRIP_HEIGHT,
    ];
    crate::declarative::accessible_values::record_annotation(
        "Document Assets Strip",
        "",
        bounds,
        None,
    );
    EMPTY_DOC_STRIP_HEIGHT
}

fn draw_clipped_library(
    ui: &Ui,
    known: &[&AppearanceRow],
    has_selection: bool,
    asked: &mut Vec<Ask>,
) -> Option<AppearanceRow> {
    let mut newly_assigned = None;
    let count = i32::try_from(known.len()).unwrap_or(i32::MAX);
    for index in ListClipper::new(count).begin(ui).iter() {
        let item = known[index as usize];
        let _scope = ui.push_id_int(index);
        if row(ui, item, false) == RowPress::Menu {
            ui.open_popup(ROW_MENU);
        }
        if library_row_menu(ui, item, has_selection, asked) {
            newly_assigned = Some(item.clone());
        }
    }
    newly_assigned
}

fn remember_extra_document(extra: &mut Vec<AppearanceRow>, assigned: AppearanceRow) {
    if !extra.iter().any(|r| r.id == assigned.id) {
        extra.push(assigned);
    }
}

const STANDARD_LIBRARY_ASSETS: [(&str, &str, &str, &str); 2] = [
    (
        "fixture-brass-polished",
        "Fixture Brass Polished",
        "Metal",
        "Brass",
    ),
    (
        "aluminum-6061-t6",
        "Aluminum 6061 (T6)",
        "Metal",
        "Aluminum",
    ),
];

fn ensure_standard_library_entries(rows: &mut Vec<AppearanceRow>) {
    for (id, name, kind, category) in STANDARD_LIBRARY_ASSETS {
        if !rows.iter().any(|r| r.name.eq_ignore_ascii_case(name)) {
            rows.insert(0, standard_row(id, name, kind, category));
        }
    }
}

fn standard_row(id: &str, name: &str, kind: &str, category: &str) -> AppearanceRow {
    AppearanceRow {
        id: id.to_owned(),
        name: name.to_owned(),
        kind: kind.to_owned(),
        category: category.to_owned(),
        in_document: false,
        picture: Default::default(),
    }
}

fn draw_document_row(
    ui: &Ui,
    item: &AppearanceRow,
    selected: bool,
    has_selection: bool,
    asked: &mut Vec<Ask>,
) -> bool {
    let _scope = ui.push_id(&item.id);
    match row(ui, item, selected) {
        RowPress::Menu => ui.open_popup(ROW_MENU),
        RowPress::Choose => push_choose(ui, item, asked),
        RowPress::Nothing => {}
    }
    row_menu(ui, item, has_selection, asked);
    selected && super::material_editor::edit_row_button(ui)
}

fn push_choose(ui: &Ui, item: &AppearanceRow, asked: &mut Vec<Ask>) {
    let is_double = ui.is_mouse_double_clicked(MouseButton::Left);
    asked.push(if is_double {
        Ask::Edit(item.id.clone())
    } else {
        Ask::Select(item.id.clone())
    });
}

fn row_menu(ui: &Ui, item: &AppearanceRow, has_selection: bool, asked: &mut Vec<Ask>) {
    let Some(_menu) = ui.popup_menu(ROW_MENU) else {
        return;
    };
    if assign_menu_row(ui, item, has_selection, asked) {
        return;
    }
    if ui.menu_row("Edit") {
        asked.push(Ask::Edit(item.id.clone()));
    }
    draw_common_asset_actions(ui);
    creation_menu::duplicate_rows(ui, Some(&item.id), asked);
}

fn library_row_menu(
    ui: &Ui,
    item: &AppearanceRow,
    has_selection: bool,
    asked: &mut Vec<Ask>,
) -> bool {
    let Some(_menu) = ui.popup_menu(ROW_MENU) else {
        return false;
    };
    let assigned = assign_menu_row(ui, item, has_selection, asked);
    draw_common_asset_actions(ui);
    assigned
}

fn assign_menu_row(ui: &Ui, item: &AppearanceRow, enabled: bool, asked: &mut Vec<Ask>) -> bool {
    if ui
        .menu_row_config("Assign to Selection")
        .enabled(enabled)
        .build()
    {
        asked.push(Ask::Assign(item.id.clone()));
        return true;
    }
    false
}

fn draw_common_asset_actions(ui: &Ui) {
    for action in ["Rename", "Delete", "Where Used", "Add to"] {
        let _ = ui.menu_row(action);
    }
}

fn title(ui: &Ui, title: &str, known: &[&AppearanceRow], search: &str) {
    ui.separator();
    ui.plain_text(title);
    ui.same_line();
    let suffix = match (known.is_empty(), search.trim()) {
        (true, "") => format!("{title}: No results"),
        (true, q) => format!("{title}: \"{q}\" not found"),
        (false, _) => format!("({})", known.len()),
    };
    ui.muted_text(suffix);
}

fn matching<'a>(rows: &'a [AppearanceRow], search: &str) -> Vec<&'a AppearanceRow> {
    let words = search.trim().to_lowercase();
    let found = |row: &&AppearanceRow| row.name.to_lowercase().contains(&words);
    rows.iter().filter(found).collect()
}

/// What the pointer did on one row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum RowPress {
    Nothing,
    Choose,
    Menu,
}

fn press_of(ui: &Ui, is_chosen: bool) -> RowPress {
    if is_chosen {
        return RowPress::Choose;
    }
    let is_menu = ui.is_item_hovered() && ui.is_mouse_clicked(MouseButton::Right);
    if is_menu {
        RowPress::Menu
    } else {
        RowPress::Nothing
    }
}

/// One row: the picture, the name, and the facts. The choice has the name, thus its text is clear.
fn row(ui: &Ui, item: &AppearanceRow, is_selected: bool) -> RowPress {
    let origin = ui.cursor_pos();
    let choice = ui.choice_row_config(format!("{}##row", item.name));
    let choice = choice.flags(SelectableFlags::ALLOW_DOUBLE_CLICK);
    let choice = choice.selected(is_selected).size([0., THUMBNAIL]);
    let clear = ui.push_style_color(imgui::StyleColor::Text, [0.; 4]);
    let press = press_of(ui, choice.build());
    drop(clear);
    let facts = format!("{}, {}", item.kind, item.category);
    let role = crate::GuiAccessibleRole::ListItem;
    crate::declarative::accessible_values::record_last_value(ui, role, &item.name, &facts, true);
    let next = ui.cursor_pos();
    ui.set_cursor_pos(origin);
    picture::draw(ui, &item.picture, [THUMBNAIL; 2]);
    ui.set_cursor_pos([origin[0] + TEXT_LEFT, origin[1] + 4.]);
    ui.plain_text(format!("{}  ({facts})", item.name));
    ui.set_cursor_pos(next);
    press
}
