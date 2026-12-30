// SPDX-License-Identifier: GPL-2.0-only
//! The Appearance Browser: the appearances of the document above those of the libraries.

use super::{
    super::text_fit,
    asset_display::{
        MenuParts, RowDisplay, RowOrder, RowView, category_tree, counted, display_menu,
    },
    browser_rows::{RowPress, row, title},
    creation_menu,
    rename::RenameDialog,
    types::{GuiAppearanceAction as Ask, GuiAppearanceBrowser, GuiAppearanceWindows},
};
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use imgui::{ListClipper, MouseButton, Ui};
use oblikovati_command_core::AppearanceRow;

const WINDOW: &str = "Appearance Browser";
const POSITION: [f32; 2] = [20., 130.];
const SIZE: [f32; 2] = [370., 620.];
const CREATE: &str = "Create Appearance";
const ROW_MENU: &str = "##row-menu";
const EMPTY_DOC_STRIP_HEIGHT: f32 = 52.;
const LIBRARIES: [&str; 2] = ["Oblikovati Material Library", "Project Library"];

const DOCUMENT_MENU: MenuParts = MenuParts {
    has_usage: true,
    has_kind: true,
};
const LIBRARY_MENU: MenuParts = MenuParts {
    has_usage: false,
    has_kind: true,
};

/// What the model tells about the use of the appearances.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Target<'a> {
    pub(super) has_selection: bool,
    /// The identity of each used appearance, with the name of what has it.
    pub(super) uses: &'a [(&'a str, String)],
}

impl<'a> Target<'a> {
    /// The names of what has the appearance `id`.
    fn users(self, id: &str) -> impl Iterator<Item = &'a str> {
        let own = self.uses.iter().filter(move |(used, _)| *used == id);
        own.map(|(_, name)| name.as_str())
    }
}

#[derive(Default)]
pub(super) struct AppearanceBrowserUi {
    dock: DockableState,
    search: String,
    /// The document region and the library region.
    displays: [RowDisplay; 2],
    library_index: usize,
    category_filter: String,
    rename: RenameDialog,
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
        target: Target<'_>,
        asked: &mut Vec<Ask>,
    ) {
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let mut is_open = true;
        Self::dockable_window(ui, WINDOW, &mut is_open).build(|| {
            self.draw_browser_body(ui, windows, browser, target, asked);
        });
        if !is_open {
            asked.push(Ask::CloseBrowser);
        }
    }

    pub(super) fn draw_browser_body(
        &mut self,
        ui: &Ui,
        windows: &GuiAppearanceWindows,
        browser: &GuiAppearanceBrowser,
        target: Target<'_>,
        asked: &mut Vec<Ask>,
    ) {
        self.draw_search_row(ui);
        self.draw_action_row(ui, windows, asked);
        // The editor shows the refusal when it is open.
        if windows.editor.is_none() && !windows.refusal.is_empty() {
            ui.plain_text_wrapped(&windows.refusal);
        }
        let half = ui.content_region_avail()[1] / 2.;
        self.document_list(ui, browser, (half, target), asked);
        self.library_list(ui, browser, target, asked);
        self.rename.draw(ui, asked);
    }

    fn draw_search_row(&mut self, ui: &Ui) {
        let clear = text_fit::button_width(ui, "Clear");
        ui.set_next_item_width(text_fit::field_width(ui, 210., clear));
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
        creation_menu::draw(ui, CREATE, &windows.kinds, false, asked);
        text_fit::same_line_if_fits(ui, text_fit::button_width(ui, "Close"));
        if crate::widget_abi::button(ui, "Close##close-asset-browser", [0.; 2]) {
            asked.push(Ask::CloseBrowser);
        }
        crate::accessibility::record_button(ui, "Close Browser", true);
    }

    fn document_list(
        &mut self,
        ui: &Ui,
        browser: &GuiAppearanceBrowser,
        (height, target): (f32, Target<'_>),
        asked: &mut Vec<Ask>,
    ) {
        let display = self.displays[0];
        let mut known = matching(&browser.document, &self.search);
        known.retain(|row| display.usage.shows(target.users(&row.id).next().is_some()));
        sort(&mut known, display.order);
        title(ui, "Document Appearances", known.len(), &self.search);
        display_menu(ui, "Document Display", &mut self.displays[0], DOCUMENT_MENU);
        let h = record_doc_region_height(ui, browser.document.len() <= 1, height);
        let region = crate::widget_abi::scroll_region(ui, "##document-list", [0., h]);
        if region.visible {
            self.draw_document_rows(ui, &known, &browser.selected, target, asked);
        }
    }

    fn draw_document_rows(
        &mut self,
        ui: &Ui,
        known: &[&AppearanceRow],
        selected_id: &str,
        target: Target<'_>,
        asked: &mut Vec<Ask>,
    ) {
        let side = self.displays[0].picture_side(ui);
        column_names(ui, self.displays[0].view);
        for item in known {
            let look = (side, item.id == selected_id);
            if draw_document_row(ui, item, look, target, asked) {
                self.rename.begin(item);
            }
        }
    }

    /// The libraries have hundreds of rows, thus only those that show are drawn.
    fn library_list(
        &mut self,
        ui: &Ui,
        browser: &GuiAppearanceBrowser,
        target: Target<'_>,
        asked: &mut Vec<Ask>,
    ) {
        let mut known = matching_category(&browser.library, &self.search, &self.category_filter);
        sort(&mut known, self.displays[1].order);
        title(ui, "Library Appearances", known.len(), &self.search);
        display_menu(ui, "Library Display", &mut self.displays[1], LIBRARY_MENU);
        let found = matching(&browser.library, &self.search);
        self.draw_library_controls(ui, &counted(found.iter().map(|row| row.category.as_str())));
        let side = self.displays[1].picture_side(ui);
        if crate::widget_abi::scroll_region(ui, "##library-list", [0., 0.]).visible {
            draw_clipped_library(ui, &known, (side, target), asked);
        }
    }

    fn draw_library_controls(&mut self, ui: &Ui, categories: &[(String, usize)]) {
        ui.set_next_item_width(text_fit::field_width(ui, 180., 0.));
        self.draw_library_selector(ui);
        let is_search = !self.search.trim().is_empty();
        let tree = ("Categories", is_search);
        category_tree(ui, tree, &mut self.category_filter, categories);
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
}

/// Rows with one type, color or category stay in the order of their names.
pub(super) fn sort(rows: &mut [&AppearanceRow], order: RowOrder) {
    rows.sort_by_cached_key(|row| {
        let first = match order {
            RowOrder::Name => String::new(),
            RowOrder::Kind => row.kind.clone(),
            RowOrder::Color => format!("{:03?}", middle_color(row)),
            RowOrder::Category => row.category.clone(),
        };
        (first, row.name.to_lowercase(), row.id.clone())
    });
}

/// The middle of the picture shows the color of the body; the corners show the background.
fn middle_color(row: &AppearanceRow) -> Option<[u8; 3]> {
    let [width, height] = row.picture.extent.map(|side| side as usize);
    let middle = width * (height / 2) + width / 2;
    row.picture.rgb.get(middle).copied()
}

/// Thumbnails need no names of columns.
fn column_names(ui: &Ui, view: RowView) {
    if view != RowView::Thumbnail {
        ui.plain_text("Name   Type   Category");
    }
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

/// Document rows with one row or less take a strip only, thus the library has more room.
pub(super) fn record_doc_region_height(ui: &Ui, compact: bool, full: f32) -> f32 {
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
    (side, target): (f32, Target<'_>),
    asked: &mut Vec<Ask>,
) {
    let count = i32::try_from(known.len()).unwrap_or(i32::MAX);
    for index in ListClipper::new(count).begin(ui).iter() {
        let item = known[index as usize];
        let _scope = ui.push_id_int(index);
        if row(ui, item, (side, false)) == RowPress::Menu {
            ui.open_popup(ROW_MENU);
        }
        library_row_menu(ui, item, target, asked);
    }
}

/// The answer is `true` when the user wants another name for the appearance.
fn draw_document_row(
    ui: &Ui,
    item: &AppearanceRow,
    look: (f32, bool),
    target: Target<'_>,
    asked: &mut Vec<Ask>,
) -> bool {
    let _scope = ui.push_id(&item.id);
    match row(ui, item, look) {
        RowPress::Menu => ui.open_popup(ROW_MENU),
        RowPress::Choose => push_choose(ui, item, asked),
        RowPress::Nothing => {}
    }
    row_menu(ui, item, target, asked)
}

fn push_choose(ui: &Ui, item: &AppearanceRow, asked: &mut Vec<Ask>) {
    let is_double = ui.is_mouse_double_clicked(MouseButton::Left);
    asked.push(if is_double {
        Ask::Edit(item.id.clone())
    } else {
        Ask::Select(item.id.clone())
    });
}

fn row_menu(ui: &Ui, item: &AppearanceRow, target: Target<'_>, asked: &mut Vec<Ask>) -> bool {
    let Some(_menu) = ui.popup_menu(ROW_MENU) else {
        return false;
    };
    if assign_menu_row(ui, item, target, asked) {
        return false;
    }
    if ui.menu_row("Edit") {
        asked.push(Ask::Edit(item.id.clone()));
    }
    let renames = draw_asset_actions(ui, item, target, asked);
    creation_menu::duplicate_rows(ui, Some(&item.id), asked);
    renames
}

fn library_row_menu(ui: &Ui, item: &AppearanceRow, target: Target<'_>, asked: &mut Vec<Ask>) {
    let Some(_menu) = ui.popup_menu(ROW_MENU) else {
        return;
    };
    assign_menu_row(ui, item, target, asked);
    draw_asset_actions(ui, item, target, asked);
}

fn assign_menu_row(
    ui: &Ui,
    item: &AppearanceRow,
    target: Target<'_>,
    asked: &mut Vec<Ask>,
) -> bool {
    if ui
        .menu_row_config("Assign to Selection")
        .enabled(target.has_selection)
        .build()
    {
        asked.push(Ask::Assign(item.id.clone()));
        return true;
    }
    false
}

/// The answer is `true` for a press on Rename. An appearance of a library has no Rename and no
/// Delete, because other documents can use it.
fn draw_asset_actions(
    ui: &Ui,
    item: &AppearanceRow,
    target: Target<'_>,
    asked: &mut Vec<Ask>,
) -> bool {
    let row = |name| ui.menu_row_config(name).enabled(item.in_document).build();
    let renames = row("Rename");
    if row("Delete") {
        asked.push(Ask::Delete(item.id.clone()));
    }
    draw_users(ui, item, target);
    draw_destination(ui, item, asked);
    renames
}

/// An appearance goes from a library into the document, or the other way.
fn draw_destination(ui: &Ui, item: &AppearanceRow, asked: &mut Vec<Ask>) {
    let Some(_places) = ui.sub_menu("Add to") else {
        return;
    };
    let (place, ask): (_, fn(String) -> Ask) = if item.in_document {
        ("Project Library", Ask::AddToProject)
    } else {
        ("Document", Ask::AddToDocument)
    };
    if ui.menu_row(place) {
        asked.push(ask(item.id.clone()));
    }
}

fn draw_users(ui: &Ui, item: &AppearanceRow, target: Target<'_>) {
    let Some(_users) = ui.sub_menu("Where Used") else {
        return;
    };
    let mut users = target.users(&item.id).peekable();
    if users.peek().is_none() {
        ui.muted_text(format!("{} is not used", item.name));
    }
    for name in users {
        ui.plain_text(name);
    }
}

fn matching<'a>(rows: &'a [AppearanceRow], search: &str) -> Vec<&'a AppearanceRow> {
    let words = search.trim().to_lowercase();
    let found = |row: &&AppearanceRow| row.name.to_lowercase().contains(&words);
    rows.iter().filter(found).collect()
}
