// SPDX-License-Identifier: GPL-2.0-only
//! The grid steps of a document as lengths in the unit of the document (#4429).

use oblikovati_api::{types::SketchSettings, wire::DocumentUnitsInfo};
use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};
use oblikovati_foundation::{Dimension, convert_value, numeric_prefix_len};
use std::collections::BTreeMap;

/// The unit of the stored grid steps.
const STORED: &str = "cm";

struct SnapAxis {
    field: &'static str,
    name: &'static str,
    step: fn(&mut SketchSettings) -> &mut f64,
}

const AXES: [SnapAxis; 2] = [
    SnapAxis {
        field: "x_snap_spacing",
        name: "X",
        step: |settings| &mut settings.x_snap_spacing,
    },
    SnapAxis {
        field: "y_snap_spacing",
        name: "Y",
        step: |settings| &mut settings.y_snap_spacing,
    },
];

/// The unit and the decimal places of the document for a length.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct LengthFormat {
    unit: String,
    places: usize,
}

impl Default for LengthFormat {
    fn default() -> Self {
        Self {
            unit: "mm".into(),
            places: 3,
        }
    }
}

impl LengthFormat {
    /// The format of a document. Units without a name have the usual format.
    pub(super) fn of(units: &DocumentUnitsInfo) -> Self {
        if units.length_unit.is_empty() {
            return Self::default();
        }
        Self {
            unit: units.length_unit.clone(),
            places: usize::try_from(units.length_display_precision).unwrap_or_default(),
        }
    }

    /// The format of a length that this module wrote, such as "5.000 mm".
    fn of_text(text: &str) -> Option<Self> {
        let (number, unit) = text.split_at(numeric_prefix_len(text));
        let places = number.trim().split_once('.');
        let unit = Some(unit.trim()).filter(|unit| !unit.is_empty())?;
        Some(Self {
            unit: unit.to_owned(),
            places: places.map_or(0, |(_, decimals)| decimals.len()),
        })
    }

    /// The format that an open panel shows: its fields for the units, or the values that the
    /// document had when the panel opened.
    fn in_panel(spec: &PropertyPanelSpec) -> Self {
        let written = AXES
            .iter()
            .find_map(|axis| spec.live_values.get(axis.field));
        let mut format = written
            .and_then(|text| Self::of_text(text))
            .unwrap_or_default();
        for control in spec.sections.iter().flat_map(|page| &page.controls) {
            match control {
                PanelControlSpec::EnumChoice { id, selected, .. } if id == "length_unit" => {
                    format.unit.clone_from(selected);
                }
                PanelControlSpec::TextInput { id, value, .. } if id == "length_precision" => {
                    format.places = value.trim().parse().unwrap_or(format.places);
                }
                _ => {}
            }
        }
        format
    }

    fn text(&self, centimeters: f64) -> String {
        let shown = convert_value(centimeters, STORED, &self.unit).unwrap_or(centimeters);
        format!("{shown:.*} {}", self.places, self.unit)
    }

    /// The typed length in centimeters. A number without a unit has the unit of the document.
    fn centimeters(&self, typed: &str) -> Option<f64> {
        let typed = typed.trim().replace(',', ".");
        let (number, unit) = typed.split_at(numeric_prefix_len(&typed));
        let unit = Some(unit.trim()).filter(|unit| !unit.is_empty());
        let unit = unit.unwrap_or(&self.unit);
        let number = number.trim().parse().ok()?;
        convert_value(number, unit, STORED).ok()
    }
}

/// The two fields of the panel.
pub(super) fn snap_spacing_controls(
    settings: &SketchSettings,
    format: &LengthFormat,
) -> Vec<PanelControlSpec> {
    let mut settings = settings.clone();
    let fields = AXES.iter();
    fields
        .map(|axis| PanelControlSpec::QuantityInput {
            id: axis.field.into(),
            label: format!("{} Snap Spacing", axis.name),
            dimension: Dimension::Length,
            expression: format.text(*(axis.step)(&mut settings)),
            parameter_menu: false,
        })
        .collect()
}

/// The text of each grid step in the sections, with the identity of its field.
pub(super) fn snap_spacing_texts(sections: &[PanelSection]) -> BTreeMap<String, String> {
    let controls = sections.iter().flat_map(|section| &section.controls);
    let steps = controls.filter_map(|control| match control {
        PanelControlSpec::QuantityInput { id, expression, .. } => Some((id, expression)),
        _ => None,
    });
    let steps = steps.filter(|(id, _)| AXES.iter().any(|axis| axis.field == *id));
    steps.map(|(id, text)| (id.clone(), text.clone())).collect()
}

/// Take the typed step of `field`; a different field changes nothing.
pub(super) fn read_snap_spacing(
    settings: &mut SketchSettings,
    (field, typed): (&str, &str),
    format: &LengthFormat,
) -> Result<(), String> {
    let Some(axis) = AXES.iter().find(|axis| axis.field == field) else {
        return Ok(());
    };
    let step = positive_step(typed, format).ok_or_else(|| {
        let refusal = refusal(axis);
        format!("{refusal}: got {typed:?}, expected a positive length")
    })?;
    let current = (axis.step)(settings);
    // The field shows a rounded value, which must not replace the exact value of the document.
    if format.text(step) != format.text(*current) {
        *current = step;
    }
    Ok(())
}

/// What the panel does when the user leaves a field.
#[derive(Clone, Debug, PartialEq)]
pub(super) struct LeftSpacing {
    /// The length with the unit and the decimal places of the document.
    pub(super) text: Option<String>,
    /// The reason why the grid cannot have this step.
    pub(super) warning: Option<String>,
}

/// The new text and the warning of the field that the user left; `None` for a different field.
pub(super) fn left_snap_spacing(spec: &PropertyPanelSpec, field: &str) -> Option<LeftSpacing> {
    let axis = AXES.iter().find(|axis| axis.field == field)?;
    let mut controls = spec.sections.iter().flat_map(|page| &page.controls);
    let typed = controls.find_map(|control| match control {
        PanelControlSpec::QuantityInput { id, expression, .. } if id == field => Some(expression),
        _ => None,
    })?;
    let format = LengthFormat::in_panel(spec);
    let is_good = positive_step(typed, &format).is_some();
    Some(LeftSpacing {
        text: format.centimeters(typed).map(|step| format.text(step)),
        warning: (!is_good).then(|| refusal(axis)),
    })
}

fn positive_step(typed: &str, format: &LengthFormat) -> Option<f64> {
    format.centimeters(typed).filter(|step| *step > 0.0)
}

fn refusal(axis: &SnapAxis) -> String {
    format!("Invalid expression for {} snap spacing", axis.name)
}
