// SPDX-License-Identifier: GPL-2.0-only
//! The rows that the add-ins put into the context menus of the Model browser (#4423).

use crate::{GuiCommandState, GuiShellAction, accessible_controls::AccessibleControls as _};
use imgui::Ui;

/// Draw the rows for one kind of node at the end of its open menu. An empty kind of the add-in
/// means all nodes.
pub(crate) fn draw_addin_rows(
    ui: &Ui,
    state: &GuiCommandState,
    kind: &str,
    actions: &mut Vec<GuiShellAction>,
) {
    let rows = state.addin_menu_rows.iter();
    let mut rows = rows
        .filter(|(node, _)| node.is_empty() || node == kind)
        .peekable();
    if rows.peek().is_some() {
        ui.separator();
    }
    for (index, (_, row)) in rows.enumerate() {
        let _id = ui.push_id_usize(index);
        if ui.menu_row(&row.label) {
            actions.push(GuiShellAction::RunAddInRow(row.command_id.clone()));
        }
    }
}

/// Draw the rows for a feature. A work feature has a kind of its own in the contract.
pub(crate) fn draw_feature_rows(
    ui: &Ui,
    state: &GuiCommandState,
    feature_kind: &str,
    actions: &mut Vec<GuiShellAction>,
) {
    let kind = match feature_kind {
        "Work Plane" => "workplane",
        "Work Axis" => "workaxis",
        "Work Point" => "workpoint",
        _ => "feature",
    };
    draw_addin_rows(ui, state, kind, actions);
}

/// The kind of a row in the Origin folder.
pub(crate) fn origin_node_kind(label: &str) -> &'static str {
    match label.rsplit(' ').next() {
        Some("Plane") => "workplane",
        Some("Axis") => "workaxis",
        _ => "workpoint",
    }
}
