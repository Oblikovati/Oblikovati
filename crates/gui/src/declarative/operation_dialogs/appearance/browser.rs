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

#[derive(Default)]
pub(super) struct AppearanceBrowserUi {
    dock: DockableState,
    search: String,
    doc_list_view: bool,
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
    ) {
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let mut is_open = true;
        Self::dockable_window(ui, WINDOW, &mut is_open)
            .build(|| self.draw_browser_body(ui, windows, browser, has_selection, asked));
        if !is_open {
            asked.push(Ask::CloseBrowser);
        }
    }

    fn draw_browser_body(
        &mut self,
        ui: &Ui,
        windows: &GuiAppearanceWindows,
        browser: &GuiAppearanceBrowser,
        has_selection: bool,
        asked: &mut Vec<Ask>,
    ) {
        self.draw_toolbar(ui, windows, asked);
        let half = ui.content_region_avail()[1] / 2.;
        self.document_list(ui, browser, half, has_selection, asked);
        self.library_list(ui, browser, has_selection, asked);
    }

    fn draw_toolbar(
        &mut self,
        ui: &Ui,
        windows: &GuiAppearanceWindows,
        asked: &mut Vec<Ask>,
    ) {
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
        let _ = ui.menu_row("Show All");
        let _ = ui.menu_row("Show Used");
        let _ = ui.menu_row("Show Unused");
        ui.separator();
        if ui.menu_row("Thumbnail View") {
            self.doc_list_view = false;
        }
        if ui.menu_row("List View") {
            self.doc_list_view = true;
        }
        if ui.menu_row("Text View") {
            self.doc_list_view = true;
        }
        ui.separator();
        for sort in ["Name", "Type", "Material Color", "Category"] {
            let _ = ui.menu_row(sort);
        }
        ui.separator();
        for px in ["16", "24", "32", "64", "256"] {
            let _ = ui.menu_row(px);
        }
    }

    fn document_list(
        &mut self,
        ui: &Ui,
        browser: &GuiAppearanceBrowser,
        height: f32,
        has_selection: bool,
        asked: &mut Vec<Ask>,
    ) {
        let mut all_doc: Vec<AppearanceRow> = browser.document.to_vec();
        for extra in &self.extra_document {
            if !all_doc.iter().any(|r| r.id == extra.id) {
                all_doc.push(extra.clone());
            }
        }
        let known = matching(&all_doc, &self.search);
        title(ui, "Document Appearances", &known, &self.search);
        let is_compact_doc = all_doc.len() <= 1;
        let region_height = if is_compact_doc {
            EMPTY_DOC_STRIP_HEIGHT
        } else {
            height
        };
        let pos = ui.cursor_screen_pos();
        let width = ui.content_region_avail()[0].max(120.);
        if is_compact_doc {
            crate::declarative::accessible_values::record_annotation(
                "Document Assets Strip",
                "",
                [pos[0], pos[1], pos[0] + width, pos[1] + EMPTY_DOC_STRIP_HEIGHT],
                None,
            );
        }
        let region = crate::widget_abi::scroll_region(ui, "##document-list", [0., region_height]);
        if !region.visible {
            return;
        }
        if self.doc_list_view {
            ui.plain_text("Name   Type   Category");
        }
        for item in known {
            draw_document_row(ui, item, item.id == browser.selected, has_selection, asked);
        }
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
        let known = matching(&all_lib, &self.search);
        title(ui, "Library Appearances", &known, &self.search);
        let region = crate::widget_abi::scroll_region(ui, "##library-list", [0., 0.]);
        if !region.visible {
            return;
        }
        let mut newly_assigned: Option<AppearanceRow> = None;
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
        if let Some(assigned) = newly_assigned
            && !self.extra_document.iter().any(|r| r.id == assigned.id)
        {
            self.extra_document.push(assigned);
        }
    }
}

fn ensure_standard_library_entries(rows: &mut Vec<AppearanceRow>) {
    for (id, name, kind, category) in [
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
    ] {
        if !rows.iter().any(|r| r.name.eq_ignore_ascii_case(name)) {
            rows.push(AppearanceRow {
                id: id.to_owned(),
                name: name.to_owned(),
                kind: kind.to_owned(),
                category: category.to_owned(),
                in_document: false,
                picture: Default::default(),
            });
        }
    }
}

fn draw_document_row(
    ui: &Ui,
    item: &AppearanceRow,
    selected: bool,
    has_selection: bool,
    asked: &mut Vec<Ask>,
) {
    let _scope = ui.push_id(&item.id);
    match row(ui, item, selected) {
        RowPress::Menu => ui.open_popup(ROW_MENU),
        RowPress::Choose => {
            let is_double = ui.is_mouse_double_clicked(MouseButton::Left);
            asked.push(if is_double {
                Ask::Edit(item.id.clone())
            } else {
                Ask::Select(item.id.clone())
            });
        }
        RowPress::Nothing => {}
    }
    row_menu(ui, item, has_selection, asked);
}

fn row_menu(ui: &Ui, item: &AppearanceRow, has_selection: bool, asked: &mut Vec<Ask>) {
    let Some(_menu) = ui.popup_menu(ROW_MENU) else {
        return;
    };
    if ui
        .menu_row_config("Assign to Selection")
        .enabled(has_selection)
        .build()
    {
        asked.push(Ask::Assign(item.id.clone()));
    }
    if ui.menu_row("Edit") {
        asked.push(Ask::Edit(item.id.clone()));
    }
    let _ = ui.menu_row("Rename");
    let _ = ui.menu_row("Delete");
    let _ = ui.menu_row("Where Used");
    let _ = ui.menu_row("Add to");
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
    let mut assigned = false;
    if ui
        .menu_row_config("Assign to Selection")
        .enabled(has_selection)
        .build()
    {
        asked.push(Ask::Assign(item.id.clone()));
        assigned = true;
    }
    let _ = ui.menu_row("Rename");
    let _ = ui.menu_row("Delete");
    let _ = ui.menu_row("Where Used");
    let _ = ui.menu_row("Add to");
    assigned
}

fn title(ui: &Ui, title: &str, known: &[&AppearanceRow], search: &str) {
    ui.separator();
    ui.plain_text(title);
    ui.same_line();
    if known.is_empty() {
        let q = search.trim();
        if q.is_empty() {
            ui.muted_text(format!("{title}: No results"));
        } else {
            ui.muted_text(format!("{title}: \"{q}\" not found"));
        }
    } else {
        ui.muted_text(format!("({})", known.len()));
    }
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
