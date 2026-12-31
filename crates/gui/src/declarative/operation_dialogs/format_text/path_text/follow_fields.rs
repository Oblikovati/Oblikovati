// SPDX-License-Identifier: GPL-2.0-only
//! The controls that tell how a text follows its curve (#4430).

use super::super::{GuiSketchTextChoice, value_field::ValueField};
use super::{GuiPathTextAction as Ask, GuiPathTextChoice as Choice, GuiPathTextWindow};
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

const FIELD_WIDTH: f32 = 80.;
const NOTICE: &str = "Geometry Text Value";
const STRETCHES: std::ops::RangeInclusive<f64> = 1. ..=1000.;
const FIRST: &str = "First";
const OFF: &str = "Off";

/// The fields that take a typed value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Field {
    StartAngle,
    Offset,
    Stretch,
}

const FIELDS: [(Field, &str, &str); 3] = [
    (Field::StartAngle, "Start Angle", Choice::START_ANGLE),
    (Field::Offset, "Offset", Choice::OFFSET),
    (Field::Stretch, "Stretch", Choice::STRETCH),
];

#[derive(Default)]
pub(super) struct FollowFields {
    fields: [ValueField; 3],
    refusal: Option<(Field, String)>,
}

impl FollowFields {
    pub(super) fn draw(&mut self, ui: &Ui, shown: &GuiPathTextWindow) -> Option<Ask> {
        let follow = &shown.follow;
        let mut asked = pair(ui, "Direction", Choice::DIRECTION, follow.second_direction);
        ui.same_line();
        asked = pair(ui, "Position", Choice::POSITION, follow.second_position).or(asked);
        asked = alignment(ui, shown).or(asked);
        ui.same_line();
        let mut fits = follow.fits_text;
        if ui.check_row("Fit Text", &mut fits) {
            let on = if fits { Choice::ON } else { OFF };
            asked = Some(Ask::Choose(Choice::FIT, on.into()));
        }
        asked = self.values(ui, shown).or(asked);
        let edits = ui.sign_button("\u{270e}##path-format-text", "Edit Format", [0.; 2]);
        edits.then_some(Ask::FormatText).or(asked)
    }

    fn values(&mut self, ui: &Ui, shown: &GuiPathTextWindow) -> Option<Ask> {
        let follow = &shown.follow;
        let values = [&follow.start_angle, &follow.offset, &follow.stretch];
        let enabled = [follow.is_arc, true, !follow.fits_text];
        let mut asked = None;
        for (index, (field, label, id)) in FIELDS.into_iter().enumerate() {
            let disabled = ui.begin_disabled(!enabled[index]);
            let typed = labelled(ui, &mut self.fields[index], (label, values[index]));
            drop(disabled);
            ui.same_line();
            match typed.map(|typed| read_value(field, &typed, &shown.controls.units)) {
                Some(Ok(value)) => asked = Some(Ask::Choose(id, value)),
                Some(Err(message)) => self.refuse(ui, field, message),
                None => {}
            }
        }
        asked
    }

    fn refuse(&mut self, ui: &Ui, field: Field, message: String) {
        self.fields[field as usize].hold();
        self.refusal = Some((field, message));
        ui.open_popup(NOTICE);
    }

    /// The message about a refused value. The field gets the keyboard again after it.
    pub(super) fn notice(&mut self, ui: &Ui) -> Option<Ask> {
        let (field, message) = self.refusal.as_ref()?;
        let _notice = ui.modal_dialog(NOTICE)?;
        ui.plain_text(message);
        if ui.push_button("OK##path-text-value") {
            let field = *field as usize;
            ui.close_current_popup();
            self.refusal = None;
            self.fields[field].focus();
        }
        None
    }
}

fn labelled(ui: &Ui, field: &mut ValueField, (label, value): (&str, &str)) -> Option<String> {
    ui.set_next_item_width(FIELD_WIDTH);
    let typed = field.draw(ui, label, value);
    ui.same_line();
    ui.plain_text(label);
    typed
}

/// Two buttons for the two sides or the two directions of a curve.
fn pair(ui: &Ui, name: &str, id: &'static str, is_second: bool) -> Option<Ask> {
    let first = ui.radio_row(format!("{name} 1"), !is_second);
    ui.same_line();
    let second = ui.radio_row(format!("{name} 2"), is_second);
    let option = match (first, second) {
        (true, _) => FIRST,
        (_, true) => Choice::SECOND,
        _ => return None,
    };
    Some(Ask::Choose(id, option.into()))
}

/// A text that uses the full length of the curve has no alignment.
fn alignment(ui: &Ui, shown: &GuiPathTextWindow) -> Option<Ask> {
    let _disabled = ui.begin_disabled(shown.follow.fits_text);
    let mut asked = None;
    for (index, side) in ["Left", "Center", "Right"].into_iter().enumerate() {
        if index > 0 {
            ui.same_line();
        }
        if ui.radio_row(side, shown.controls.horizontal == side) {
            asked = Some(Ask::Choose(GuiSketchTextChoice::HORIZONTAL, side.into()));
        }
    }
    asked
}

/// The value with its unit. The error is the message for the user.
pub(super) fn read_value(
    field: Field,
    typed: &str,
    units: &UnitsOfMeasure,
) -> Result<String, String> {
    let of_unit = |dimension| {
        let read = units.parse(typed, dimension).ok();
        let read = read.filter(|it| it.dimension == dimension && it.value.is_finite());
        read.map(|_| typed.to_owned())
    };
    let read = match field {
        Field::StartAngle => of_unit(Dimension::Angle),
        Field::Offset => of_unit(Dimension::Length),
        Field::Stretch => read_percent(typed),
    };
    read.ok_or_else(|| refusal(field, typed))
}

fn read_percent(typed: &str) -> Option<String> {
    let number = typed.trim_end_matches(['%', ' ']).parse::<f64>().ok();
    let number = number.filter(|number| STRETCHES.contains(number));
    number.map(|number| number.to_string())
}

fn refusal(field: Field, typed: &str) -> String {
    let wanted = match field {
        Field::StartAngle => "an angle".to_owned(),
        Field::Offset => "a length".to_owned(),
        Field::Stretch => format!("a number from {} to {}", STRETCHES.start(), STRETCHES.end()),
    };
    format!("{typed:?}: the expression evaluates out of the expected range. Enter {wanted}.")
}
