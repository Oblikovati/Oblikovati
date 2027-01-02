// SPDX-License-Identifier: GPL-2.0-only
//! The names of the picks below a selection field, in the picked order (#4405).

use super::{GenericPropertyPanel, inputs::PanelHints};
use crate::{
    accessible_controls::AccessibleControls, declarative::accessible_values::draw_value_text,
};
use imgui::Ui;
use oblikovati_command_core::PanelControlSpec;
use std::collections::BTreeMap;

/// The names for each selection field with a pick.
pub(super) type PickNames = BTreeMap<String, Vec<String>>;

const MORE: &str = "...";
const SEPARATOR: &str = ", ";

impl GenericPropertyPanel {
    /// Give the names of the picks of each selection field, in the picked order.
    ///
    /// # Example
    /// ```
    /// use oblikovati_gui::GenericPropertyPanel;
    /// let mut panel = GenericPropertyPanel::default();
    /// panel.show_pick_names([("faces".to_owned(), vec!["Patch1".to_owned()])].into());
    /// ```
    pub fn show_pick_names(&mut self, names: BTreeMap<String, Vec<String>>) {
        let named = names.into_iter().filter(|(_, names)| !names.is_empty());
        self.pick_names = named.collect();
    }
}

/// Draw the names of the picks when `control` is a selection with a pick. They are on the line of the
/// button when it has room: a line of their own moved the other fields out of the view (#4405).
pub(super) fn draw_pick_names(ui: &Ui, control: &PanelControlSpec, hints: &PanelHints<'_>) {
    let Some((label, names)) = named_field(control, hints) else {
        return;
    };
    let width = |text: &str| ui.calc_text_size(text)[0];
    let all = names.join(SEPARATOR);
    let line = ui.content_region_avail()[0];
    let shown = if width(&all) <= room_after_item(ui, line) {
        ui.same_line();
        all.clone()
    } else {
        shortened(names, |text| width(text) <= line)
    };
    draw_value_text(ui, &format!("Picks of {label}"), &all, &shown);
    if ui.is_item_hovered() {
        ui.tip_text(&all);
    }
}

/// The part of a line of `line` pixels that the item that was drawn last leaves free.
fn room_after_item(ui: &Ui, line: f32) -> f32 {
    let end = ui.cursor_screen_pos()[0] + line;
    end - ui.item_rect_max()[0] - ui.clone_style().item_spacing[0]
}

fn named_field<'a>(
    control: &'a PanelControlSpec,
    hints: &PanelHints<'a>,
) -> Option<(&'a str, &'a [String])> {
    let PanelControlSpec::Selector {
        id,
        label,
        selected_count: 1..,
        ..
    } = control
    else {
        return None;
    };
    Some((label, hints.picks?.get(id)?))
}

/// The first names that `fits`, and the number of the other ones.
fn shortened(names: &[String], fits: impl Fn(&str) -> bool) -> String {
    let start = |count: usize| match names.len() - count {
        0 => names.join(SEPARATOR),
        more => format!("{} and {more} more", names[..count].join(SEPARATOR)),
    };
    if fits(&start(names.len())) {
        return start(names.len());
    }
    let counts: Vec<usize> = (1..names.len()).collect();
    match counts.partition_point(|count| fits(&start(*count))) {
        0 => cut_text(&start(1), fits),
        count => start(count),
    }
}

/// The start of `text` that `fits`, with a mark for the absent part.
fn cut_text(text: &str, fits: impl Fn(&str) -> bool) -> String {
    let ends: Vec<usize> = text.char_indices().map(|(at, _)| at).collect();
    let start = |end: &usize| format!("{}{MORE}", text[..*end].trim_end());
    let count = ends.partition_point(|end| fits(&start(end)));
    ends.get(count.saturating_sub(1))
        .map_or_else(String::new, start)
}

#[cfg(test)]
#[path = "pick_names_tests.rs"]
mod tests;
