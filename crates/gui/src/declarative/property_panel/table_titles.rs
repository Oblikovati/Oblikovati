// SPDX-License-Identifier: GPL-2.0-only
//! The titles of a table that the user sorts with a click (#4405).

use super::PropertyPanelEvent;
use crate::accessibility::{GuiAccessibleRole, record_last_item};
use imgui::{TableRowFlags, Ui};
use oblikovati_command_core::PanelValue;

/// The sorted column, and whether its largest value is the first one.
pub(super) type TableOrder = Option<(String, bool)>;

/// Without an `order` the titles are only text.
pub(super) fn draw_titles(
    ui: &Ui,
    (id, columns): (&str, &[String]),
    order: Option<&TableOrder>,
    events: &mut Vec<PropertyPanelEvent>,
) {
    let Some(order) = order else {
        ui.table_headers_row();
        return;
    };
    ui.table_next_row_with_flags(TableRowFlags::HEADERS);
    for column in columns {
        if ui.table_next_column() && is_title_clicked(ui, column, order) {
            let chosen = PanelValue::Choice(column.clone());
            events.push(PropertyPanelEvent::changed(id, chosen));
        }
    }
}

fn is_title_clicked(ui: &Ui, column: &str, order: &TableOrder) -> bool {
    ui.table_header(title_text(column, order));
    record_last_item(ui, GuiAccessibleRole::Button, column, true);
    ui.is_item_clicked()
}

/// The font has no arrows at all sizes, thus "+" tells that the smallest value is the first one.
fn title_text(column: &str, order: &TableOrder) -> String {
    match order {
        Some((sorted, is_turned)) if sorted == column => {
            let sign = if *is_turned { "-" } else { "+" };
            format!("{column} {sign}###title-{column}")
        }
        _ => format!("{column}###title-{column}"),
    }
}

#[cfg(test)]
#[path = "table_titles_tests.rs"]
mod tests;
