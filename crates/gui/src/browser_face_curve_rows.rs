// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the curves on faces, and of the projected 2D sketches, below their 3D sketch in
//! the model browser (#4430).

use super::found_row::{self, GuiBrowserRow};
use crate::accessible_controls::AccessibleControls;
use crate::{
    GuiBrowserChoice, GuiBrowserCurveOnFace, GuiBrowserProjected2dSketch, GuiCommandState,
    GuiShellAction,
};
use imgui::{MouseButton, StyleColor, Ui};
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};

/// The commands of the menu. Each one except the first and the last changes the selected curve.
const MENU: [(&str, &str); 6] = [
    ("Repeat Curve on Face", "Sketch3D.CurveOnFace"),
    ("Insert Point", "Sketch3D.Point"),
    ("Close Spline", "Sketch3D.CloseSpline"),
    ("Break Link", "Sketch3D.BreakLink"),
    ("Delete", "Sketch3D.Delete"),
    ("Finish 3D Sketch", "Sketch3D.Finish"),
];

/// The menu of a projected 2D sketch.
const PROJECTION_MENU: [(&str, &str); 1] = [("Break Link", "Sketch3D.BreakLink")];

/// What a row shows, and the item that a click on it selects.
struct ItemRow<'a> {
    sketch: DocumentSketchId,
    id: SketchLocalEntityId,
    label: &'a str,
    selected: bool,
}

impl<'a> ItemRow<'a> {
    fn of_projection(row: &'a GuiBrowserProjected2dSketch) -> Self {
        Self {
            sketch: row.sketch,
            id: row.id,
            label: &row.label,
            selected: row.selected,
        }
    }
}

pub(super) fn draw(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.indent();
    curve_rows(ui, state, sketch, actions);
    projection_rows(ui, state, sketch, actions);
    ui.unindent();
}

fn curve_rows(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let rows = state.browser.iter().flat_map(|it| &it.curves_on_face);
    for row in rows.filter(|row| row.sketch == sketch) {
        let item = ItemRow {
            sketch,
            id: row.id,
            label: &format!("Curve On Face{}", row.ordinal),
            selected: row.selected,
        };
        draw_row(ui, state, &item, actions, |actions| {
            draw_menu(ui, row, actions);
        });
    }
}

/// Such as "Project from Sketch3".
fn projection_rows(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let rows = state
        .browser
        .iter()
        .flat_map(|it| &it.projected_2d_sketches);
    for row in rows.filter(|row| row.sketch == sketch) {
        let item = ItemRow::of_projection(row);
        draw_row(ui, state, &item, actions, |actions| {
            draw_projection_menu(ui, actions)
        });
    }
}

fn draw_projection_menu(ui: &Ui, actions: &mut Vec<GuiShellAction>) {
    for (label, command) in PROJECTION_MENU {
        if ui.menu_row_config(label).build() {
            actions.push(GuiShellAction::Command(command));
        }
    }
}

fn draw_row(
    ui: &Ui,
    state: &GuiCommandState,
    row: &ItemRow<'_>,
    actions: &mut Vec<GuiShellAction>,
    menu: impl FnOnce(&mut Vec<GuiShellAction>),
) {
    let _id = ui.push_id(format!("spatial-item-{}", row.id.0));
    let place = ui.cursor_screen_pos();
    let is_pressed = crate::widget_abi::selectable(ui, "##spatial-item", row.selected, true);
    // The menu is for the row below the pointer, thus the press that opens it selects the row.
    if is_pressed || ui.is_item_clicked_with_button(MouseButton::Right) {
        actions.push(select(state, row));
    }
    crate::widget_abi::literal_text(ui, place, ui.style_color(StyleColor::Text), row.label);
    record(ui, state, row);
    if let Some(_popup) = ui.item_menu(None) {
        menu(actions);
    }
}

fn record(ui: &Ui, state: &GuiCommandState, row: &ItemRow<'_>) {
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item_checked(ui, role, row.label, true, Some(row.selected));
    found_row::scroll_to(ui, state, GuiBrowserRow::SketchItem(row.sketch, row.id));
}

fn select(state: &GuiCommandState, row: &ItemRow<'_>) -> GuiShellAction {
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
