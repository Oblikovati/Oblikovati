// SPDX-License-Identifier: GPL-2.0-only
//! The rows and the ends of a helix between the wire and the sketch (#4405).

use super::{Error, eval_angle_rad, eval_length_cm};
use crate::spatial_sketch::{HelixFlatEnd, HelixRow, SpatialSketchHelix};
use oblikovati_api::wire::{HelixEndCondition, HelixShapeRow};
use oblikovati_parameters::ParameterSheet;

const NATURAL: &str = "natural";
const FLAT: &str = "flat";

/// How the rows of a request tell their places.
#[derive(Clone, Copy, PartialEq)]
enum RowPlace {
    Revolution(f64),
    Height(f64),
}

/// The sizes of a constant helix, in the sequence of [`read_rows`].
const CONSTANT_SIZES: [&str; 3] = ["pitch", "height", "taper"];

/// The rows of a request with all their sizes. An empty size is between the sizes of its neighbours.
/// The `constant` sizes of the request must be empty, because the rows give them.
pub(super) fn read_rows(
    params: &ParameterSheet,
    mode: &str,
    rows: &[HelixShapeRow],
    (constant, revolutions): ([&String; 3], f64),
) -> Result<Vec<HelixRow>, Error> {
    check_row_mode(mode)?;
    for (name, text) in CONSTANT_SIZES.into_iter().zip(constant) {
        refuse_constant_size(name, text)?;
    }
    if revolutions != 0.0 {
        refuse_constant_size("revolutions", &revolutions.to_string())?;
    }
    let pitches = column(params, "pitch", rows, |row| &row.pitch)?;
    let diameters = column(params, "diameter", rows, |row| &row.diameter)?;
    let sizes: Vec<_> = pitches.into_iter().zip(diameters).collect();
    placed_rows(params, mode, rows, &sizes)
}

/// The rows with their pitch and diameter at their places.
fn placed_rows(
    params: &ParameterSheet,
    mode: &str,
    rows: &[HelixShapeRow],
    sizes: &[(f64, f64)],
) -> Result<Vec<HelixRow>, Error> {
    let mut found: Vec<HelixRow> = Vec::new();
    for (index, (row, &(pitch, diameter))) in rows.iter().zip(sizes).enumerate() {
        let refused = |cause| Error(format!("helix row {}: {cause}", index + 1));
        let place = row_place(params, mode, row)?.map_err(refused)?;
        let revolution = revolution_of(place, pitch, &found).map_err(refused)?;
        found.push(HelixRow {
            revolution,
            pitch,
            diameter,
        });
    }
    Ok(found)
}

/// One size of all rows.
fn column(
    params: &ParameterSheet,
    name: &str,
    rows: &[HelixShapeRow],
    text: impl Fn(&HelixShapeRow) -> &String,
) -> Result<Vec<f64>, Error> {
    let sizes = rows.iter().map(|row| given_size(params, name, text(row)));
    let sizes = filled(&sizes.collect::<Result<Vec<_>, _>>()?);
    sizes.ok_or_else(|| {
        Error(format!(
            "helix rows: no {name}, expected one in a row or more"
        ))
    })
}

fn given_size(params: &ParameterSheet, name: &str, text: &str) -> Result<Option<f64>, Error> {
    if text.trim().is_empty() {
        return Ok(None);
    }
    let size = eval_length_cm(params, name, text)?;
    match size.is_finite() && size > 0.0 {
        true => Ok(Some(size)),
        false => Err(Error(format!(
            "helix row {name} {text:?}: expected a length more than 0, or no text"
        ))),
    }
}

/// Each size that is not given comes from the nearest given ones, in proportion to the row numbers.
/// `None` when no size is given.
fn filled(sizes: &[Option<f64>]) -> Option<Vec<f64>> {
    let given = sizes.iter().enumerate();
    let given: Vec<(usize, f64)> = given
        .filter_map(|(at, size)| Some((at, (*size)?)))
        .collect();
    let size_at = |at: usize| {
        let before = given.iter().rev().find(|(index, _)| *index <= at);
        let after = given.iter().find(|(index, _)| *index >= at);
        let ((from, a), (to, b)) = (*before.or(after)?, *after.or(before)?);
        let part = (at.max(from) - from) as f64 / (to - from).max(1) as f64;
        Some(a + (b - a) * part)
    };
    (0..sizes.len()).map(size_at).collect()
}

/// The mode of the request tells which place the rows have. Without a mode, each row can have its own.
fn row_place(
    params: &ParameterSheet,
    mode: &str,
    row: &HelixShapeRow,
) -> Result<Result<RowPlace, String>, Error> {
    let refused = |got: &str, expected: &str| Ok(Err(format!("got {got}, expected {expected}")));
    let has_height = !row.height.trim().is_empty();
    match (has_height, row.revolution != 0.0) {
        (true, true) => refused("a height and a revolution", "one of them"),
        (true, false) if mode == "pitchRevolution" => refused("a height", "a revolution"),
        (false, true) if mode == "pitchHeight" => refused("a revolution", "a height"),
        (false, _) => Ok(Ok(RowPlace::Revolution(row.revolution))),
        (true, false) => {
            let height = eval_length_cm(params, "height", &row.height)?;
            Ok(Ok(RowPlace::Height(height)))
        }
    }
}

/// The turn of a row. The pitch is linear between two rows, thus its mean gives the turns of a height.
/// Before the first row the pitch is constant.
fn revolution_of(place: RowPlace, pitch: f64, before: &[HelixRow]) -> Result<f64, String> {
    let height = match place {
        RowPlace::Revolution(revolution) => return Ok(revolution),
        RowPlace::Height(height) => height,
    };
    let from = before.last();
    let start = from.map_or(0.0, |_| height_of_last(before));
    if !height.is_finite() || height < start || (from.is_some() && height == start) {
        return Err(format!("height {height} cm: expected more than {start} cm"));
    }
    let mean = from.map_or(pitch, |row| 0.5 * (row.pitch + pitch));
    Ok(from.map_or(0.0, |row| row.revolution) + (height - start) / mean)
}

/// The distance of the last row from the start of the rows along the axis, in cm.
pub(super) fn height_of_last(rows: &[HelixRow]) -> f64 {
    let first = rows.first().map_or(0.0, |row| row.pitch * row.revolution);
    let steps = rows
        .array_windows()
        .map(|[a, b]: &[HelixRow; 2]| 0.5 * (a.pitch + b.pitch) * (b.revolution - a.revolution));
    first + steps.sum::<f64>()
}

/// The flat end of a request. A natural end has none.
pub(super) fn read_end(
    params: &ParameterSheet,
    name: &str,
    end: &HelixEndCondition,
) -> Result<Option<HelixFlatEnd>, Error> {
    let angles = [&end.transition_angle, &end.flat_angle];
    match end.kind.as_str() {
        FLAT => Ok(Some(HelixFlatEnd {
            transition_radians: eval_angle_rad(params, "transitionAngle", angles[0])?,
            flat_radians: eval_angle_rad(params, "flatAngle", angles[1])?,
        })),
        "" | NATURAL if angles.iter().all(|angle| angle.trim().is_empty()) => Ok(None),
        "" | NATURAL => Err(Error(format!(
            "helix {name} end: got the angles {angles:?} for a natural end, expected a flat end"
        ))),
        other => Err(Error(format!(
            "helix {name} end {other:?}: expected {NATURAL} or {FLAT}"
        ))),
    }
}

/// The stored rows with both places of each one, or nothing for one constant pitch.
pub(super) fn shown_rows(helix: &SpatialSketchHelix) -> Option<Vec<HelixShapeRow>> {
    let rows = &helix.variation.rows;
    let shown = |(index, row): (usize, &HelixRow)| HelixShapeRow {
        diameter: format!("{} cm", row.diameter),
        pitch: format!("{} cm", row.pitch),
        height: format!("{} cm", height_of_last(&rows[..=index])),
        revolution: row.revolution,
    };
    (!rows.is_empty()).then(|| rows.iter().enumerate().map(shown).collect())
}

/// The stored end with its angles in radians.
pub(super) fn shown_end(end: Option<HelixFlatEnd>) -> Option<Box<HelixEndCondition>> {
    let natural = || HelixEndCondition {
        kind: NATURAL.into(),
        ..Default::default()
    };
    let flat = |end: HelixFlatEnd| HelixEndCondition {
        kind: FLAT.into(),
        transition_angle: format!("{} rad", end.transition_radians),
        flat_angle: format!("{} rad", end.flat_radians),
    };
    Some(Box::new(end.map_or_else(natural, flat)))
}

/// The rows give each size, thus the request cannot have `name` also.
pub(super) fn refuse_constant_size(name: &str, text: &str) -> Result<(), Error> {
    if text.trim().is_empty() {
        return Ok(());
    }
    Err(Error(format!(
        "helix with rows: got {name} {text:?}, expected only the sizes in the rows"
    )))
}

/// The modes that rows can have.
fn check_row_mode(mode: &str) -> Result<(), Error> {
    match mode {
        "" | "pitchRevolution" | "pitchHeight" => Ok(()),
        other => Err(Error(format!(
            "helix with rows: got the mode {other:?}, expected pitchRevolution or pitchHeight"
        ))),
    }
}

#[cfg(test)]
#[path = "helix_rows_tests.rs"]
mod tests;
