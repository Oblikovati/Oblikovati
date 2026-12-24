// SPDX-License-Identifier: GPL-2.0-only
//! What one field of a panel does to the other fields: a value that follows, or a field that the
//! user cannot change now (#4434).

use super::{sheet_paper, view_panel};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec, ToolLaunchMode};
use std::collections::BTreeMap;

type Values = BTreeMap<String, PanelValue>;

/// Change the values that follow `field`. `before` has the values from before the change.
pub(super) fn after_edit(command: &str, field: &str, before: &Values, values: &mut Values) {
    if command == "Drawing.AddSheet" && ["size", "orientation"].contains(&field) {
        sheet_paper::follow_paper(before, values);
    }
}

/// Show which fields the user can change with these values.
pub(super) fn adapt(panel: &mut PropertyPanelSpec, mode: ToolLaunchMode, values: &Values) {
    match panel.command_id.as_str() {
        "Drawing.AddSheet" => sheet_paper::lock_lengths(panel, values),
        // A format keeps the paper, the border, and the title block, and no views.
        "Drawing.CreateSheetFormat" => panel.set_enabled("fit", false),
        "Drawing.EditSection" => view_panel::lock_section(panel),
        "Drawing.EditDetail" => view_panel::lock_detail(panel),
        "Drawing.BreakView" => adapt_break(panel, mode),
        command if view_panel::makes_a_view(command) => view_panel::adapt(panel, mode),
        _ => {}
    }
}

fn adapt_break(panel: &mut PropertyPanelSpec, mode: ToolLaunchMode) {
    // The jagged line of the first style has no symbols.
    let has_symbols = view_panel::is_chosen(panel, "break_style", "Structural");
    panel.set_enabled("symbols", has_symbols);
    // The break of the parent is an item of its own, thus the user changes it there.
    if mode != ToolLaunchMode::Create {
        view_panel::remove(panel, "propagate");
    }
}

/// The title of a new item, or of an item that the panel changes.
pub(super) fn title(command: &str, label: &str, mode: ToolLaunchMode) -> String {
    let is_new = mode == ToolLaunchMode::Create;
    match command {
        "Drawing.BaseView" => view_panel::TITLE.to_owned(),
        // This panel always starts from a sheet, and it makes a new format.
        "Drawing.CreateSheetFormat" | "Drawing.SectionArrowhead" => label.to_owned(),
        _ if is_new => label.to_owned(),
        "Drawing.AddSheet" => "Edit Sheet".to_owned(),
        // One editor changes each kind of view.
        _ if view_panel::makes_a_view(command) => view_panel::TITLE.to_owned(),
        _ => format!("Edit {label}"),
    }
}
