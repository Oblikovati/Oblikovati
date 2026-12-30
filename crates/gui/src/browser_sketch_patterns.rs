// SPDX-License-Identifier: GPL-2.0-only
//! Sketch circular and rectangular pattern rows in the model browser.
use crate::accessible_controls::AccessibleControls;
use crate::{GuiBrowserChoice, GuiCommandState, GuiShellAction};
use imgui::{MouseButton, StyleColor, Ui};
use oblikovati_foundation::DocumentSketchId;

struct PatternKind {
    id_pfx: &'static str,
    sel_id: &'static str,
    title: &'static str,
}

/// One row: the text, and what an edit of the pattern asks for.
struct PatternRow {
    id: u64,
    ordinal: usize,
    edit: GuiShellAction,
}

const CIRCULAR: PatternKind = PatternKind {
    id_pfx: "circular-pattern",
    sel_id: "##circular-pattern",
    title: "Circular Pattern",
};

const RECTANGULAR: PatternKind = PatternKind {
    id_pfx: "rectangular-pattern",
    sel_id: "##pattern",
    title: "Rectangular Pattern",
};

pub(super) fn circular_patterns(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        return;
    };
    let document = state.document.unwrap_or(0);
    let edit = |id| browser_choice(document, GuiBrowserChoice::EditCircularPattern(id));
    let rows = browser.circular_patterns.iter();
    let rows = rows.filter(|r| r.sketch == sketch).map(|r| PatternRow {
        id: r.pattern.id.0,
        ordinal: r.ordinal,
        edit: edit(r.pattern.id),
    });
    draw_pattern_list(ui, state, &CIRCULAR, rows, actions);
}

fn browser_choice(document: u64, choice: GuiBrowserChoice) -> GuiShellAction {
    GuiShellAction::BrowserChoice { document, choice }
}

pub(super) fn rectangular_patterns(
    ui: &Ui,
    state: &GuiCommandState,
    sketch: DocumentSketchId,
    actions: &mut Vec<GuiShellAction>,
) {
    let Some(browser) = &state.browser else {
        return;
    };
    let rows = browser
        .rectangular_patterns
        .iter()
        .filter(|r| r.sketch == sketch)
        .map(|r| PatternRow {
            id: r.pattern.id.0,
            ordinal: r.ordinal,
            edit: GuiShellAction::Command("Sketch.RectangularPattern"),
        });
    draw_pattern_list(ui, state, &RECTANGULAR, rows, actions);
}

fn draw_pattern_list(
    ui: &Ui,
    state: &GuiCommandState,
    kind: &PatternKind,
    rows: impl Iterator<Item = PatternRow>,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.indent();
    for row in rows {
        let _id = ui.push_id(format!("{}-{}", kind.id_pfx, row.id));
        let label = format!("{}{}", kind.title, row.ordinal);
        draw_pattern_row(ui, state, (kind.sel_id, &label), row.edit, actions);
    }
    ui.unindent();
}

fn draw_pattern_row(
    ui: &Ui,
    state: &GuiCommandState,
    (sel_id, label): (&str, &str),
    action: GuiShellAction,
    actions: &mut Vec<GuiShellAction>,
) {
    let pos = ui.cursor_screen_pos();
    let ok = action.dispatchable(state);
    if pattern_double_clicked(ui, sel_id) && ok {
        actions.push(action.clone());
    }
    crate::widget_abi::literal_text(ui, pos, ui.style_color(StyleColor::Text), label);
    record_pattern_row(ui, label);
    if let Some(_p) = ui.item_menu(None)
        && ui.menu_row_config("Edit Pattern").enabled(ok).build()
    {
        actions.push(action);
    }
}

fn record_pattern_row(ui: &Ui, label: &str) {
    let role = crate::GuiAccessibleRole::TreeItem;
    crate::accessibility::record_last_item_checked(ui, role, label, true, Some(false));
}

fn pattern_double_clicked(ui: &Ui, sel_id: &str) -> bool {
    crate::widget_abi::selectable(ui, sel_id, false, true)
        && ui.is_mouse_double_clicked(MouseButton::Left)
}
