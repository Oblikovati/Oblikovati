// SPDX-License-Identifier: GPL-2.0-only
//! The rows of the sketch patterns and of the equation curves in the model browser.
use super::found_row::{self, GuiBrowserRow};
use crate::accessible_controls::AccessibleControls;
use crate::{GuiBrowserChoice, GuiBrowserSketchPattern, GuiCommandState, GuiShellAction};
use imgui::{MouseButton, StyleColor, Ui};
use oblikovati_foundation::{DocumentSketchId, SketchLocalEntityId};

const EDIT_PATTERN: &str = "Edit Pattern";

struct RowKind {
    id_pfx: &'static str,
    sel_id: &'static str,
    title: &'static str,
    menu: &'static str,
    edit: fn(SketchLocalEntityId) -> GuiBrowserChoice,
}

const CIRCULAR: RowKind = RowKind {
    id_pfx: "circular-pattern",
    sel_id: "##circular-pattern",
    title: "Circular Pattern",
    menu: EDIT_PATTERN,
    edit: GuiBrowserChoice::EditSketchPattern,
};

const RECTANGULAR: RowKind = RowKind {
    id_pfx: "rectangular-pattern",
    sel_id: "##pattern",
    title: "Rectangular Pattern",
    menu: EDIT_PATTERN,
    edit: GuiBrowserChoice::EditSketchPattern,
};

const EQUATION: RowKind = RowKind {
    id_pfx: "equation-curve",
    sel_id: "##equation-curve",
    title: "Equation Curve",
    menu: "Edit Equation Curve",
    edit: GuiBrowserChoice::EditEquationCurve,
};

pub(super) fn equation_curves(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let rows = state.browser.iter().flat_map(|it| &it.equation_curves);
    let rows = rows.filter(|row| row.sketch == sketch);
    let rows = rows.map(|row| (row.ordinal, row.id));
    draw_row_list(ui, state, (&EQUATION, sketch), rows, actions);
}

pub(super) fn circular_patterns(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let rows = state.browser.iter().flat_map(|it| &it.circular_patterns);
    let rows = rows.filter(|row| row.sketch == sketch);
    draw_row_list(ui, state, (&CIRCULAR, sketch), rows.map(numbered), actions);
}

pub(super) fn rectangular_patterns(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let rows = state.browser.iter().flat_map(|it| &it.rectangular_patterns);
    let rows = rows.filter(|row| row.sketch == sketch);
    draw_row_list(
        ui,
        state,
        (&RECTANGULAR, sketch),
        rows.map(numbered),
        actions,
    );
}

fn numbered(row: &GuiBrowserSketchPattern) -> (u64, SketchLocalEntityId) {
    (row.ordinal as u64, row.id)
}

fn draw_row_list(
    ui: &Ui,
    state: &GuiCommandState,
    (kind, sketch): (&RowKind, DocumentSketchId),
    rows: impl Iterator<Item = (u64, SketchLocalEntityId)>,
    actions: &mut Vec<GuiShellAction>,
) {
    let document = state.document.unwrap_or(0);
    ui.indent();
    for (ordinal, id) in rows {
        let _id = ui.push_id(format!("{}-{}", kind.id_pfx, id.0));
        let label = format!("{}{ordinal}", kind.title);
        let choice = (kind.edit)(id);
        let edit = GuiShellAction::BrowserChoice { document, choice };
        draw_editable_row(ui, state, (kind, &label), edit, actions);
        found_row::scroll_to(ui, state, GuiBrowserRow::SketchItem(sketch, id));
    }
    ui.unindent();
}

fn draw_editable_row(
    ui: &Ui,
    state: &GuiCommandState,
    (kind, label): (&RowKind, &str),
    action: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let pos = ui.cursor_screen_pos();
    let ok = action.dispatchable(state);
    if row_double_clicked(ui, kind.sel_id) && ok {
        actions.push(action.clone());
    }
    crate::widget_abi::literal_text(ui, pos, ui.style_color(StyleColor::Text), label);
    record_row(ui, label);
    if let Some(_p) = ui.item_menu(None)
        && ui.menu_row_config(kind.menu).enabled(ok).build()
    {
        actions.push(action);
    }
}

fn record_row(ui: &Ui, label: &str) {
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item_checked(ui, role, label, true, Some(false));
}

fn row_double_clicked(ui: &Ui, sel_id: &str) -> bool {
    crate::widget_abi::selectable(ui, sel_id, false, true)
        && ui.is_mouse_double_clicked(MouseButton::Left)
}
