// SPDX-License-Identifier: GPL-2.0-only
//! The size and the width: fields that take a typed value when the user leaves them (#4429).

use crate::accessible_controls::AccessibleControls;
use imgui::Ui;
use oblikovati_foundation::{Dimension, UnitsOfMeasure};

/// A working unit is a centimeter.
const SMALLEST_SIZE_CM: f64 = 0.001; // tol:metric — the smallest letters that a text can have.
const MM_PER_CM: f64 = 10.;
const WIDTHS: std::ops::RangeInclusive<f64> = 1. ..=1000.;

/// A field that keeps a refused value until the user corrects it.
#[derive(Default)]
pub(super) struct ValueField {
    buffer: String,
    /// The field has a text that is not the value of the host.
    is_held: bool,
    takes_focus: bool,
}

/// Room for the letters that a user writes or pastes in one frame.
pub(super) const FIELD_ROOM: usize = 128;

impl ValueField {
    /// Draw the field; the answer is a value that the user typed.
    pub(super) fn draw(&mut self, ui: &Ui, name: &str, shown: &str) -> Option<String> {
        if !self.is_held {
            shown.clone_into(&mut self.buffer);
        }
        if std::mem::take(&mut self.takes_focus) {
            ui.set_keyboard_focus_here();
        }
        // The field drops the letters of one frame that have no room in the buffer.
        self.buffer.reserve(FIELD_ROOM);
        let label = format!("##format-{name}");
        ui.input_text(label, &mut self.buffer)
            .auto_select_all(true)
            .build();
        ui.tell_field(name, &self.buffer);
        self.is_held |= ui.is_item_active();
        self.is_held &= !ui.is_item_deactivated();
        let typed = ui.is_item_deactivated_after_edit();
        typed.then(|| self.buffer.trim().to_owned())
    }

    /// Keep the value in the field after the message about it.
    pub(super) fn hold(&mut self) {
        self.is_held = true;
    }

    pub(super) fn focus(&mut self) {
        self.takes_focus = true;
    }
}

/// The size for a typed text: the row of the list that starts with it, or the text itself.
///
/// The error is the message for the user.
pub(super) fn read_size(
    typed: &str,
    sizes: &[String],
    units: &UnitsOfMeasure,
) -> Result<String, String> {
    let length = units.parse(typed, Dimension::Length).ok();
    let length = length.filter(|it| it.dimension == Dimension::Length);
    if !length.is_some_and(|it| it.value > SMALLEST_SIZE_CM) {
        return Err(size_message(typed));
    }
    let mut rows = sizes.iter();
    let row = rows.find(|size| size.starts_with(typed)).cloned();
    Ok(row.unwrap_or_else(|| with_unit(typed, units.preferred_name(Dimension::Length))))
}

fn with_unit(typed: &str, unit: &str) -> String {
    match typed.ends_with(|it: char| it.is_alphabetic() || it == '"') {
        true => typed.to_owned(),
        false => format!("{typed} {unit}"),
    }
}

fn size_message(typed: &str) -> String {
    let smallest = (SMALLEST_SIZE_CM * MM_PER_CM).to_string();
    let smallest = smallest.trim_start_matches('0');
    format!("{typed:?}: enter a size greater than {smallest} mm.")
}

/// The width for a typed text, as a part of the width of the font in percent.
pub(super) fn read_width(typed: &str) -> Result<f64, String> {
    let width = typed.trim_end_matches(['%', ' ']).parse().ok();
    let width = width.filter(|width| WIDTHS.contains(width));
    width.ok_or_else(|| {
        let (least, most) = (WIDTHS.start(), WIDTHS.end());
        format!("{typed:?} is not in the expected range. Enter a width from {least} to {most}.")
    })
}
