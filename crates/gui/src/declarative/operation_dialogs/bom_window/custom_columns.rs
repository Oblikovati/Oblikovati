// SPDX-License-Identifier: GPL-2.0-only
//! Add Custom Property Columns: a column for a property that the user made.

use super::super::rows::button;
use crate::accessible_controls::AccessibleControls;
use crate::widget_abi::begin_table_with_sizing;
use imgui::{TableFlags, Ui};
use oblikovati_command_core::{BillChange, BillTable};

const ADD: &str = "<Click to add iProperty Column>";
const TYPES: [&str; 4] = ["Text", "Number", "Date", "Yes or No"];
const HELP: &str = "The column shows the custom property with this name of each component. \
An empty name removes the column.";

pub(super) struct CustomColumns {
    /// The name and the row of its type in [`TYPES`].
    columns: Vec<(String, usize)>,
    shows_help: bool,
}

impl CustomColumns {
    pub(super) fn new(table: &BillTable) -> Self {
        let columns = table.custom.iter().map(|(name, kind)| {
            let kind = TYPES.iter().position(|own| own == kind);
            (name.clone(), kind.unwrap_or_default())
        });
        Self {
            columns: columns.collect(),
            shows_help: false,
        }
    }

    pub(super) fn fields(&mut self, ui: &Ui) {
        let footer = 3. * ui.frame_height_with_spacing();
        let size = [0., (ui.content_region_avail()[1] - footer).max(80.)];
        self.table(ui, size);
        if self.shows_help {
            ui.plain_text_wrapped(HELP);
        }
        self.shows_help ^= button(ui, "Help", true);
        ui.same_line();
    }

    fn table(&mut self, ui: &Ui, size: [f32; 2]) {
        let flags = TableFlags::BORDERS | TableFlags::SCROLL_Y;
        let Some(_grid) = begin_table_with_sizing(ui, "##bom-custom", 2, flags, size, 0.) else {
            return;
        };
        for head in ["Property Name", "Data Type"] {
            ui.table_next_column();
            ui.plain_text(head);
        }
        for (index, (name, kind)) in self.columns.iter_mut().enumerate() {
            draw_custom_column_row(ui, index, name, kind);
        }
        ui.table_next_column();
        if ui.choice_row(ADD) {
            self.columns.push((String::new(), 0));
        }
    }

    pub(super) fn change(&self, table: &BillTable) -> BillChange {
        let named = self.columns.iter().filter(|it| !it.0.trim().is_empty());
        let custom = named.map(|(name, kind)| (name.trim().to_owned(), TYPES[*kind].to_owned()));
        BillChange::Columns {
            custom: custom.collect(),
            hidden: table.hidden.clone(),
        }
    }
}

fn draw_custom_column_row(ui: &Ui, index: usize, name: &mut String, kind: &mut usize) {
    let _id = ui.push_id_usize(index);
    ui.table_next_column();
    ui.set_next_item_width(-1.);
    let _ = ui.input_text("##name", name).build();
    ui.tell_field("Property Name", name);
    ui.table_next_column();
    ui.set_next_item_width(-1.);
    let _ = ui
        .drop_list("##type", TYPES[*kind])
        .name("Data Type")
        .choose(kind, &TYPES);
}
