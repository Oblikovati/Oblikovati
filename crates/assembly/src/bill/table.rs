// SPDX-License-Identifier: GPL-2.0-only
//! The rows of one view with a text for each column.

use super::{
    BillState, Line, Numbers,
    lines::{model_data, parts_only, structured},
    numbers::{all_numbers, ordinal, refused},
};
use oblikovati_command_core::{BillComponent, BillRow, BillTable, BillView};
use oblikovati_foundation::DomainError;
use std::{cmp::Ordering, collections::BTreeSet};

pub(super) fn table(state: &BillState, components: &[BillComponent], view: BillView) -> BillTable {
    let mut settings = state.views.clone();
    // A person cannot disable the data of the model.
    settings[BillView::ModelData as usize].enabled = true;
    let columns = columns(state, view);
    let rows = match settings[view as usize].enabled {
        true => rows(state, components, view, &columns),
        false => Vec::new(),
    };
    BillTable {
        view,
        settings,
        columns,
        hidden: state.hidden_columns.clone(),
        custom: state.custom_columns.clone(),
        rows,
    }
}

fn columns(state: &BillState, view: BillView) -> Vec<String> {
    let own = view.columns().iter().map(|&column| column.to_owned());
    let custom = state.custom_columns.iter().map(|(name, _)| name.clone());
    own.chain(custom).collect()
}

/// A column name identifies the text of the column, thus each one is different.
pub(super) fn check_columns(custom: &[(String, String)]) -> Result<(), DomainError> {
    let mut used: BTreeSet<&str> = BillView::Structured.columns().iter().copied().collect();
    for (name, _) in custom {
        if name.trim().is_empty() || !used.insert(name) {
            let expected = format!("a property name that no other column has, got {name:?}");
            return Err(refused("column", expected));
        }
    }
    Ok(())
}

pub(super) fn lines_of(components: &[BillComponent], view: BillView) -> Vec<Line<'_>> {
    match view {
        BillView::ModelData => model_data(components),
        BillView::Structured => structured(components),
        BillView::PartsOnly => parts_only(components),
    }
}

/// The lines in the order that the person chose for the view.
pub(super) fn sorted_lines<'a>(
    state: &BillState,
    components: &'a [BillComponent],
    view: BillView,
) -> Vec<Line<'a>> {
    let mut lines = lines_of(components, view);
    let settings = &state.views[view as usize];
    if !settings.sort.is_empty() {
        let numbers = all_numbers(&lines, state.numbers(view), settings);
        sort(&mut lines, &settings.sort, &numbers);
    }
    lines
}

fn sort(lines: &mut [Line<'_>], keys: &[(String, bool)], numbers: &Numbers) {
    lines.sort_by(|left, right| {
        let orders = keys.iter().map(|(column, descending)| {
            let texts = [left, right].map(|line| text(line, column, own_number(line, numbers)));
            let order = compare(&texts[0], &texts[1]);
            if *descending { order.reverse() } else { order }
        });
        orders.fold(Ordering::Equal, Ordering::then)
    });
    for line in lines {
        sort(&mut line.children, keys, numbers);
    }
}

/// Numbers and letters of items by their value, and other texts without regard to capitals.
fn compare(left: &str, right: &str) -> Ordering {
    let is_number = |text: &str| !text.is_empty() && text.bytes().all(|it| it.is_ascii_digit());
    if is_number(left) && is_number(right) {
        return ordinal(left).cmp(&ordinal(right));
    }
    left.to_lowercase().cmp(&right.to_lowercase())
}

fn own_number<'n>(line: &Line<'_>, numbers: &'n Numbers) -> &'n str {
    numbers.get(&line.key).map_or("", String::as_str)
}

fn text(line: &Line<'_>, column: &str, item: &str) -> String {
    let texts = &line.component.texts;
    match column {
        "Item" => item.to_owned(),
        "BOM Structure" => line.component.structure.clone(),
        "Unit QTY" => "Each".to_owned(),
        "QTY" => line.quantity.to_string(),
        _ => texts.get(column).cloned().unwrap_or_default(),
    }
}

fn rows(
    state: &BillState,
    components: &[BillComponent],
    view: BillView,
    columns: &[String],
) -> Vec<BillRow> {
    let settings = &state.views[view as usize];
    let lines = sorted_lines(state, components, view);
    // The numbers come from the order of placement, thus a sort does not change them.
    let numbers = all_numbers(&lines_of(components, view), state.numbers(view), settings);
    let mut look = Flattening {
        columns,
        numbers: &numbers,
        below: settings.all_levels.then_some(settings.delimiter.as_str()),
        rows: Vec::new(),
    };
    look.level(&lines, 0, "");
    look.rows
}

struct Flattening<'a> {
    columns: &'a [String],
    numbers: &'a Numbers,
    /// The text between the numbers of two levels; `None` for only the first level.
    below: Option<&'a str>,
    rows: Vec<BillRow>,
}

impl Flattening<'_> {
    fn level(&mut self, lines: &[Line<'_>], level: usize, above: &str) {
        for line in lines {
            let item = format!("{above}{}", own_number(line, self.numbers));
            let columns = self.columns.iter();
            self.rows.push(BillRow {
                key: line.key.clone(),
                level,
                is_virtual: line.component.is_virtual,
                is_assembly: line.component.is_assembly,
                cells: columns.map(|column| text(line, column, &item)).collect(),
            });
            if let Some(delimiter) = self.below {
                self.level(&line.children, level + 1, &format!("{item}{delimiter}"));
            }
        }
    }
}
