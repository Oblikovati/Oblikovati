// SPDX-License-Identifier: GPL-2.0-only
//! Check the sizes that the user types into a Part panel.

use super::list_field::RowSpec;
use crate::tolerances::DIRECTION_TOL;
use oblikovati_command_core::{PanelControlSpec, PanelValue, PropertyPanelSpec};
use oblikovati_foundation::{Dimension, Quantity};
use oblikovati_parameters::ParameterSheet;
use std::f64::consts::TAU;

/// The first cell of a table that does not have a correct size.
pub(crate) fn rows_error(
    id: &str,
    spec: &RowSpec,
    rows: &[Vec<String>],
    parameters: &ParameterSheet,
) -> Option<String> {
    let mut cells = rows.iter().enumerate().flat_map(|(row, cells)| {
        let cells = cells.iter().zip(spec.columns).enumerate();
        cells.map(move |(at, (text, (_, size)))| (format!("{id}/{row}/{at}"), text, *size))
    });
    cells.find_map(|(cell, text, size)| {
        // A position can be zero, but a radius cannot.
        let positive = size != Dimension::Unitless;
        let value = PanelValue::Expression(text.clone());
        validate_quantity_value(&cell, &value, size, parameters, positive)
    })
}

fn sorted_last_column<'a>(
    rows: &'a [Vec<String>],
    parameters: &ParameterSheet,
) -> Vec<(f64, &'a String)> {
    let mut sizes: Vec<_> = rows
        .iter()
        .filter_map(|row| row.last())
        .filter_map(|text| Some((eval_quantity_expression(parameters, text).ok()?.value, text)))
        .collect();
    sizes.sort_by(|a, b| a.0.total_cmp(&b.0));
    sizes
}

/// Show the smallest and the largest size of the last column below the table.
pub(crate) fn range_note(
    panel: &mut PropertyPanelSpec,
    id: &str,
    spec: &RowSpec,
    rows: &[Vec<String>],
    parameters: &ParameterSheet,
) {
    let sizes = sorted_last_column(rows, parameters);
    let ([(_, least), .., (_, most)], Some((title, _))) = (&sizes[..], spec.columns.last()) else {
        return;
    };
    note_after(
        panel,
        id,
        "range",
        format!("{title} from {least} to {most}"),
    );
}

/// Put a line of text below the control `id`.
pub(crate) fn note_after(panel: &mut PropertyPanelSpec, id: &str, name: &str, text: String) {
    let note = PanelControlSpec::Note {
        id: format!("{id}/{name}"),
        text,
    };
    let is_table = |control: &PanelControlSpec| control.id() == id;
    for section in &mut panel.sections {
        if let Some(at) = section.controls.iter().position(is_table) {
            section.controls.insert(at + 1, note);
            return;
        }
    }
}

pub(crate) fn extract_quantity_value(
    val: &PanelValue,
    parameters: &ParameterSheet,
) -> Option<(Result<Quantity, ()>, String)> {
    match val {
        PanelValue::Quantity(q) => Some((Ok(*q), format!("{} ({:?})", q.value, q.dimension))),
        PanelValue::Expression(expr) => {
            Some((eval_quantity_expression(parameters, expr), expr.clone()))
        }
        _ => None,
    }
}

pub(crate) fn validate_quantity_value(
    id: &str,
    val: &PanelValue,
    expected: Dimension,
    parameters: &ParameterSheet,
    require_positive: bool,
) -> Option<String> {
    let (qty, raw) = extract_quantity_value(val, parameters)?;
    let ok = qty.is_ok_and(|q| {
        (q.dimension == expected || q.dimension == Dimension::Unitless)
            && q.value.is_finite()
            && (!require_positive || q.value > 0.0)
    });
    (!ok).then(|| quantity_value_error(id, &raw, expected, require_positive))
}

/// A revolve turns more than nothing, and not more than one full turn.
pub(crate) fn turn_error(
    id: &str,
    val: &PanelValue,
    parameters: &ParameterSheet,
) -> Option<String> {
    let (angle, raw) = extract_quantity_value(val, parameters)?;
    let turn = angle.ok().map(|angle| match angle.dimension {
        // A number without a unit is a number of degrees.
        Dimension::Unitless => angle.value.to_radians(),
        _ => angle.value,
    })?;
    let is_turn = turn > DIRECTION_TOL && turn <= TAU + DIRECTION_TOL;
    (!is_turn).then(|| {
        format!(
            "field {id:?} got {raw:?}; Out of Range, expected more than 0 deg and at most 360 deg"
        )
    })
}

fn eval_quantity_expression(parameters: &ParameterSheet, raw: &str) -> Result<Quantity, ()> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(());
    }
    parameters.evaluate_expression(trimmed).map_err(|_| ())
}

fn quantity_value_error(
    id: &str,
    raw: &str,
    expected: Dimension,
    require_positive: bool,
) -> String {
    let constraint = if require_positive {
        "finite > 0"
    } else {
        "finite"
    };
    format!("field {id:?} got {raw:?}; expected {expected:?} quantity ({constraint})")
}
