// SPDX-License-Identifier: GPL-2.0-only
//! The field Rename in the menu of a browser row (#4405).

use imgui::Ui;

const LABEL: &str = "Rename";

/// Draw the field in the open menu of the row `current`, and give the new name that the user
/// accepted with Enter. An empty name and the same name change nothing.
///
/// Example: `if let Some(name) = rename_field(ui, &mut typed, &row.name) { rename(name) }`.
pub(crate) fn rename_field(ui: &Ui, typed: &mut String, current: &str) -> Option<String> {
    if ui.is_window_appearing() {
        current.clone_into(typed);
    }
    // A wider field would make the menu wider than its rows.
    ui.set_next_item_width(8. * ui.current_font_size());
    let entered = ui.input_text(LABEL, typed).enter_returns_true(true).build();
    crate::accessibility::record_input(ui, LABEL, typed, true);
    if !entered {
        return None;
    }
    ui.close_current_popup();
    let name = typed.trim();
    (!name.is_empty() && name != current).then(|| name.to_owned())
}
