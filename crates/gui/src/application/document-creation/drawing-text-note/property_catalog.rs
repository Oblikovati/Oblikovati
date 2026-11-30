// SPDX-License-Identifier: GPL-2.0-only
//! Property category lists, sheet property tokens, and model-parameter formatting for Format Text.
use crate::GuiDrawingModelSource;

pub(crate) const PROPERTY_TYPES: [&str; 9] = [
    "Parameters - Model",
    "Parameters - Finish",
    "Parameters - User",
    "Standard Properties",
    "Drawing Properties",
    "Sheet Properties",
    "Piping Style",
    "Physical Properties - Model",
    "Sheet Metal Properties",
];

pub(crate) const SHEET_PROPERTIES: [&str; 5] = [
    "Initial View Scale",
    "Sheet Name",
    "Sheet Number",
    "Sheet Revision",
    "Sheet Size",
];

const STANDARD_PROPERTIES: [&str; 4] = ["Author", "Company", "Part Number", "Title"];
const DRAWING_PROPERTIES: [&str; 3] = ["Designer", "Drawing Number", "Revision Number"];
pub(crate) const PRECISIONS: [&str; 9] = ["0", "1", "2", "3", "4", "5", "6", "7", "8"];

/// Resolve the dependent selector label (`"Parameter"` or `"Property"`), display items, and
/// insertable snippets for the selected Type, Source, and decimal precision.
pub(crate) fn dependent_items(
    prop_type: usize,
    model_sources: &[GuiDrawingModelSource],
    source_index: usize,
    precision: usize,
) -> (&'static str, Vec<String>, Vec<String>) {
    match prop_type {
        0..=2 => {
            let kind_filter = match prop_type {
                0 => Some("Model"),
                2 => Some("User"),
                _ => None,
            };
            let mut labels = Vec::new();
            let mut inserts = Vec::new();
            if let Some(model) = model_sources.get(source_index) {
                for param in &model.parameters {
                    if let Some(want) = kind_filter
                        && !param.kind.eq_ignore_ascii_case(want)
                    {
                        continue;
                    }
                    let (val_text, display_label) = match param.numeric_value {
                        Some(val) => {
                            let rounded = format!("{val:.precision$}");
                            let full = if param.unit.is_empty() {
                                format!("{} ({rounded})", param.name)
                            } else {
                                format!("{} ({rounded} {})", param.name, param.unit)
                            };
                            (rounded, full)
                        }
                        None => (
                            param.formatted.clone(),
                            format!("{} ({})", param.name, param.formatted),
                        ),
                    };
                    labels.push(display_label);
                    inserts.push(val_text);
                }
            }
            ("Parameter", labels, inserts)
        }
        3 => property_entries(&STANDARD_PROPERTIES),
        4 => property_entries(&DRAWING_PROPERTIES),
        5 => property_entries(&SHEET_PROPERTIES),
        _ => ("Property", Vec::new(), Vec::new()),
    }
}

fn property_entries(names: &[&str]) -> (&'static str, Vec<String>, Vec<String>) {
    (
        "Property",
        names.iter().map(|s| (*s).into()).collect(),
        names.iter().map(|s| format!("<{s}>")).collect(),
    )
}
