// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the curves on faces below their 3D sketch in the model browser (#4430).

use super::found_row::{self, GuiBrowserRow};
use crate::accessible_controls::AccessibleControls;
use crate::{GuiBrowserChoice, GuiBrowserCurveOnFace, GuiCommandState, GuiShellAction};
use imgui::{MouseButton, StyleColor, Ui};
use oblikovati_foundation::DocumentSketchId;

/// The commands of the menu. Each one except the first and the last changes the selected curve.
const MENU: [(&str, &str); 6] = [
    ("Repeat Curve on Face", "Sketch3D.CurveOnFace"),
    ("Insert Point", "Sketch3D.Point"),
    ("Close Spline", "Sketch3D.CloseSpline"),
    ("Break Link", "Sketch3D.BreakLink"),
    ("Delete", "Sketch3D.Delete"),
    ("Finish 3D Sketch", "Sketch3D.Finish"),
];

pub(super) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let rows = state.browser.iter().flat_map(|it| &it.curves_on_face);
    ui.indent();
    for row in rows.filter(|row| row.sketch == sketch) {
        draw_row(ui, state, row, actions);
    }
    ui.unindent();
}

fn draw_row(
    ui: &Ui,
    state: &GuiCommandState,
    row: &GuiBrowserCurveOnFace,
    actions: &mut Vec<GuiShellAction>,
) {
    let _id = ui.push_id(format!("curve-on-face-{}", row.id.0));
    let label = format!("Curve On Face{}", row.ordinal);
    let place = ui.cursor_screen_pos();
    let is_pressed = crate::widget_abi::selectable(ui, "##curve-on-face", row.selected, true);
    // The menu is for the row below the pointer, thus the press that opens it selects the row.
    if is_pressed || ui.is_item_clicked_with_button(MouseButton::Right) {
        actions.push(select(state, row));
    }
    crate::widget_abi::literal_text(ui, place, ui.style_color(StyleColor::Text), &label);
    record(ui, state, (row, &label));
    if let Some(_popup) = ui.item_menu(None) {
        draw_menu(ui, row, actions);
    }
}

fn record(ui: &Ui, state: &GuiCommandState, (row, label): (&GuiBrowserCurveOnFace, &str)) {
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item_checked(ui, role, label, true, Some(row.selected));
    found_row::scroll_to(ui, state, GuiBrowserRow::SketchItem(row.sketch, row.id));
}

fn select(state: &GuiCommandState, row: &GuiBrowserCurveOnFace) -> GuiShellAction {
    GuiShellAction::BrowserChoice {
        document: state.document.unwrap_or(0),
        choice: GuiBrowserChoice::SpatialCurve(row.id),
    }
}

fn draw_menu(ui: &Ui, row: &GuiBrowserCurveOnFace, actions: &mut Vec<GuiShellAction>) {
    for (label, command) in MENU {
        let is_open = !(command == "Sketch3D.BreakLink" && row.link_broken);
        let item = ui.menu_row_config(label).enabled(is_open);
        let item = item.selected(command == "Sketch3D.CloseSpline" && row.closed);
        if item.build() {
            actions.push(GuiShellAction::Command(command));
        }
    }
}
