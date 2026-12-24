// SPDX-License-Identifier: GPL-2.0-only
//! What one field of a panel does to the other fields: a value that follows, or a field that the
//! user cannot change now (#4434).

use super::sheet_paper;
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use std::collections::BTreeMap;

type Values = BTreeMap<String, PanelValue>;

/// Change the values that follow `field`. `before` has the values from before the change.
pub(super) fn after_edit(command: &str, field: &str, before: &Values, values: &mut Values) {
    if command == "Drawing.AddSheet" && ["size", "orientation"].contains(&field) {
        sheet_paper::follow_paper(before, values);
    }
}

/// Show which fields the user can change with these values.
pub(super) fn adapt(panel: &mut PropertyPanelSpec, values: &Values) {
    match panel.command_id.as_str() {
        "Drawing.AddSheet" => sheet_paper::lock_lengths(panel, values),
        // A format keeps the paper, the border, and the title block, and no views.
        "Drawing.CreateSheetFormat" => panel.set_enabled("fit", false),
        _ => {}
    }
}

/// The title of a panel that changes an item of the drawing.
pub(super) fn edit_title(command: &str, label: &str) -> String {
    match command {
        "Drawing.AddSheet" => "Edit Sheet".to_owned(),
        // This panel always starts from a sheet, and it makes a new format.
        "Drawing.CreateSheetFormat" => label.to_owned(),
        _ => format!("Edit {label}"),
    }
}
