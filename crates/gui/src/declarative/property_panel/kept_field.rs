// SPDX-License-Identifier: GPL-2.0-only
//! The field that the user works with stays in the view when the panel gets more rows (#4405).

use super::PropertyPanelEvent;
use imgui::Ui;
use std::cell::Cell;

/// The place of the field in the last frame.
#[derive(Clone, Copy, PartialEq)]
struct FieldPlace {
    scroll: f32,
    is_visible: bool,
}

/// The field that the user changed last.
#[derive(Default)]
pub(super) struct KeptField {
    id: Option<String>,
    place: Cell<Option<FieldPlace>>,
}

impl KeptField {
    /// Keep the field of the last change in `events`.
    pub(super) fn follow(&mut self, events: &[PropertyPanelEvent]) {
        let Some(id) = events.iter().rev().find_map(used_field) else {
            return;
        };
        if self.id.as_deref() != Some(id) {
            self.id = Some(id.to_owned());
            self.place.set(None);
        }
    }

    /// Look at the field `id` that starts at `top` and ends at the cursor. A new row above it, or a
    /// message below the fields, can move it out of the view; then the panel scrolls to it.
    pub(super) fn hold(&self, ui: &Ui, id: &str, top: f32) {
        if self.id.as_deref() != Some(id) {
            return;
        }
        let window = ui.window_pos()[1];
        let view = [window, window + ui.window_size()[1]];
        let end = ui.cursor_screen_pos()[1] - ui.clone_style().item_spacing[1];
        let hidden = hidden_part([top, end], view);
        let now = FieldPlace {
            scroll: ui.scroll_y(),
            is_visible: hidden == 0.0,
        };
        if is_pushed_out(self.place.get(), now) {
            // The place stays: the scroll has its effect in the next frame.
            ui.set_scroll_y(now.scroll + hidden);
            return;
        }
        self.place.set(Some(now));
    }
}

fn used_field(event: &PropertyPanelEvent) -> Option<&str> {
    match event {
        PropertyPanelEvent::FieldChanged { field_id, .. }
        | PropertyPanelEvent::SelectorActivated { field_id, .. } => Some(field_id),
        _ => None,
    }
}

/// How far the panel must scroll until it shows the field; negative is up.
fn hidden_part([top, bottom]: [f32; 2], [first, last]: [f32; 2]) -> f32 {
    let below = (bottom - last).max(0.0);
    // The start of a field that is higher than the view is more important than its end.
    below.min(top - first)
}

/// Only the user moves the scroll, thus a hidden field with the same scroll was moved by the panel.
fn is_pushed_out(before: Option<FieldPlace>, now: FieldPlace) -> bool {
    before.is_some_and(|it| it.is_visible && !now.is_visible && it.scroll == now.scroll)
}

#[cfg(test)]
#[path = "kept_field_tests.rs"]
mod tests;
