// SPDX-License-Identifier: GPL-2.0-only
//! The planes, the axes, and the center point below the row of a coordinate system (#4432).
use super::push_choice;
use crate::{GuiBrowserChoice, GuiBrowserFeature, GuiCommandState, GuiShellAction};
use imgui::Ui;
use oblikovati_command_core::OriginItem;

/// The name of a coordinate system in the list of the kinds of features.
pub(crate) const UCS_KIND: &str = "UCS";

/// Draw the seven items; a press on one of them selects it. Other features have no such rows.
///
/// # Example
/// `ucs_items::draw(ui, state, feature, actions)`
pub(crate) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    feature: &GuiBrowserFeature,
    actions: &mut Vec<GuiShellAction>,
) {
    if feature.kind != UCS_KIND {
        return;
    }
    for item in OriginItem::ALL {
        if row_is_pressed(ui, item.label(), &feature.name) {
            let feature = feature.id;
            push_choice(state, GuiBrowserChoice::UcsItem { feature, item }, actions);
        }
    }
}

fn row_is_pressed(ui: &Ui, label: &str, owner: &str) -> bool {
    let _row = ui.push_id(label);
    drop(ui.tree_node_config(label).leaf(true).push());
    let pressed = ui.is_item_clicked();
    // The origin of the part has rows with the same names.
    crate::accessibility::record_tree_item(ui, &format!("{label} ({owner})"), true);
    pressed
}

#[cfg(test)]
#[path = "ucs_items_tests.rs"]
mod tests;
