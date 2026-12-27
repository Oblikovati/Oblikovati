// SPDX-License-Identifier: GPL-2.0-only
//! Sketch circular and rectangular pattern rows in the model browser.
use crate::accessible_controls::AccessibleControls;
use crate::{GuiCommandState, GuiShellAction};
use imgui::{MouseButton, StyleColor, Ui};
use oblikovati_foundation::DocumentSketchId;

struct PatternKind {
    id_pfx: &'static str,
    sel_id: &'static str,
    title: &'static str,
    cmd: &'static str,
}

const CIRCULAR: PatternKind = PatternKind {
    id_pfx: "circular-pattern",
    sel_id: "##circular-pattern",
    title: "Circular Pattern",
    cmd: "Sketch.CircularPattern",
};

const RECTANGULAR: PatternKind = PatternKind {
    id_pfx: "rectangular-pattern",
    sel_id: "##pattern",
    title: "Rectangular Pattern",
    cmd: "Sketch.RectangularPattern",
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
    let rows = browser
        .circular_patterns
        .iter()
        .filter(|r| r.sketch == sketch)
        .map(|r| (r.pattern.id.0, r.ordinal));
    draw_pattern_list(ui, state, &CIRCULAR, rows, actions);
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
        .map(|r| (r.pattern.id.0, r.ordinal));
    draw_pattern_list(ui, state, &RECTANGULAR, rows, actions);
}

fn draw_pattern_list(
    ui: &Ui,
    state: &GuiCommandState,
    kind: &PatternKind,
    rows: impl Iterator<Item = (u64, usize)>,
    actions: &mut Vec<GuiShellAction>,
) {
    ui.indent();
    for (id, ordinal) in rows {
        let _id = ui.push_id(format!("{}-{id}", kind.id_pfx));
        let label = format!("{}{ordinal}", kind.title);
        draw_pattern_row(ui, state, kind, &label, actions);
    }
    ui.unindent();
}

fn draw_pattern_row(
    ui: &Ui,
    state: &GuiCommandState,
    kind: &PatternKind,
    label: &str,
    actions: &mut Vec<GuiShellAction>,
) {
    let pos = ui.cursor_screen_pos();
    let action = GuiShellAction::Command(kind.cmd);
    let ok = action.dispatchable(state);
    if pattern_double_clicked(ui, kind.sel_id) && ok {
        actions.push(action.clone());
    }
    crate::widget_abi::literal_text(ui, pos, ui.style_color(StyleColor::Text), label);
    if let Some(_p) = ui.item_menu(None)
        && ui.menu_row_config("Edit Pattern").enabled(ok).build()
    {
        actions.push(action);
    }
}

fn pattern_double_clicked(ui: &Ui, sel_id: &str) -> bool {
    crate::widget_abi::selectable(ui, sel_id, false, true)
        && ui.is_mouse_double_clicked(MouseButton::Left)
}
