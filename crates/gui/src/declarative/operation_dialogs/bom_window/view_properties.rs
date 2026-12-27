// SPDX-License-Identifier: GPL-2.0-only
//! Structured Properties and Parts Only Properties: how a view numbers its items.

use super::super::rows::input;
use crate::declarative::operation_dialogs::rows::pick;
use imgui::Ui;
use oblikovati_command_core::{BillChange, BillView, BillViewSettings};

const LEVELS: [&str; 2] = ["First Level", "All Levels"];
const NUMBERINGS: [&str; 2] = ["Numeric", "Alpha"];
const CASES: [&str; 2] = ["Upper", "Lower"];
const DIGITS: [&str; 6] = ["1", "2", "3", "4", "5", "6"];

pub(super) struct ViewProperties {
    view: BillView,
    settings: BillViewSettings,
}

impl ViewProperties {
    pub(super) fn new(view: BillView, settings: &BillViewSettings) -> Self {
        let settings = settings.clone();
        Self { view, settings }
    }

    pub(super) fn title(&self) -> &'static str {
        match self.view {
            BillView::PartsOnly => "Parts Only Properties",
            _ => "Structured Properties",
        }
    }

    pub(super) fn fields(&mut self, ui: &Ui) {
        let settings = &mut self.settings;
        if self.view == BillView::PartsOnly {
            choice(ui, "Numbering", &mut settings.alphabetic, NUMBERINGS);
            if settings.alphabetic {
                return choice(ui, "Case", &mut settings.lower_case, CASES);
            }
            return digits(ui, settings);
        }
        choice(ui, "Level", &mut settings.all_levels, LEVELS);
        match settings.all_levels {
            true => drop(input(ui, "Delimiter", &mut settings.delimiter, true)),
            false => digits(ui, settings),
        }
    }

    pub(super) fn change(&self) -> BillChange {
        BillChange::Settings(self.view, Box::new(self.settings.clone()))
    }
}

/// A list of two rows; the second one is `true`.
fn choice(ui: &Ui, caption: &str, value: &mut bool, rows: [&str; 2]) {
    let mut chosen = usize::from(*value);
    if pick(ui, caption, &mut chosen, &rows) {
        *value = chosen == 1;
    }
}

fn digits(ui: &Ui, settings: &mut BillViewSettings) {
    let mut chosen = settings.min_digits.saturating_sub(1);
    if pick(ui, "Min. Digits", &mut chosen, &DIGITS) {
        settings.min_digits = chosen + 1;
    }
}
