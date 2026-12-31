// SPDX-License-Identifier: GPL-2.0-only
//! The format of a text: the options of the window, and the values of the API (#4429).

use super::{
    content::{HORIZONTAL, SPACINGS, TextContent, VERTICAL},
    values::shown_length,
};
use oblikovati_api::{
    types::{
        SketchTextLineSpacing, SketchTextStyle, TEXT_LINE_SPACING_DOUBLE,
        TEXT_LINE_SPACING_EXACTLY, TEXT_LINE_SPACING_MULTIPLE, TEXT_LINE_SPACING_ONE_AND_HALF,
        TextLineSpacingMode,
    },
    wire::{AddTextArgs, EditTextArgs},
};
use oblikovati_foundation::{Dimension, UnitsOfMeasure};
use oblikovati_gui::{GuiSketchTextChoice as Choice, GuiSketchTextControls};
use std::sync::Arc;

const SHEET_COLOR: &str = "Sheet Color";
/// A multiple of the normal distance between the lines, when the user has not typed one.
const FIRST_MULTIPLE: f64 = 1.0;

fn named<T: Clone>(rows: &[(&str, T)], name: &str) -> Result<T, String> {
    let row = rows.iter().find(|(known, _)| *known == name);
    row.map(|(_, value)| value.clone()).ok_or_else(|| {
        let known: Vec<&str> = rows.iter().map(|(known, _)| *known).collect();
        format!("Format Text: {name:?}: expected one of {known:?}")
    })
}

fn name_of<T: PartialEq>(rows: &[(&'static str, T)], value: &T) -> &'static str {
    let row = rows.iter().find(|(_, known)| known == value);
    row.map_or("", |(name, _)| name)
}

pub(super) fn number(text: &str) -> Result<f64, String> {
    let read = text.trim().parse::<f64>().ok();
    read.filter(|it| it.is_finite())
        .ok_or_else(|| format!("Format Text: {text:?}: expected a number"))
}

/// A length in centimeters; a length without a unit has the unit of the document.
fn length(text: &str, units: &UnitsOfMeasure) -> Result<f64, String> {
    let read = units.parse(text, Dimension::Length).ok();
    let read = read.filter(|it| it.dimension == Dimension::Length && it.value > 0.0);
    read.map(|it| it.value)
        .ok_or_else(|| format!("Format Text: {text:?}: expected a length greater than zero"))
}

fn first_spacing(mode: TextLineSpacingMode, size_cm: f64) -> SketchTextLineSpacing {
    let value = match &mode {
        mode if *mode == TEXT_LINE_SPACING_MULTIPLE => FIRST_MULTIPLE,
        mode if *mode == TEXT_LINE_SPACING_EXACTLY => size_cm,
        _ => 0.0,
    };
    SketchTextLineSpacing { mode, value }
}

fn spacing_value(
    spacing: &SketchTextLineSpacing,
    typed: &str,
    units: &UnitsOfMeasure,
) -> Result<f64, String> {
    if spacing.mode == TEXT_LINE_SPACING_EXACTLY {
        return length(typed, units);
    }
    let factor = number(typed)?;
    let refused = || format!("Spacing Value {typed:?}: expected a number greater than zero");
    (factor > 0.0).then_some(factor).ok_or_else(refused)
}

fn fill(option: &str) -> Result<(), String> {
    let refused = || format!("Background Fill {option}: a sketch text has only {SHEET_COLOR}");
    (option == SHEET_COLOR).then_some(()).ok_or_else(refused)
}

fn shown_spacing(spacing: &SketchTextLineSpacing, units: &UnitsOfMeasure) -> String {
    match &spacing.mode {
        mode if *mode == TEXT_LINE_SPACING_EXACTLY => shown_length(spacing.value, units),
        mode if *mode == TEXT_LINE_SPACING_MULTIPLE => spacing.value.to_string(),
        _ => String::new(),
    }
}

/// The distance between two rows, as a multiple of the usual distance. An exact distance is
/// compared with the height of the letters.
fn row_pitch(spacing: &SketchTextLineSpacing, size_cm: f64) -> f32 {
    let pitch = match &spacing.mode {
        mode if *mode == TEXT_LINE_SPACING_DOUBLE => 2.0,
        mode if *mode == TEXT_LINE_SPACING_ONE_AND_HALF => 1.5,
        mode if *mode == TEXT_LINE_SPACING_MULTIPLE => spacing.value,
        mode if *mode == TEXT_LINE_SPACING_EXACTLY => spacing.value / size_cm,
        _ => 1.0,
    };
    pitch as f32
}

/// The row of the list that has this size, or the size in the unit of the document.
fn shown_size(size_cm: f64, rows: &[String], units: &UnitsOfMeasure) -> String {
    /// tol:metric — a stored size is the same as a row of the list, in centimeters.
    const SAME_SIZE: f64 = 1.0e-6;
    let is_same =
        |row: &&String| length(row, units).is_ok_and(|it| (it - size_cm).abs() < SAME_SIZE);
    let row = rows.iter().find(is_same).cloned();
    row.unwrap_or_else(|| shown_length(size_cm, units))
}

/// The turn in whole degrees from 0 to 359.
fn quarter_turn(radians: f64) -> u16 {
    radians.to_degrees().round().rem_euclid(360.0) as u16
}

/// The controls of the window for the look of the letters. The caller adds the presets.
pub(super) fn shown_letters(content: &TextContent, units: UnitsOfMeasure) -> GuiSketchTextControls {
    let fixed = GuiSketchTextControls::default();
    GuiSketchTextControls {
        size: shown_size(content.size_cm, &fixed.sizes, &units),
        horizontal: name_of(&HORIZONTAL, &content.horizontal),
        vertical: name_of(&VERTICAL, &content.vertical),
        line_spacing: name_of(&SPACINGS, &content.spacing.mode),
        line_spacing_value: shown_spacing(&content.spacing, &units),
        row_pitch: row_pitch(&content.spacing, content.size_cm),
        rotation: quarter_turn(content.turn),
        units: Arc::new(units),
        ..fixed
    }
}

/// The text as the sketch stores it.
pub(super) fn stored_style(content: &TextContent) -> SketchTextStyle {
    let letters = content.letters();
    SketchTextStyle {
        content: letters.text,
        family: content.font.clone(),
        height: content.size_cm,
        font_size: content.size_cm,
        rotation: content.turn,
        h_align: content.horizontal.clone(),
        v_align: content.vertical.clone(),
        formatting_runs: Some(letters.runs),
        line_spacing: Some(Box::new(content.spacing.clone())),
        stacked_fractions: Some(letters.fractions),
        linked_fields: Some(letters.fields),
    }
}

fn in_centimeters(value: f64) -> String {
    format!("{value} cm")
}

fn in_radians(value: f64) -> String {
    format!("{value} rad")
}

pub(super) fn new_text(sketch_index: i64, [x, y]: [f64; 2], content: &TextContent) -> AddTextArgs {
    let letters = content.letters();
    AddTextArgs {
        sketch_index,
        anchor: Some(vec![x, y]),
        text: letters.text,
        height: in_centimeters(content.size_cm),
        rotation: in_radians(content.turn),
        justify: content.horizontal.0.to_string(),
        v_justify: content.vertical.0.to_string(),
        font: content.font.clone(),
        formatting_runs: Some(letters.runs),
        line_spacing: Some(Box::new(content.spacing.clone())),
        stacked_fractions: Some(letters.fractions),
        linked_fields: Some(letters.fields),
        ..Default::default()
    }
}

/// Only the changed parts, thus a format that the window does not show stays.
pub(super) fn changes(
    (sketch_index, entity_id): (i64, u64),
    content: &TextContent,
    before: &TextContent,
) -> EditTextArgs {
    let args = EditTextArgs {
        sketch_index,
        entity_id,
        justify: content.horizontal.0.to_string(),
        v_justify: content.vertical.0.to_string(),
        font: content.font.clone(),
        ..changed_measures(content, before)
    };
    match content.runs == before.runs {
        true => args,
        false => with_letters(args, content),
    }
}

fn changed_measures(content: &TextContent, before: &TextContent) -> EditTextArgs {
    let sized = content.size_cm != before.size_cm;
    let size = sized.then(|| in_centimeters(content.size_cm));
    let turned = content.turn != before.turn;
    let turn = turned.then(|| in_radians(content.turn));
    let spaced = content.spacing != before.spacing;
    EditTextArgs {
        height: size.clone().unwrap_or_default(),
        font_size: size.unwrap_or_default(),
        rotation: turn.unwrap_or_default(),
        line_spacing: spaced.then(|| Box::new(content.spacing.clone())),
        ..Default::default()
    }
}

fn with_letters(args: EditTextArgs, content: &TextContent) -> EditTextArgs {
    let letters = content.letters();
    EditTextArgs {
        text: Some(Box::new(letters.text)),
        formatting_runs: Some(Box::new(Some(letters.runs))),
        stacked_fractions: Some(Box::new(Some(letters.fractions))),
        linked_fields: Some(Box::new(Some(letters.fields))),
        ..args
    }
}

/// Give the option of one control to the format; false when it is not a control of the format.
pub(super) fn set_format(
    content: &mut TextContent,
    (id, option): (&str, &str),
    units: &UnitsOfMeasure,
) -> Result<bool, String> {
    match id {
        "font" => option.clone_into(&mut content.font),
        Choice::SIZE => content.size_cm = length(option, units)?,
        Choice::HORIZONTAL => content.horizontal = named(&HORIZONTAL, option)?,
        Choice::VERTICAL => content.vertical = named(&VERTICAL, option)?,
        Choice::ROTATION => content.turn = degrees(option)?,
        Choice::FILL => fill(option)?,
        id => return set_spacing(content, (id, option), units),
    }
    Ok(true)
}

fn set_spacing(
    content: &mut TextContent,
    (id, option): (&str, &str),
    units: &UnitsOfMeasure,
) -> Result<bool, String> {
    match id {
        Choice::LINE_SPACING => {
            content.spacing = first_spacing(named(&SPACINGS, option)?, content.size_cm);
        }
        Choice::LINE_SPACING_VALUE => {
            content.spacing.value = spacing_value(&content.spacing, option, units)?;
        }
        _ => return Ok(false),
    }
    Ok(true)
}

/// A turn in degrees as radians.
fn degrees(text: &str) -> Result<f64, String> {
    number(text).map(f64::to_radians)
}

#[cfg(test)]
#[path = "format_tests.rs"]
mod tests;
