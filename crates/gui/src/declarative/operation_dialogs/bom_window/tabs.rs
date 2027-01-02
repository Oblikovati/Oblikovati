// SPDX-License-Identifier: GPL-2.0-only
//! The tabs Model Data, Structured, and Parts Only, and the menu of a tab.

use super::GuiBillAction;
use super::dialogs::Dialog;
use crate::accessible_controls::AccessibleControls;
use imgui::{MouseButton, TabItem, TabItemFlags, Ui};
use oblikovati_command_core::{BillChange, BillTable, BillView};

const MENU: &str = "##bom-tab-menu";

#[derive(Default)]
pub(super) struct TabMenu {
    /// The tab that the user clicked with the right button last.
    view: BillView,
    /// The view that the host showed in the last frame.
    shown: Option<BillView>,
}

impl TabMenu {
    /// Draw the tabs; the result is the dialog that the user opened.
    pub(super) fn draw(
        &mut self,
        ui: &Ui,
        table: &BillTable,
        asked: &mut Vec<GuiBillAction>,
    ) -> Option<Dialog> {
        // ImGui also keeps a selected tab, thus a new view of the host must select its tab there.
        let follows_host = self.shown.replace(table.view) != Some(table.view);
        let clicked = ui
            .tab_bar("##bom-views")
            .and_then(|_bar| draw_view_tabs(ui, table, follows_host, asked));
        // Model Data is always there, thus it has no menu.
        if let Some(view) = clicked.filter(|view| *view != BillView::ModelData) {
            self.view = view;
            ui.open_popup(MENU);
        }
        self.menu(ui, table, asked)
    }

    fn menu(&self, ui: &Ui, table: &BillTable, asked: &mut Vec<GuiBillAction>) -> Option<Dialog> {
        let _menu = ui.popup_menu(MENU)?;
        let settings = table.settings_of(self.view);
        for (label, enabled) in [("Enable BOM View", true), ("Disable BOM View", false)] {
            let is_now = settings.enabled == enabled;
            if ui.menu_row_config(label).selected(is_now).build() && !is_now {
                let mut settings = settings.clone();
                settings.enabled = enabled;
                let change = BillChange::Settings(self.view, Box::new(settings));
                asked.push(GuiBillAction::Change(change));
            }
        }
        let properties = ui.menu_row_config("View Properties");
        let opened = properties.enabled(settings.enabled).build();
        opened.then(|| Dialog::view_properties(self.view, settings))
    }
}

/// True when ImGui shows the page of this tab.
fn draw_view_tabs(
    ui: &Ui,
    table: &BillTable,
    follows_host: bool,
    asked: &mut Vec<GuiBillAction>,
) -> Option<BillView> {
    let mut clicked = None;
    for view in BillView::ALL {
        let is_open = tab(ui, table, view, follows_host);
        if ui.is_item_clicked_with_button(MouseButton::Right) {
            clicked = Some(view);
        }
        if is_open && view != table.view && !follows_host {
            asked.push(GuiBillAction::Show(view));
        }
    }
    clicked
}

fn tab(ui: &Ui, table: &BillTable, view: BillView, follows_host: bool) -> bool {
    let label = label(table, view);
    let flags = match follows_host && view == table.view {
        true => TabItemFlags::SET_SELECTED,
        false => TabItemFlags::empty(),
    };
    let is_open = TabItem::new(&label).flags(flags).begin(ui).is_some();
    let role = crate::GuiAccessibleRole::Tab;
    crate::accessibility::record_last_item_checked(ui, role, &label, true, Some(is_open));
    is_open
}

/// The ID after `###` keeps the tab selected when its text changes.
fn label(table: &BillTable, view: BillView) -> String {
    let name = view.label();
    let is_off = view != BillView::ModelData && !table.settings_of(view).enabled;
    let state = if is_off { " (Disabled)" } else { "" };
    format!("{name}{state}###bom-{name}")
}
