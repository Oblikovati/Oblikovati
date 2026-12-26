// SPDX-License-Identifier: GPL-2.0-only
//! A number of a form: its text, the wheel, a slider for a share, and buttons for one step.

use super::{
    form::{FieldPen, FormUi},
    number,
};
use crate::GuiAccessibleRole as Role;
use crate::accessible_controls::AccessibleControls;
use oblikovati_command_core::{SurfaceNumber, SurfaceValue};

const TEXT_WIDTH: f32 = 100.;

pub(super) fn draw(form: &mut FormUi, pen: &mut FieldPen<'_>, shown: &SurfaceNumber) {
    if number::is_share(shown) {
        slider(pen, shown);
        pen.ui.same_line();
        return text(form, pen, shown);
    }
    text(form, pen, shown);
    for (sign, verb, steps) in [("-", "Decrease", -1.), ("+", "Increase", 1.)] {
        pen.ui.same_line();
        let name = format!("{verb} {}", pen.name);
        if pen
            .ui
            .sign_button(format!("{sign}##{verb}"), &name, [0.; 2])
        {
            let value = shown.value + steps * number::step(shown);
            pen.change(SurfaceValue::Number(value));
        }
    }
}

fn slider(pen: &mut FieldPen<'_>, shown: &SurfaceNumber) {
    let ui = pen.ui;
    ui.set_next_item_width(TEXT_WIDTH);
    let mut value = shown.value;
    let track = ui.slider_config("##slider", shown.least, shown.most);
    let is_moved = track.display_format("").build(&mut value);
    let name = format!("{} Slider", pen.name);
    let place = number::shown(shown);
    crate::declarative::accessible_values::record_last_value(
        ui,
        Role::TextInput,
        &name,
        &place,
        true,
    );
    if is_moved {
        let step = number::step(shown);
        pen.change(SurfaceValue::Number((value / step).round() * step));
    }
}

/// The host gets a typed number at Enter or when the user leaves the field.
pub(super) fn text(form: &mut FormUi, pen: &mut FieldPen<'_>, shown: &SurfaceNumber) {
    let ui = pen.ui;
    let present = number::shown(shown);
    let open = form.typing.take_if(|(id, _)| *id == pen.field.id);
    let mut words = open.map_or_else(|| present.clone(), |(_, words)| words);
    ui.set_next_item_width(TEXT_WIDTH);
    let field = ui.input_text("##number", &mut words);
    field.auto_select_all(true).build();
    ui.tell_field(&pen.name, &words);
    turn_with_wheel(form, pen, shown);
    if ui.is_item_active() {
        form.typing = Some((pen.field.id.clone(), words));
    } else if ui.is_item_deactivated() && words != present {
        accept(form, pen, shown, &words);
    }
}

fn accept(form: &mut FormUi, pen: &mut FieldPen<'_>, shown: &SurfaceNumber, words: &str) {
    match number::typed(words, shown) {
        Ok(value) => {
            form.refusal.clear();
            pen.change(SurfaceValue::Number(value));
        }
        Err(cause) => form.refusal = format!("{} {cause}", pen.name),
    }
}

fn turn_with_wheel(form: &mut FormUi, pen: &mut FieldPen<'_>, shown: &SurfaceNumber) {
    if !pen.field.enabled || !pen.ui.is_item_hovered() {
        return;
    }
    form.wheel_on_number = true;
    let turns = pen.ui.io().mouse_wheel;
    if turns != 0. {
        let value = number::after_wheel(shown, turns);
        pen.change(SurfaceValue::Number(value));
    }
}
