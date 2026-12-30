// SPDX-License-Identifier: GPL-2.0-only
//! A field for a count, such as the number of faces: two arrows and the Up and Down keys change it
//! by one (#4430, #4432).

use crate::GuiAccessibleRole;
use imgui::{Direction, HistoryDirection, InputTextCallbackHandler, TextCallbackData, Ui};
use oblikovati_foundation::Dimension;

/// The arrow buttons make no count below this one.
const LEAST: i64 = 1;

/// The Up and Down keys in the field.
pub(super) struct CountKeys;

impl InputTextCallbackHandler for CountKeys {
    fn on_history(&mut self, direction: HistoryDirection, mut data: TextCallbackData) {
        let by = match direction {
            HistoryDirection::Up => 1,
            HistoryDirection::Down => -1,
        };
        if let Some(text) = stepped(data.str(), by) {
            data.clear();
            data.push_str(&text);
        }
    }
}

/// True for a whole number without a unit. An equation or a ratio has no arrows.
pub(super) fn is_count(dimension: Dimension, text: &str) -> bool {
    dimension == Dimension::Unitless && text.trim().parse::<i64>().is_ok()
}

/// The count in `text` after a step of `by`; `None` when `text` is not a count, or when the step
/// goes below the least one.
fn stepped(text: &str, by: i64) -> Option<String> {
    let next = text.trim().parse::<i64>().ok()?.checked_add(by)?;
    (by > 0 || next >= LEAST).then(|| next.to_string())
}

/// The room for the two arrows after the label.
pub(super) fn arrows_width(ui: &Ui) -> f32 {
    2.0 * (ui.frame_height() + ui.clone_style().item_spacing[0])
}

/// Draw the arrows on the line of the field; true when one of them changed `text`.
pub(super) fn draw_arrows(ui: &Ui, id: &str, label: &str, text: &mut String) -> bool {
    let up = draw_arrow(ui, (id, label, "up"), Direction::Up, stepped(text, 1));
    let down = draw_arrow(ui, (id, label, "down"), Direction::Down, stepped(text, -1));
    let next = up.or(down);
    let changed = next.is_some();
    if let Some(next) = next {
        *text = next;
    }
    changed
}

/// Draw one arrow, which gives `next` after a click. The arrow is gray without a next count.
fn draw_arrow(
    ui: &Ui,
    (id, label, name): (&str, &str, &str),
    direction: Direction,
    next: Option<String>,
) -> Option<String> {
    ui.same_line();
    let _off = ui.begin_disabled(next.is_none());
    let clicked = ui.arrow_button(format!("##{name}-{id}"), direction);
    let name = format!("{label} {name}");
    let role = GuiAccessibleRole::Button;
    crate::accessibility::record_last_item(ui, role, &name, next.is_some());
    next.filter(|_| clicked)
}

#[cfg(test)]
#[path = "count_field_tests.rs"]
mod tests;
