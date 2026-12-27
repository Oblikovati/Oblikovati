// SPDX-License-Identifier: GPL-2.0-only
//! The Document Settings page: what the texts show, and the standard tolerances.

use super::choose_precision;
use super::document_draft::{ANGULAR_UNIT, DocumentDraft, LINEAR_UNIT, ToleranceTable};
use crate::accessibility::record_input;
use crate::accessible_controls::AccessibleControls;
use imgui::{Key, Ui};

const DISPLAYS: [(&str, &str); 5] = [
    ("value", "Show Value"),
    ("name", "Show Name"),
    ("expression", "Show Expression"),
    ("tolerance", "Show Tolerance"),
    ("preciseValue", "Show Precise Value"),
];
const HEADER_SIZE: [f32; 2] = [24., 0.];
const PRECISION_WIDTH: f32 = 100.;
const TOLERANCE_WIDTH: f32 = 120.;

pub(super) fn draw(ui: &Ui, draft: &mut DocumentDraft) {
    draw_display(ui, draft);
    let settings = &mut draft.settings;
    let linear = &mut settings.linear_dimension_precision;
    let mut changed = choose_precision(ui, "Linear Precision", linear);
    let angular = &mut settings.angular_dimension_precision;
    changed |= choose_precision(ui, "Angular Precision", angular);
    ui.separator();
    let standard = &mut settings.use_standard_tolerances;
    changed |= ui.check_row("Use Standard Tolerancing Values", standard);
    let export = &mut settings.export_standard_tolerances;
    changed |= ui.check_row("Export Standard Tolerance Values", export);
    ui.separator();
    changed |= draw_table(ui, ("Linear", LINEAR_UNIT, 3), &mut draft.linear);
    ui.separator();
    changed |= draw_table(ui, ("Angular", ANGULAR_UNIT, 2), &mut draft.angular);
    draft.dirty |= changed;
}

fn draw_display(ui: &Ui, draft: &mut DocumentDraft) {
    let current = &mut draft.settings.dimension_display_type;
    let row = DISPLAYS.iter().position(|(name, _)| name == current);
    let mut chosen = row.unwrap_or(0);
    let list = ui.drop_list("Modeling Dimension Display", DISPLAYS[chosen].1);
    if list.choose(&mut chosen, &DISPLAYS.map(|(_, label)| label)) {
        *current = DISPLAYS[chosen].0.into();
        draft.dirty = true;
    }
}

/// One table; true when the user changed or added a row. A deleted row alone does not count,
/// because it needs a different change to be applied (dimension-edit-34 and -38).
fn draw_table(ui: &Ui, table: (&str, &str, i64), draft: &mut ToleranceTable) -> bool {
    let (title, unit, decimals) = table;
    let _id = ui.push_id(title);
    ui.plain_text(title);
    let mut changed = false;
    for row in 0..draft.rows.len() {
        changed |= draw_row(ui, title, row, draft);
    }
    let types_text = ui.io().want_text_input;
    if draft.selected.is_some() && !types_text && ui.is_key_pressed_no_repeat(Key::Delete) {
        draft.delete_selected();
    }
    if ui.push_button(format!("Click to add {title}")) {
        draft.add(decimals, unit);
        changed = true;
    }
    changed
}

fn draw_row(ui: &Ui, title: &str, index: usize, draft: &mut ToleranceTable) -> bool {
    let number = index + 1;
    let sign = if draft.selected == Some(index) {
        ">"
    } else {
        " "
    };
    let header_name = format!("{title} Row {number} Header");
    if ui.sign_button(format!("{sign}##header-{index}"), &header_name, HEADER_SIZE) {
        draft.selected = Some(index);
    }
    ui.same_line();
    draw_row_fields(ui, title, index, draft)
}

fn draw_row_fields(ui: &Ui, title: &str, index: usize, draft: &mut ToleranceTable) -> bool {
    let (number, row) = (index + 1, &mut draft.rows[index]);
    ui.set_next_item_width(PRECISION_WIDTH);
    let prec_label = format!("##{title} Row {number} Precision");
    let mut changed = choose_precision(ui, &prec_label, &mut row.precision);
    ui.same_line();
    ui.set_next_item_width(TOLERANCE_WIDTH);
    let tol_id = format!("##tolerance-{index}");
    changed |= ui
        .input_text(tol_id, &mut row.tolerance)
        .auto_select_all(true)
        .build();
    record_input(
        ui,
        &format!("{title} Row {number} Tolerance"),
        &row.tolerance,
        true,
    );
    changed
}
