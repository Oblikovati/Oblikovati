// SPDX-License-Identifier: GPL-2.0-only
//! Runtime Column Customization: which columns the table shows.

use crate::declarative::operation_dialogs::rows::check;
use imgui::Ui;
use oblikovati_command_core::{BillChange, BillTable};

pub(super) struct ColumnChoice {
    /// Each column, and true when the table shows it.
    columns: Vec<(String, bool)>,
}

impl ColumnChoice {
    pub(super) fn new(table: &BillTable) -> Self {
        let columns = table.columns.iter();
        let columns = columns.map(|name| (name.clone(), !table.hidden.contains(name)));
        Self {
            columns: columns.collect(),
        }
    }

    pub(super) fn fields(&mut self, ui: &Ui) {
        let shown = self
            .columns
            .iter()
            .filter(|(_, is_shown)| *is_shown)
            .count();
        for (name, is_shown) in &mut self.columns {
            // A table without a column has no head to click, thus the last one stays.
            let is_last = *is_shown && shown == 1;
            check(ui, name, is_shown, !is_last);
        }
    }

    /// Model Data has no items; a hidden Item column of the other views stays hidden.
    pub(super) fn change(&self, table: &BillTable) -> BillChange {
        let own = |name: &&String| !table.columns.contains(name);
        let others = table.hidden.iter().filter(own).cloned();
        let hidden = self.columns.iter().filter(|(_, is_shown)| !is_shown);
        let hidden = hidden.map(|(name, _)| name.clone());
        BillChange::Columns {
            custom: table.custom.clone(),
            hidden: others.chain(hidden).collect(),
        }
    }
}
