// SPDX-License-Identifier: GPL-2.0-only
//! The Bill of Materials window of an assembly (#4433). It stays open while the user works in
//! the model, thus it can be docked. The host owns the shown view and the table.

mod column_choice;
mod custom_columns;
mod dialogs;
mod exporting;
mod renumber;
mod sorting;
mod table;
mod tabs;
mod types;
mod view_properties;
mod widths;

pub use types::{
    GuiBillAction, GuiBillExport, GuiBillExportOptions, GuiBillFormat, GuiBillNotice, GuiBillWindow,
};

use super::rows::button;
use crate::accessible_controls::AccessibleControls;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::icons::GuiRibbonIcons;
use crate::{GuiCommandState, GuiShellAction};
use dialogs::{Dialog, DialogHost, Turn};
use imgui::Ui;

const TITLE: &str = "Bill of Materials";
const POSITION: [f32; 2] = [220., 200.];
const SIZE: [f32; 2] = [860., 460.];

/// What stays between two frames of the window.
#[derive(Default)]
pub(crate) struct BomWindowUi {
    dock: DockableState,
    table: table::TableUi,
    tab_menu: tabs::TabMenu,
    dialogs: DialogHost,
}

impl DockableWindow for BomWindowUi {}

impl BomWindowUi {
    pub(crate) fn register_dockable(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>(TITLE, &self.dock)
    }

    pub(crate) fn sync_before_docking(&self, state: &GuiCommandState) {
        self.dock.set_open(state.bill_window.is_some());
    }

    pub(crate) fn draw(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        icons: &GuiRibbonIcons,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(bill) = &state.bill_window else {
            return self.reset_closed();
        };
        Self::fit_dockable(ui, TITLE, POSITION, SIZE);
        let (mut asked, mut open) = (Vec::new(), true);
        Self::dockable_window(ui, TITLE, &mut open)
            .without_scroll()
            .build(|| self.contents(ui, bill, icons, &mut asked));
        self.finish_draw(ui, bill, open, asked, actions);
    }

    fn finish_draw(
        &mut self,
        ui: &Ui,
        bill: &GuiBillWindow,
        open: bool,
        mut asked: Vec<GuiBillAction>,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let mut turn = Turn {
            bill,
            actions: &mut asked,
        };
        self.dialogs.draw(ui, &mut turn);
        if !open {
            asked.push(GuiBillAction::Close);
        }
        actions.extend(asked.into_iter().map(GuiShellAction::Bill));
    }

    fn reset_closed(&mut self) {
        self.dialogs.close();
        self.tab_menu = tabs::TabMenu::default();
        self.table.start_again();
    }

    fn contents(
        &mut self,
        ui: &Ui,
        bill: &GuiBillWindow,
        icons: &GuiRibbonIcons,
        asked: &mut Vec<GuiBillAction>,
    ) {
        self.toolbar(ui, bill);
        self.cell_value(ui, bill);
        let opened = self.tab_menu.draw(ui, &bill.table, asked);
        self.dialogs.show(opened);
        let footer = ui.frame_height_with_spacing() + 6.;
        let size = [0., (ui.content_region_avail()[1] - footer).max(60.)];
        let opened = self.table.draw(ui, &bill.table, icons, size, asked);
        self.dialogs.show(opened);
        self.footer(ui, bill, asked);
    }

    fn toolbar(&mut self, ui: &Ui, bill: &GuiBillWindow) {
        let table = &bill.table;
        let shown = table.settings_of(table.view).enabled;
        let rows = self.table.selected_rows();
        let can_export = !exporting::views(table).is_empty();
        let has_items = shown && table.view.columns().contains(&"Item");
        let dialogs = &mut self.dialogs;
        toolbar_dialog(ui, dialogs, "Export Bill of Materials", can_export, || {
            Dialog::export_view(table)
        });
        ui.same_line();
        toolbar_dialog(ui, dialogs, "Item Renumber", has_items, || {
            Dialog::renumber(rows)
        });
        ui.same_line();
        draw_toolbar_tail(ui, dialogs, table, shown);
    }

    /// The full text of the selected cell; a narrow column can hide the end of it.
    fn cell_value(&self, ui: &Ui, bill: &GuiBillWindow) {
        let mut value = self.table.cell_text(&bill.table).to_owned();
        ui.align_text_to_frame_padding();
        ui.plain_text("Cell Value:");
        ui.same_line();
        ui.set_next_item_width(-1.);
        let field = ui.input_text("##bom-cell-value", &mut value);
        let _ = field.read_only(true).build();
        ui.tell_field("Cell Value:", &value);
    }

    fn footer(&mut self, ui: &Ui, bill: &GuiBillWindow, asked: &mut Vec<GuiBillAction>) {
        if button(ui, "Help", true) {
            self.dialogs.show(Some(Dialog::Help));
        }
        ui.same_line();
        if button(ui, "Import", true) {
            self.dialogs.show(Some(Dialog::load_customization(bill)));
        }
        ui.same_line();
        if button(ui, "Export", true) {
            self.dialogs.show(Some(Dialog::save_customization(bill)));
        }
        ui.same_line();
        if button(ui, "Done", true) {
            asked.push(GuiBillAction::Close);
        }
    }
}

fn draw_toolbar_tail(
    ui: &Ui,
    dialogs: &mut DialogHost,
    table: &oblikovati_command_core::BillTable,
    shown: bool,
) {
    toolbar_dialog(ui, dialogs, "Add Custom Property Columns", true, || {
        Dialog::custom_columns(table)
    });
    ui.same_line();
    toolbar_dialog(ui, dialogs, "Sort", shown, || Dialog::sort(table));
}

fn toolbar_dialog(
    ui: &Ui,
    dialogs: &mut DialogHost,
    label: &str,
    enabled: bool,
    dialog: impl FnOnce() -> Dialog,
) {
    if button(ui, label, enabled) {
        dialogs.show(Some(dialog()));
    }
}
