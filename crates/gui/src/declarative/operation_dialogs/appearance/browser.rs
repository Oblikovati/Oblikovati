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

#[derive(Default)]
pub(super) struct AppearanceBrowserUi {
    dock: DockableState,
    search: String,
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
        asked: &mut Vec<Ask>,
    ) {
        Self::fit_dockable(ui, WINDOW, POSITION, SIZE);
        let mut is_open = true;
        let search = &mut self.search;
        Self::dockable_window(ui, WINDOW, &mut is_open)
            .build(|| draw_browser_body(ui, windows, browser, search, asked));
        if !is_open {
            asked.push(Ask::CloseBrowser);
        }
    }
}

fn draw_browser_body(
    ui: &Ui,
    windows: &GuiAppearanceWindows,
    browser: &GuiAppearanceBrowser,
    search: &mut String,
    asked: &mut Vec<Ask>,
) {
    ui.set_next_item_width(180.);
    ui.input_text("##search", search).hint("Search").build();
    ui.tell_field("Search Appearances", search);
    ui.same_line();
    creation_menu::draw(ui, "Create Appearance", &windows.kinds, false, asked);
    let half = ui.content_region_avail()[1] / 2.;
    document_list(ui, browser, search, half, asked);
    library_list(ui, browser, search);
}

fn document_list(
    ui: &Ui,
    browser: &GuiAppearanceBrowser,
    search: &str,
    height: f32,
    asked: &mut Vec<Ask>,
) {
    let known = matching(&browser.document, search);
    title(ui, "Document Appearances", &known);
    let region = crate::widget_abi::scroll_region(ui, "##document-list", [0., height]);
    if !region.visible {
        return;
    }
    for item in known {
        draw_document_row(ui, item, item.id == browser.selected, asked);
    }
}

fn draw_document_row(ui: &Ui, item: &AppearanceRow, selected: bool, asked: &mut Vec<Ask>) {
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
    row_menu(ui, item, asked);
}

fn row_menu(ui: &Ui, item: &AppearanceRow, asked: &mut Vec<Ask>) {
    let Some(_menu) = ui.popup_menu(ROW_MENU) else {
        return;
    };
    if ui.menu_row("Assign to Selection") {
        asked.push(Ask::Assign(item.id.clone()));
    }
    if ui.menu_row("Edit") {
        asked.push(Ask::Edit(item.id.clone()));
    }
    creation_menu::duplicate_rows(ui, Some(&item.id), asked);
}

/// The libraries have hundreds of rows, thus only those that show are drawn.
fn library_list(ui: &Ui, browser: &GuiAppearanceBrowser, search: &str) {
    let known = matching(&browser.library, search);
    title(ui, "Library Appearances", &known);
    let region = crate::widget_abi::scroll_region(ui, "##library-list", [0., 0.]);
    if !region.visible {
        return;
    }
    let count = i32::try_from(known.len()).unwrap_or(i32::MAX);
    for index in ListClipper::new(count).begin(ui).iter() {
        let _scope = ui.push_id_int(index);
        row(ui, known[index as usize], false);
    }
}

fn title(ui: &Ui, title: &str, known: &[&AppearanceRow]) {
    ui.separator();
    ui.plain_text(title);
    ui.same_line();
    if known.is_empty() {
        ui.muted_text(format!("{title}: No results"));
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
