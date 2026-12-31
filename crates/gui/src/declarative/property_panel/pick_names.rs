// SPDX-License-Identifier: GPL-2.0-only
//! The names of the picks below a selection field, in the picked order (#4405).

use super::{GenericPropertyPanel, inputs::PanelHints};
use crate::{
    GuiAccessibleRole, accessible_controls::AccessibleControls,
    declarative::accessible_values::record_last_value,
};
use imgui::Ui;
use oblikovati_command_core::PanelControlSpec;
use std::collections::BTreeMap;

/// The names in one text for each selection field with a pick.
pub(super) type PickNames = BTreeMap<String, String>;

const MORE: &str = "...";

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
        self.pick_names = named.map(|(id, names)| (id, names.join(", "))).collect();
    }
}

/// Draw the names below the field when `control` is a selection with a pick.
pub(super) fn draw_pick_names(ui: &Ui, control: &PanelControlSpec, hints: &PanelHints<'_>) {
    let Some((label, names)) = named_field(control, hints) else {
        return;
    };
    let room = ui.content_region_avail()[0];
    ui.text_disabled(shortened(names, |text| ui.calc_text_size(text)[0] <= room));
    let spoken = format!("Picks of {label}");
    record_last_value(ui, GuiAccessibleRole::StaticText, &spoken, names, true);
    if ui.is_item_hovered() {
        ui.tip_text(names);
    }
}

fn named_field<'a>(
    control: &'a PanelControlSpec,
    hints: &PanelHints<'a>,
) -> Option<(&'a str, &'a str)> {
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

/// The start of `text` that `fits`, with a mark when a part is absent.
fn shortened(text: &str, fits: impl Fn(&str) -> bool) -> String {
    if fits(text) {
        return text.to_owned();
    }
    let ends: Vec<usize> = text.char_indices().map(|(at, _)| at).collect();
    let start = |end: &usize| format!("{}{MORE}", text[..*end].trim_end());
    let count = ends.partition_point(|end| fits(&start(end)));
    start(&ends[count.saturating_sub(1)])
}

#[cfg(test)]
#[path = "pick_names_tests.rs"]
mod tests;
