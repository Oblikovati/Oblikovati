// SPDX-License-Identifier: GPL-2.0-only
//! The controls that a person edits in an add-in panel (#4411).

use super::pen::PanelPen;
use crate::{GuiAccessibleRole as Role, accessible_controls::AccessibleControls};
use imgui::ComboBoxFlags;
use oblikovati_api::wire::PanelControlSpec;

pub(super) fn text_box(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    if let Some(text) = edited_text(pen, control, pen.width) {
        pen.send_value(control, text);
    }
}

/// Draw the text field and return its text when the person changed it.
fn edited_text(pen: &mut PanelPen, control: &PanelControlSpec, width: f32) -> Option<String> {
    let at = pen.at(control);
    let text = pen.drafts.text(&at, &control.value);
    pen.ui.set_next_item_width(width);
    let field = pen.ui.input_text("##field", text);
    let changed = field.hint(&control.placeholder).build();
    let shown = text.clone();
    pen.record_field(Role::TextInput, control, &shown);
    changed.then_some(shown)
}

pub(super) fn value_editor(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    let steps = control.step.abs() > 0.;
    let buttons = if steps { step_buttons_width(pen) } else { 0. };
    let typed = edited_text(pen, control, (pen.width - buttons).max(24.));
    let stepped = steps.then(|| step_buttons(pen, control)).flatten();
    // The add-in gets only values that it accepts; the person sees the limits.
    if let Some(text) = stepped
        .or(typed)
        .filter(|text| !outside_range(control, text))
    {
        pen.send_value(control, text);
    }
    draw_range_hint(pen, control);
}

fn step_buttons_width(pen: &PanelPen) -> f32 {
    2. * (pen.ui.frame_height() + 4.)
}

fn draw_range_hint(pen: &mut PanelPen, control: &PanelControlSpec) {
    let at = pen.at(control);
    let text = pen.drafts.text(&at, &control.value).clone();
    if outside_range(control, &text) {
        let color = crate::theme::error_accent(pen.ui);
        let limits = format!("Expected a value from {} to {}.", control.min, control.max);
        pen.colored_text(color, &limits);
    }
}

fn step_buttons(pen: &mut PanelPen, control: &PanelControlSpec) -> Option<String> {
    let mut moved = None;
    for (label, sign) in [("-", -1.), ("+", 1.)] {
        pen.ui.same_line_with_spacing(0., 4.);
        let edge = pen.ui.frame_height();
        if crate::widget_abi::button(pen.ui, label, [edge, edge]) {
            moved = stepped_value(control, sign);
        }
    }
    let value = moved?;
    let at = pen.at(control);
    pen.drafts.text(&at, &control.value).clone_from(&value);
    Some(value)
}

/// The number of the value after one step, with the text after the number, for example its unit.
pub(super) fn stepped_value(control: &PanelControlSpec, sign: f64) -> Option<String> {
    let (number, rest) = leading_number(&control.value)?;
    let next = limited(control, number + sign * control.step.abs());
    Some(format!("{}{rest}", rounded_to_step(next, control.step)))
}

/// Steps such as 0.1 leave a small error in the binary number; the person must not see it.
fn rounded_to_step(value: f64, step: f64) -> f64 {
    let digits = (-step.abs().log10().floor()).clamp(0., 12.) as i32 + 2;
    let scale = 10_f64.powi(digits);
    (value * scale).round() / scale
}

fn leading_number(text: &str) -> Option<(f64, &str)> {
    let end = text
        .find(|c: char| !(c.is_ascii_digit() || "+-.".contains(c)))
        .unwrap_or(text.len());
    let (number, rest) = text.split_at(end);
    Some((number.parse().ok()?, rest))
}

fn has_range(control: &PanelControlSpec) -> bool {
    control.min < control.max
}

fn limited(control: &PanelControlSpec, value: f64) -> f64 {
    match has_range(control) {
        true => value.clamp(control.min, control.max),
        false => value,
    }
}

/// An expression has no number of its own, thus only the add-in can check it.
pub(super) fn outside_range(control: &PanelControlSpec, text: &str) -> bool {
    let number = text.trim().parse::<f64>().ok();
    let inside = |value: f64| (control.min..=control.max).contains(&value);
    has_range(control) && number.is_some_and(|value| !inside(value))
}

pub(super) fn check_box(pen: &mut PanelPen, control: &PanelControlSpec) {
    let mut checked = control.value == "true";
    if pen
        .ui
        .check_row(format!("{}##box", control.text), &mut checked)
    {
        pen.send_value(control, checked.to_string());
    }
}

pub(super) fn dropdown(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    pen.ui.set_next_item_width(pen.width);
    let shown = match control.value.is_empty() {
        true => &control.placeholder,
        false => &control.value,
    };
    let list = pen.ui.begin_combo("##field", shown);
    pen.record_field(Role::ListItem, control, shown);
    if list.is_some() {
        draw_options(pen, control);
    }
}

fn draw_options(pen: &mut PanelPen, control: &PanelControlSpec) {
    for (index, option) in control.options.iter().flatten().enumerate() {
        let row = pen.ui.choice_row_config(format!("{option}##{index}"));
        if row.selected(*option == control.value).build() {
            pen.send_value(control, option);
        }
    }
}

/// A text field with a list of proposals: the person can also type a different value.
pub(super) fn combo_box(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    let arrow = pen.ui.frame_height();
    if let Some(text) = edited_text(pen, control, (pen.width - arrow).max(24.)) {
        pen.send_value(control, text);
    }
    pen.ui.same_line_with_spacing(0., 0.);
    let flags = ComboBoxFlags::NO_PREVIEW;
    let list = pen.ui.begin_combo_with_flags("##list", "", flags);
    crate::accessibility::record_button(pen.ui, &format!("{} list", control.text), true);
    if list.is_some() {
        draw_options(pen, control);
    }
}

pub(super) fn slider(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    pen.ui.set_next_item_width(pen.width);
    let mut value = control.value.trim().parse::<f64>().unwrap_or(control.min);
    let track = pen.ui.slider_config("##field", control.min, control.max);
    let moved = track.display_format("%.6g").build(&mut value);
    pen.record_field(Role::TextInput, control, &value.to_string());
    if moved {
        pen.send_value(control, on_step(control, value).to_string());
    }
}

/// The value of the slider at the nearest step from its lower end.
pub(super) fn on_step(control: &PanelControlSpec, value: f64) -> f64 {
    if control.step <= 0. {
        return limited(control, value);
    }
    let steps = ((value - control.min) / control.step).round();
    let value = control.min + steps * control.step;
    limited(control, rounded_to_step(value, control.step))
}

/// One row of buttons of which one is active.
pub(super) fn segmented(pen: &mut PanelPen, control: &PanelControlSpec) {
    pen.caption(control);
    let options = control.options.as_deref().unwrap_or_default();
    let width = pen.width / options.len().max(1) as f32;
    for (index, option) in options.iter().enumerate() {
        if index > 0 {
            pen.ui.same_line_with_spacing(0., 0.);
        }
        let active = *option == control.value;
        let label = format!("{option}##{index}");
        let height = pen.ui.frame_height();
        let clicked = crate::widget_abi::toggle_button(pen.ui, &label, [width, height], active);
        let role = Role::RadioButton;
        crate::accessibility::record_last_item_checked(pen.ui, role, option, true, Some(active));
        if clicked {
            pen.send_value(control, option);
        }
    }
}
