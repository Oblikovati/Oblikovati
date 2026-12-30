// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the menu of a parameter that give it a different type of value (#4430).

use super::create::UNIT_TYPES;
use crate::accessible_controls::AccessibleControls;
use crate::{GuiParameterAction, GuiParameterRow, GuiParameterRowOperation, GuiParameterValueType};
use imgui::Ui;

fn rows() -> impl Iterator<Item = (&'static str, GuiParameterValueType)> {
    let numbers = UNIT_TYPES.iter().filter_map(|(label, dimension)| {
        dimension.map(|dimension| (*label, GuiParameterValueType::Numeric(dimension)))
    });
    numbers.chain([
        ("Text", GuiParameterValueType::Text),
        ("True/False", GuiParameterValueType::Boolean),
    ])
}

/// Only a user parameter can change; the size of a feature must stay a length or an angle.
pub(super) fn draw(
    ui: &Ui,
    document: u64,
    row: &GuiParameterRow,
    actions: &mut Vec<GuiParameterAction>,
) {
    let is_user = row.detail.parameter_info.kind == "user";
    let Some(_menu) = ui.sub_menu_enabled("Change Type", is_user) else {
        return;
    };
    for (label, target) in rows() {
        if ui.menu_row(label) {
            actions.push(GuiParameterAction::Row {
                document,
                parameter: row.parameter,
                operation: GuiParameterRowOperation::ChangeType(target),
            });
        }
    }
}

#[test]
fn the_menu_has_each_unit_type_and_the_two_other_types() {
    let labels: Vec<_> = rows().map(|(label, _)| label).collect();
    let numbers = [
        "Length", "Angle", "Unitless", "Area", "Volume", "Mass", "Time",
    ];
    assert_eq!(labels[..7], numbers);
    assert_eq!(labels[7..], ["Text", "True/False"]);
}
