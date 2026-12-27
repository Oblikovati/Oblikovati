// SPDX-License-Identifier: GPL-2.0-only
//! The general tables of a sheet in the Model Browser, with their menu (#4399).

use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiAccessibleRole, GuiDrawingSheetAction as Sheet, GuiShellAction,
    accessibility::{menu_item, menu_item_enabled, record_last_item_checked},
    application::workspace_layout::browser_view::BrowserView,
    browser::browser_art::prefix,
    declarative::GuiSelectedTable,
    icons::IconGlyph,
};
use imgui::{MouseButton, Ui};

pub(crate) struct DrawingTableRow<'a> {
    pub ui: &'a Ui,
    pub drawing: Option<u64>,
    /// The table that has the marks on the sheet.
    pub selected: Option<&'a GuiSelectedTable>,
    /// The name of the table of this row.
    pub table: &'a str,
}

type Actions = Vec<GuiShellAction>;

impl DrawingTableRow<'_> {
    /// Show the row with its label, which also names the source file.
    pub(crate) fn show(&self, label: &str, browser: &mut BrowserView, actions: &mut Actions) {
        let ui = self.ui;
        let (id, is_selected) = (self.table, self.own_selection().is_some());
        let clicked = ui
            .choice_row_config(format!("     {label}###draw-table-{id}"))
            .selected(is_selected)
            .build();
        record_last_item_checked(
            ui,
            GuiAccessibleRole::TreeItem,
            label,
            true,
            Some(is_selected),
        );
        let [x, y] = ui.item_rect_min();
        prefix(ui, browser, IconGlyph::DrawingGeneralTable, [x + 2., y]);
        self.handle_row_events(id, clicked, browser, actions);
    }

    fn handle_row_events(
        &self,
        id: &str,
        clicked: bool,
        browser: &mut BrowserView,
        actions: &mut Actions,
    ) {
        let hovered = self.ui.is_item_hovered();
        let opens_menu = hovered && self.ui.is_mouse_released(MouseButton::Right);
        if clicked || opens_menu {
            self.select(browser, actions);
        }
        if hovered && self.ui.is_mouse_double_clicked(MouseButton::Left) {
            self.edit(actions);
        }
        self.handle_row_menu(id, opens_menu, actions);
    }

    fn handle_row_menu(&self, id: &str, opens_menu: bool, actions: &mut Actions) {
        let menu = format!("##table-menu-{id}");
        if opens_menu {
            self.ui.open_popup(&menu);
        }
        if let Some(_menu) = self.ui.popup_menu(&menu) {
            self.menu(actions);
        }
    }

    fn select(&self, browser: &mut BrowserView, actions: &mut Actions) {
        browser.selected_row = None;
        browser.selected_drawing_view = None;
        browser.selected_drawing_item = None;
        self.act(actions, |drawing, table| Sheet::SelectTable {
            drawing,
            table,
        });
    }

    fn edit(&self, actions: &mut Actions) {
        self.act(actions, |drawing, table| Sheet::EditTable {
            drawing,
            table,
        });
    }

    fn own_selection(&self) -> Option<&GuiSelectedTable> {
        self.selected.filter(|it| it.name == self.table)
    }

    fn menu(&self, actions: &mut Actions) {
        let ui = self.ui;
        if menu_item(ui, "Edit") {
            self.edit(actions);
        }
        let outdated = self.own_selection().is_some_and(|it| it.is_outdated);
        if menu_item_enabled(ui, "Update", outdated) {
            self.act(actions, |drawing, table| Sheet::UpdateTable {
                drawing,
                table,
            });
        }
        if let Some(_rows) = ui.sub_menu("Table") {
            menu_item_enabled(ui, "Split Table", false);
            menu_item_enabled(ui, "Un-split Table", false);
        }
        if let Some(_rows) = ui.sub_menu("Rotate") {
            self.turn_rows(actions);
        }
    }

    fn turn_rows(&self, actions: &mut Actions) {
        for (label, clockwise) in [("Rotate 90 CW", true), ("Rotate 90 CCW", false)] {
            if menu_item(self.ui, label) {
                self.act(actions, |drawing, table| Sheet::TurnTable {
                    drawing,
                    table,
                    clockwise,
                });
            }
        }
    }

    fn act(&self, actions: &mut Actions, action: impl FnOnce(u64, String) -> Sheet) {
        let action = self
            .drawing
            .map(|drawing| action(drawing, self.table.to_owned()));
        actions.extend(action.map(GuiShellAction::DrawingSheet));
    }
}
