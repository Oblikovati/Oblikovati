// SPDX-License-Identifier: GPL-2.0-only
//! The Dimension Settings page: name, decimals, tolerance, and evaluated size.

use super::draft::{Bound, DimensionDraft, NO_CLASS, is_fit};
use super::types::GuiDimensionProperties;
use super::{INVALID_TEXT, choose_precision};
use crate::accessibility::record_input;
use crate::accessible_controls::AccessibleControls;
use imgui::{ComboBoxFlags, StyleColor, Ui};
use oblikovati_api::types::*;

const KINDS: [(ToleranceType, &str); 12] = [
    (TOLERANCE_DEFAULT, "Default"),
    (TOLERANCE_BASIC, "Basic"),
    (TOLERANCE_SYMMETRIC, "Symmetric"),
    (TOLERANCE_DEVIATION, "Deviation"),
    (TOLERANCE_LIMITS_STACKED, "Limits-Stacked"),
    (TOLERANCE_LIMIT_LINEAR, "Limits-Linear"),
    (TOLERANCE_MAX, "MAX"),
    (TOLERANCE_MIN, "MIN"),
    (TOLERANCE_LIMITS_FITS_STACKED, "Limits/Fits-Stacked"),
    (TOLERANCE_LIMITS_FITS_LINEAR, "Limits/Fits-Linear"),
    (
        TOLERANCE_LIMITS_FITS_SHOW_SIZE,
        "Limits/Fits-Show Size Limits",
    ),
    (
        TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE,
        "Limits/Fits-Show Tolerance",
    ),
];
const HOLES: [&str; 10] = [
    NO_CLASS, "D9", "F7", "G7", "H6", "H7", "H8", "H9", "H11", "JS7",
];
const SHAFTS: [&str; 10] = [
    NO_CLASS, "d9", "f7", "g6", "h6", "h7", "h8", "h9", "js6", "zc7",
];
const EVALUATED: [(ModelValueType, &str); 4] = [
    (MODEL_VALUE_UPPER, "Upper Size"),
    (MODEL_VALUE_NOMINAL, "Nominal Size"),
    (MODEL_VALUE_MEDIAN, "Median Size"),
    (MODEL_VALUE_LOWER, "Lower Size"),
];
const NOMINAL_COLOR: [f32; 4] = [0.95, 0.85, 0.2, 1.];
const SIGN_SIZE: [f32; 2] = [22., 0.];

pub(super) fn draw(
    ui: &Ui,
    shown: &GuiDimensionProperties,
    draft: &mut DimensionDraft,
    focus_name: bool,
) {
    if focus_name {
        ui.set_keyboard_focus_here();
    }
    draft.dirty |= field(ui, "Name", &mut draft.name, (true, true));
    let mut decimals = shown.decimals(draft.precision) as i64;
    if choose_precision(ui, "Precision", &mut decimals) {
        (draft.precision, draft.dirty) = (decimals, true);
    }
    field(ui, "Value", &mut draft.value_text(shown), (false, true));
    ui.separator();
    draw_tolerance_sections(ui, shown, draft);
}

fn draw_tolerance_sections(ui: &Ui, shown: &GuiDimensionProperties, draft: &mut DimensionDraft) {
    draw_kind(ui, shown, draft);
    draw_bounds(ui, shown, draft);
    draw_classes(ui, shown, draft);
    draw_evaluated(ui, draft);
}

/// A text field with its caption; true when the user changed the text.
fn field(ui: &Ui, label: &str, text: &mut String, (enabled, valid): (bool, bool)) -> bool {
    let _disabled = ui.begin_disabled(!enabled);
    let red = (!valid).then(|| ui.push_style_color(StyleColor::Text, INVALID_TEXT));
    let input = ui.input_text(label, text).auto_select_all(true);
    let changed = input.read_only(!enabled).build();
    drop(red);
    record_input(ui, label, text, enabled);
    changed
}

fn draw_kind(ui: &Ui, shown: &GuiDimensionProperties, draft: &mut DimensionDraft) {
    let row = KINDS.iter().position(|(kind, _)| *kind == draft.kind);
    // The API has two more types, which this window does not offer.
    let label = row.map_or("Other", |row| KINDS[row].1);
    let mut chosen = row.unwrap_or(KINDS.len());
    let list = ui.drop_list("Type", label);
    let list = list.flags(ComboBoxFlags::HEIGHT_LARGEST);
    if list.choose(&mut chosen, &KINDS.map(|(_, label)| label)) {
        draft.choose_kind(KINDS[chosen].0, shown);
    }
}

fn draw_bounds(ui: &Ui, shown: &GuiDimensionProperties, draft: &mut DimensionDraft) {
    let signs = draft.has_signs();
    let can_turn = draft.kind == TOLERANCE_DEVIATION;
    let (upper, lower) = (draft.upper_enabled(), draft.lower_enabled());
    if signs && draw_sign(ui, "Upper Sign", &mut draft.upper, can_turn) {
        draft.dirty = true;
    }
    let valid = !upper || shown.number(&draft.upper.text).is_some();
    if field(ui, "Upper", &mut draft.upper.text, (upper, valid)) {
        draft.typed_upper();
    }
    if signs && draw_sign(ui, "Lower Sign", &mut draft.lower, can_turn) {
        draft.dirty = true;
    }
    let valid = !lower || shown.number(&draft.lower.text).is_some();
    if field(ui, "Lower", &mut draft.lower.text, (lower, valid)) {
        draft.dirty = true;
    }
}

/// The button turns plus into minus; its own line keeps the field beside it.
fn draw_sign(ui: &Ui, name: &str, bound: &mut Bound, enabled: bool) -> bool {
    let sign = if bound.negative { "-" } else { "+" };
    let pressed = {
        let _disabled = ui.begin_disabled(!enabled);
        let label = format!("{sign}##{name}");
        ui.sign_button(label, &format!("{name} {sign}"), SIGN_SIZE)
    };
    if pressed {
        bound.negative = !bound.negative;
    }
    ui.same_line();
    pressed
}

fn draw_classes(ui: &Ui, shown: &GuiDimensionProperties, draft: &mut DimensionDraft) {
    let enabled = is_fit(draft.kind) && !shown.is_angle;
    if let Some(class) = choose_class(ui, "Hole", &draft.hole, (&HOLES, enabled)) {
        draft.choose_hole(class, shown);
    }
    if let Some(class) = choose_class(ui, "Shaft", &draft.shaft, (&SHAFTS, enabled)) {
        draft.choose_shaft(class, shown);
    }
}

fn choose_class(
    ui: &Ui,
    label: &str,
    current: &str,
    (classes, enabled): (&[&'static str], bool),
) -> Option<&'static str> {
    let _disabled = ui.begin_disabled(!enabled);
    let row = classes.iter().position(|class| *class == current);
    let mut chosen = row.unwrap_or(classes.len());
    let list = ui.drop_list(label, current).enabled(enabled);
    let list = list.flags(ComboBoxFlags::HEIGHT_LARGEST);
    list.choose(&mut chosen, classes).then(|| classes[chosen])
}

fn draw_evaluated(ui: &Ui, draft: &mut DimensionDraft) {
    ui.plain_text("Evaluated Size");
    for (value, label) in EVALUATED {
        let is_nominal = value == MODEL_VALUE_NOMINAL;
        let color = is_nominal.then(|| ui.push_style_color(StyleColor::Text, NOMINAL_COLOR));
        let pressed = ui.radio_row(label, draft.evaluated == value);
        drop(color);
        if pressed {
            draft.evaluated = value;
            draft.dirty = true;
        }
    }
}
