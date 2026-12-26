// SPDX-License-Identifier: GPL-2.0-only
//! Sort: up to three columns that give the order of the rows.

use crate::declarative::operation_dialogs::rows::{pick, radio};
use imgui::Ui;
use oblikovati_command_core::{BillChange, BillTable};

const CAPTIONS: [&str; 3] = ["Sort by", "Then by", "Then by"];

pub(super) struct Sorting {
    /// "None" and then the columns of the view.
    names: Vec<String>,
    /// The row of the name, and true for a descending order.
    keys: [(usize, bool); 3],
}

impl Sorting {
    pub(super) fn new(table: &BillTable) -> Self {
        let none = ["None".to_owned()].into_iter();
        let names: Vec<String> = none.chain(table.columns.iter().cloned()).collect();
        let mut keys = [(0, false); 3];
        let sort = &table.settings_of(table.view).sort;
        for (key, (column, descending)) in keys.iter_mut().zip(sort) {
            let row = names.iter().position(|name| name == column);
            *key = (row.unwrap_or_default(), *descending);
        }
        Self { names, keys }
    }

    pub(super) fn fields(&mut self, ui: &Ui) {
        for (index, (chosen, descending)) in self.keys.iter_mut().enumerate() {
            let _id = ui.push_id_usize(index);
            let _ = pick(ui, CAPTIONS[index], chosen, &self.names);
            let is_used = *chosen != 0;
            if radio(ui, "Ascending", !*descending, is_used) {
                *descending = false;
            }
            ui.same_line();
            if radio(ui, "Descending", *descending, is_used) {
                *descending = true;
            }
        }
    }

    pub(super) fn change(&self, table: &BillTable) -> BillChange {
        let mut settings = table.settings_of(table.view).clone();
        let used = self.keys.iter().filter(|(chosen, _)| *chosen != 0);
        let sort = used.map(|(chosen, descending)| (self.names[*chosen].clone(), *descending));
        settings.sort = sort.collect();
        BillChange::Settings(table.view, Box::new(settings))
    }
}
