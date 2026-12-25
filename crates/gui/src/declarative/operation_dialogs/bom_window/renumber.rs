// SPDX-License-Identifier: GPL-2.0-only
//! Item Renumber: new item numbers for all rows, or for the selected ones.

use super::super::rows::input;
use crate::declarative::operation_dialogs::rows::radio;
use imgui::Ui;
use oblikovati_command_core::{BillChange, BillView};
use std::collections::BTreeSet;

pub(super) struct Renumber {
    selected: Vec<String>,
    only_selected: bool,
    start: String,
    increment: String,
}

impl Renumber {
    pub(super) fn new(rows: &BTreeSet<String>) -> Self {
        Self {
            selected: rows.iter().cloned().collect(),
            only_selected: false,
            start: "1".into(),
            increment: "1".into(),
        }
    }

    pub(super) fn fields(&mut self, ui: &Ui) {
        if radio(ui, "All Rows", !self.only_selected, true) {
            self.only_selected = false;
        }
        let has_rows = !self.selected.is_empty();
        if radio(ui, "Selected Rows", self.only_selected, has_rows) {
            self.only_selected = true;
        }
        input(ui, "Start value", &mut self.start, true);
        input(ui, "Increment", &mut self.increment, true);
    }

    pub(super) fn change(&self, view: BillView) -> BillChange {
        BillChange::Renumber {
            view,
            rows: self.only_selected.then(|| self.selected.clone()),
            start: self.start.trim().to_owned(),
            increment: self.increment.trim().to_owned(),
        }
    }
}
