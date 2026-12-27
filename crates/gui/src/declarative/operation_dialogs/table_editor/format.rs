// SPDX-License-Identifier: GPL-2.0-only
//! Format Column: the heading, the width, and how the values of a column look.

use super::Table;
use super::columns::above_zero;
use super::fields::{choice, list, text};
use crate::accessible_controls::AccessibleControls;
use crate::declarative::operation_dialogs::rows::{check, radio};
use crate::declarative::view_models::drawing::{
    GuiTableColumnDefinition as Column, GuiTableColumnUnitFormat as UnitFormat,
    GuiTableDecimalMarker as Marker, GuiTableJustification as Justification,
    GuiTableLengthUnit as LengthUnit, GuiTableNumberFormat as NumberFormat,
    GuiTableUnitType as UnitType,
};
use imgui::Ui;

pub(super) struct FormatColumn {
    index: usize,
    column: Column,
    width: String,
    scale: String,
}

impl FormatColumn {
    pub(super) fn new(index: usize, column: &Column) -> Self {
        Self {
            index,
            width: column.width_mm.to_string(),
            scale: column.unit_format.fractional_text_scale.to_string(),
            column: column.clone(),
        }
    }

    /// The result is false when a number is not valid.
    pub(super) fn fields(&mut self, ui: &Ui) -> bool {
        let col = &mut self.column;
        text(ui, "Heading", &mut col.heading, true);
        text(ui, "Width (mm)", &mut self.width, true);
        self.draw_justification_choices(ui);
        ui.separator();
        self.draw_formatting_mode(ui);
        above_zero(&self.width).is_some() && above_zero(&self.scale).is_some()
    }

    fn draw_justification_choices(&mut self, ui: &Ui) {
        let col = &mut self.column;
        let sides = (&Justification::ALL[..], Justification::label as fn(_) -> _);
        choice(
            ui,
            "Heading Justification",
            &mut col.heading_justification,
            sides,
            true,
        );
        choice(
            ui,
            "Value Justification",
            &mut col.value_justification,
            sides,
            true,
        );
    }

    fn draw_formatting_mode(&mut self, ui: &Ui) {
        let column = &mut self.column;
        let is_default = column.use_default_formatting;
        if radio(ui, "Use Default Formatting", is_default, true) {
            column.use_default_formatting = true;
        }
        if radio(ui, "Apply Units Formatting", !is_default, true) {
            column.use_default_formatting = false;
        }
        let has_units = !column.use_default_formatting;
        unit_fields(ui, &mut column.unit_format, has_units);
        let has_scale = has_units && column.unit_format.fractional_scale_enabled();
        text(ui, "Fractional Text Scale", &mut self.scale, has_scale);
    }

    pub(super) fn change(&mut self, table: &mut Table) {
        let (width, scale) = (above_zero(&self.width), above_zero(&self.scale));
        let own = &mut self.column;
        own.width_mm = width.unwrap_or(own.width_mm);
        let format = &mut own.unit_format;
        format.fractional_text_scale = scale.unwrap_or(format.fractional_text_scale);
        if let Some(column) = table.columns.get_mut(self.index) {
            column.clone_from(&self.column);
        }
    }
}

fn unit_fields(ui: &Ui, format: &mut UnitFormat, enabled: bool) {
    number_fields(ui, format, enabled);
    precision(ui, format, enabled);
    // Only a length has a unit that the user can choose.
    let is_length = enabled && format.unit_type == UnitType::Length;
    let units = (&LengthUnit::ALL[..], LengthUnit::label as fn(_) -> _);
    let mut unit = format.units;
    choice(ui, "Units", &mut unit, units, is_length);
    if unit != format.units {
        format.set_units(unit);
    }
    let markers = (&Marker::ALL[..], Marker::label as fn(_) -> _);
    let has_marker = enabled && !format.format.is_fractional();
    let marker = &mut format.decimal_marker;
    choice(ui, "Decimal Marker", marker, markers, has_marker);
    check(ui, "Unit String", &mut format.unit_string, is_length);
    ui.same_line();
    ui.muted_text("Show the unit after each value");
}

/// Another type of unit starts with decimal numbers, because not each format fits it.
fn number_fields(ui: &Ui, format: &mut UnitFormat, enabled: bool) {
    let types = (&UnitType::ALL[..], UnitType::label as fn(_) -> _);
    let mut unit_type = format.unit_type;
    choice(ui, "Unit Type", &mut unit_type, types, enabled);
    if unit_type != format.unit_type {
        format.unit_type = unit_type;
        format.set_format(NumberFormat::Decimal);
    }
    let formats = (&NumberFormat::ALL[..], NumberFormat::label as fn(_) -> _);
    let mut number = format.format;
    let has_format = enabled && format.format_enabled();
    choice(ui, "Format", &mut number, formats, has_format);
    if number != format.format {
        format.set_format(number);
    }
}

fn precision(ui: &Ui, format: &mut UnitFormat, enabled: bool) {
    let rows: &[&str] = match format.format.is_fractional() {
        true => &UnitFormat::FRACTIONAL_PRECISIONS,
        false => &UnitFormat::DECIMAL_PRECISIONS,
    };
    let known = rows.iter().position(|row| *row == format.precision);
    let mut chosen = known.unwrap_or_default();
    list(ui, "Precision", &mut chosen, rows, enabled);
    if Some(chosen) != known {
        format.precision = rows[chosen].to_owned();
    }
}
