// SPDX-License-Identifier: GPL-2.0-only
//! Row controls and validation helpers for the Geometry Properties dialog.
use super::super::line_style_lists::{CONTROL_WIDTH, VARIES};
use super::{Editing, PropertiesTarget};
use crate::{GuiCommandState, GuiShellAction, GuiSpatialCurveStyle};
use imgui::{StyleColor, Ui};

const INVALID_TEXT_COLOR: [f32; 4] = [0.95, 0.15, 0.15, 1.0];

pub(super) fn parse_scale(text: &str) -> Option<f32> {
    let normalized = text.trim().replace(',', ".");
    if normalized.is_empty() {
        return None;
    }
    let value = normalized.parse::<f32>().ok()?;
    (value.is_finite() && value >= 0.0).then_some(value)
}

/// The value stays beside its box, kept for when Scale is checked again.
pub(super) fn scale_row(ui: &Ui, editing: &mut Editing) {
    let scaled = scale_toggle(ui, editing);
    ui.same_line();
    let _muted = ui.begin_disabled(!scaled);
    ui.set_next_item_width(CONTROL_WIDTH / 2.);
    if editing.mixed_scale {
        let mut varies = VARIES.to_owned();
        ui.input_text("##line-scale", &mut varies)
            .read_only(true)
            .build();
        return crate::accessibility::record_input(ui, "Scale value", VARIES, scaled);
    }
    draw_scale_input(ui, editing, scaled);
}

fn scale_toggle(ui: &Ui, editing: &mut Editing) -> bool {
    let mut scaled = !editing.mixed_scale && editing.scale_checked;
    if crate::accessibility::checkbox(ui, "Scale", &mut scaled, true) {
        editing.mixed_scale = false;
        editing.scale_checked = scaled;
        editing.lists.style.scale =
            scaled.then(|| parse_scale(&editing.scale_text).unwrap_or(editing.scale_shown));
    }
    scaled
}

fn draw_scale_input(ui: &Ui, editing: &mut Editing, scaled: bool) {
    let invalid = editing.scale_checked && parse_scale(&editing.scale_text).is_none();
    let _invalid_color = invalid
        .then(|| crate::widget_abi::push_style_color(ui, StyleColor::Text, INVALID_TEXT_COLOR));
    if std::mem::take(&mut editing.refocus_scale) {
        ui.set_keyboard_focus_here();
    }
    let edited = ui
        .input_text("##line-scale", &mut editing.scale_text)
        .auto_select_all(true)
        .build();
    crate::accessibility::record_input(ui, "Scale value", &editing.scale_text, scaled);
    if edited
        && editing.scale_checked
        && let Some(value) = parse_scale(&editing.scale_text)
    {
        editing.scale_shown = value;
        editing.lists.style.scale = Some(value);
    }
}

pub(super) enum AnswerOutcome {
    Stay,
    Close,
    InvalidScale,
}

pub(super) fn answer_row(
    ui: &Ui,
    state: &GuiCommandState,
    editing: &mut Editing,
    actions: &mut Vec<GuiShellAction>,
) -> AnswerOutcome {
    let (invalid, changed) = edit_status(editing);
    let (ok, cancel, applied) = draw_answer_buttons(ui, changed);
    if changed && (ok || applied) {
        if invalid {
            return AnswerOutcome::InvalidScale;
        }
        commit_editing_style(state, editing, actions);
    }
    if ok || cancel {
        AnswerOutcome::Close
    } else {
        AnswerOutcome::Stay
    }
}

pub(super) fn commit_editing_style(
    state: &GuiCommandState,
    editing: &mut Editing,
    actions: &mut Vec<GuiShellAction>,
) {
    emit_apply(state, editing, actions);
    editing.applied = editing.lists.style.clone();
    editing.applied_varies = editing.lists.varies;
}

pub(super) fn edit_status(editing: &Editing) -> (bool, bool) {
    let invalid =
        !editing.mixed_scale && editing.scale_checked && parse_scale(&editing.scale_text).is_none();
    let changed = editing.lists.style != editing.applied
        || editing.lists.varies != editing.applied_varies
        || invalid;
    (invalid, changed)
}

fn draw_answer_buttons(ui: &Ui, changed: bool) -> (bool, bool, bool) {
    let ok = crate::widget_abi::button(ui, "OK", [80., 0.]);
    ui.same_line();
    let cancel = crate::widget_abi::button(ui, "Cancel", [80., 0.]);
    ui.same_line();
    let _muted = ui.begin_disabled(!changed);
    (
        ok,
        cancel,
        crate::widget_abi::button(ui, "Apply", [80., 0.]),
    )
}

fn emit_apply(state: &GuiCommandState, editing: &Editing, actions: &mut Vec<GuiShellAction>) {
    actions.push(style_action(state.document.unwrap_or(0), editing));
}

fn style_action(document: u64, editing: &Editing) -> GuiShellAction {
    let style = editing.lists.style.clone();
    match &editing.target {
        PropertiesTarget::Sketch(sketch) => GuiShellAction::SetSketchLineStyle {
            document,
            sketch: *sketch,
            style,
        },
        PropertiesTarget::Block(block) => GuiShellAction::SetBlockStyle {
            document,
            block: block.clone(),
            style,
        },
        PropertiesTarget::Curves(curves) => {
            let change = curve_change(curves.clone(), &editing.lists);
            GuiShellAction::SetSpatialCurveStyle { document, change }
        }
    }
}

fn curve_change(
    curves: Vec<oblikovati_foundation::SketchLocalEntityId>,
    lists: &crate::application::model_browser::line_style_lists::StyleLists,
) -> GuiSpatialCurveStyle {
    GuiSpatialCurveStyle {
        curves,
        style: lists.style.clone(),
        varies: lists.varies,
    }
}
