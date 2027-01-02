// SPDX-License-Identifier: GPL-2.0-only
//! The paper fields of the sheet panel: the size gives the two lengths, and only a custom size lets
//! the user change them (#4427, #4434).

use super::wire::wire_err;
use crate::model::{DrawingSheetEdit, DrawingSheetRecipe};
use oblikovati_api::types::{SHEET_LANDSCAPE, SHEET_SIZE_CUSTOM};
use oblikovati_command_core::{PanelValue, PropertyPanelSpec};
use oblikovati_foundation::DomainError;
use std::collections::BTreeMap;

pub(super) const CUSTOM_MM: &str = "Custom Size (mm)";
const CUSTOM_IN: &str = "Custom Size (in)";
pub(super) const PAPER_SIZES: &[&str] = &[
    "A", "B", "C", "D", "E", "F", "A4", "A3", "A2", "A1", "A0", CUSTOM_IN, CUSTOM_MM,
];
pub(super) const ORIENTATIONS: &[&str] = &["Portrait", "Landscape"];
/// The API has no name for this size, thus a sheet of it is a custom sheet with a label.
const SIZE_F: (&str, [f64; 2]) = ("F", [28.0 * MM_PER_INCH, 40.0 * MM_PER_INCH]);
const MM_PER_INCH: f64 = 25.4;

type Values = BTreeMap<String, PanelValue>;

/// The API name of a size of the panel, for example `ansiD` for `D`.
fn api_size(label: &str) -> String {
    match label {
        "A" | "B" | "C" | "D" | "E" => format!("ansi{label}"),
        "A0" | "A1" | "A2" | "A3" | "A4" => label.to_ascii_lowercase(),
        _ => "custom".to_owned(),
    }
}

fn is_inch(label: &str) -> bool {
    label == CUSTOM_IN || matches!(label, "A" | "B" | "C" | "D" | "E" | "F")
}

fn is_custom(label: &str) -> bool {
    [CUSTOM_IN, CUSTOM_MM].contains(&label)
}

/// A length as the panel shows it, in the unit of the paper: `297 mm` or `22 in`.
pub(super) fn shown_length(size: &str, millimetres: f64) -> String {
    let (value, unit) = if is_inch(size) {
        (millimetres / MM_PER_INCH, "in")
    } else {
        (millimetres, "mm")
    };
    // Four digits hide the rounding of the change between the units.
    let value = (value * 1e4).round() / 1e4;
    format!("{value} {unit}")
}

/// Read a length of the panel in millimetres. A number without a unit has the unit of the paper.
pub(super) fn length_mm(field: &str, size: &str, text: &str) -> Result<f64, DomainError> {
    let text = text.trim();
    let paper = if is_inch(size) { MM_PER_INCH } else { 1.0 };
    let (number, factor) = [("mm", 1.0), ("in", MM_PER_INCH)]
        .iter()
        .find_map(|(unit, factor)| Some((text.strip_suffix(unit)?, *factor)))
        .unwrap_or((text, paper));
    let value = number
        .trim()
        .parse::<f64>()
        .ok()
        .map(|value| value * factor);
    let value = value.filter(|value| value.is_finite() && *value > 0.0);
    value.ok_or_else(|| {
        let expected = "a positive length, for example 297 mm or 11 in";
        wire_err(field, format!("{expected}, got {text:?}"))
    })
}

fn chosen<'a>(values: &'a Values, id: &str, default: &'a str) -> &'a str {
    match values.get(id) {
        Some(PanelValue::Choice(choice)) => choice,
        _ => default,
    }
}

fn typed_mm(values: &Values, id: &str, size: &str) -> Option<f64> {
    match values.get(id) {
        Some(PanelValue::Expression(text)) => length_mm(id, size, text).ok(),
        _ => None,
    }
}

/// The width and the height of a paper of the panel, in millimetres.
fn paper_mm(size: &str, orientation: &str, custom: [f64; 2]) -> Option<[f64; 2]> {
    let is_wide = orientation == "Landscape";
    let sides = match size {
        _ if is_custom(size) => custom,
        _ if size == SIZE_F.0 => SIZE_F.1,
        _ => {
            let paper = DrawingSheetRecipe::with_paper("paper", &api_size(size), "", [0.0; 2]);
            paper.ok()?.dimensions_mm().ok()?
        }
    };
    let [short, long] = [sides[0].min(sides[1]), sides[0].max(sides[1])];
    Some(if is_wide {
        [long, short]
    } else {
        [short, long]
    })
}

/// After a change of the size or the orientation, the two lengths are those of the paper.
pub(super) fn follow_paper(before: &Values, values: &mut Values) {
    let old_size = chosen(before, "size", DEFAULT_SIZE);
    let custom = [("width", 420.0), ("height", 297.0)];
    let custom = custom.map(|(id, default)| typed_mm(before, id, old_size).unwrap_or(default));
    let size = chosen(values, "size", DEFAULT_SIZE).to_owned();
    let orientation = chosen(values, "orientation", "Landscape");
    let Some(paper) = paper_mm(&size, orientation, custom) else {
        return;
    };
    for (id, length) in ["width", "height"].into_iter().zip(paper) {
        let shown = PanelValue::Expression(shown_length(&size, length));
        values.insert(id.to_owned(), shown);
    }
}

pub(super) const DEFAULT_SIZE: &str = "A3";

/// The user can type the lengths of a custom sheet only.
pub(super) fn lock_lengths(panel: &mut PropertyPanelSpec, values: &Values) {
    let is_free = is_custom(chosen(values, "size", DEFAULT_SIZE));
    panel.set_enabled("width", is_free);
    panel.set_enabled("height", is_free);
}

/// Put the paper of the panel into the edit of a sheet.
pub(super) fn set_paper(
    edit: &mut DrawingSheetEdit,
    size: &str,
    orientation: &str,
    typed: [f64; 2],
) -> Result<(), DomainError> {
    let refusal = |cause: String| wire_err("sheet", cause);
    let sides = paper_mm(size, orientation, typed)
        .ok_or_else(|| refusal(format!("one of {PAPER_SIZES:?}, got {size:?}")))?;
    let orient = orientation.to_ascii_lowercase();
    let paper = DrawingSheetRecipe::with_paper(&edit.name, &api_size(size), &orient, sides)
        .map_err(|cause| refusal(cause.to_string()))?;
    edit.size_preset = custom_size_preset(paper.size, size);
    (edit.size, edit.orientation) = (paper.size, paper.orientation);
    [edit.width_mm, edit.height_mm] = [paper.width_mm, paper.height_mm];
    Ok(())
}

fn custom_size_preset(paper_size: oblikovati_api::types::SheetSize, size: &str) -> String {
    if paper_size == SHEET_SIZE_CUSTOM && size != CUSTOM_MM {
        size.to_owned()
    } else {
        String::new()
    }
}

pub(super) fn orientation_label(sheet: &DrawingSheetRecipe) -> &'static str {
    if sheet.orientation == SHEET_LANDSCAPE {
        "Landscape"
    } else {
        "Portrait"
    }
}
