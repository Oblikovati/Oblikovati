// SPDX-License-Identifier: GPL-2.0-only
//! The alignment type of Align Surface and its vector in the panel (#4405).
use super::panel_parts::{choice, number, quantity};
use crate::{
    features::{panel_input::PanelInput, spec::prelude::*},
    surfacing::align_rebuild::AlignDirection,
};
use serde_json::{Value, json};

const TYPE: &str = "alignmentType";
const DEFAULT: &str = "Default";
const COLINEAR: &str = "Colinear";
const DIRECTIONAL: &str = "Directional";
const VECTOR: &str = "vectorOption";
const AXES: [(&str, [f64; 3]); 3] = [
    ("X", [1.0, 0.0, 0.0]),
    ("Y", [0.0, 1.0, 0.0]),
    ("Z", [0.0, 0.0, 1.0]),
];
const TYPED: &str = "Typed";
const PARTS: [&str; 3] = ["vectorX", "vectorY", "vectorZ"];

pub(super) const ALIGNMENT_TYPE: FieldBlueprint = choice(
    TYPE,
    "Alignment Type",
    &[DEFAULT, COLINEAR, DIRECTIONAL],
    DEFAULT,
);
pub(super) const VECTOR_OPTIONS: FieldBlueprint = choice(
    VECTOR,
    "Vector Options",
    &[AXES[0].0, AXES[1].0, AXES[2].0, TYPED],
    AXES[0].0,
);
pub(super) const VECTOR_X: FieldBlueprint =
    quantity(PARTS[0], "Vector X", Dimension::Unitless, "1");
pub(super) const VECTOR_Y: FieldBlueprint =
    quantity(PARTS[1], "Vector Y", Dimension::Unitless, "0");
pub(super) const VECTOR_Z: FieldBlueprint =
    quantity(PARTS[2], "Vector Z", Dimension::Unitless, "0");

fn chosen<'v>(field: &str, values: &'v InitialPanelValues) -> &'v str {
    match values.get(field) {
        Some(PanelValue::Choice(option)) => option,
        _ => "",
    }
}

/// `None` for a field of another part of the panel. A row that the alignment turns must exist, and
/// only one surface can have it.
pub(super) fn is_shown(field: &str, values: &InitialPanelValues) -> Option<bool> {
    let has_row = chosen("continuity", values) != "G0" && chosen("modify", values) != "Both";
    let is_directional = has_row && chosen(TYPE, values) == DIRECTIONAL;
    match field {
        TYPE => Some(has_row),
        VECTOR => Some(is_directional),
        _ if PARTS.contains(&field) => Some(is_directional && chosen(VECTOR, values) == TYPED),
        _ => None,
    }
}

/// The vector gives the tangent only, thus it cannot give a curvature.
pub(super) fn refusal(field: &str, values: &InitialPanelValues) -> Option<String> {
    let is_directional = is_shown(VECTOR, values) == Some(true);
    (field == TYPE && is_directional && chosen("continuity", values) != "G1")
        .then(|| "Directional needs Continuity G1".into())
}

pub(super) fn add_direction(
    input: &mut PanelInput<'_>,
    args: &mut Value,
) -> Result<(), DomainError> {
    let fields = [TYPE, VECTOR].into_iter().chain(PARTS);
    let hidden = fields.filter(|field| is_shown(field, input.values()) == Some(false));
    let hidden: Vec<_> = hidden.collect();
    input.not_applicable(&hidden);
    if hidden.contains(&TYPE) {
        return Ok(());
    }
    let kind = input.choice(TYPE)?;
    args[TYPE] = json!(kind.to_lowercase());
    if kind == DIRECTIONAL {
        args["alignmentVector"] = json!(vector(input)?);
    }
    Ok(())
}

fn vector(input: &mut PanelInput<'_>) -> Result<[f64; 3], DomainError> {
    let option = input.choice(VECTOR)?;
    if let Some((_, axis)) = AXES.iter().find(|(name, _)| *name == option) {
        return Ok(*axis);
    }
    let [x, y, z] = PARTS;
    Ok([input.number(x)?, input.number(y)?, input.number(z)?])
}

pub(super) fn shown(direction: AlignDirection) -> InitialPanelValues {
    let vector = match direction {
        AlignDirection::Default => return panel_map([(TYPE, choice_value(DEFAULT))]),
        AlignDirection::Colinear => return panel_map([(TYPE, choice_value(COLINEAR))]),
        AlignDirection::Directional(vector) => vector,
    };
    let axis = AXES.iter().find(|(_, axis)| *axis == vector);
    let mut values = panel_map([
        (TYPE, choice_value(DIRECTIONAL)),
        (VECTOR, choice_value(axis.map_or(TYPED, |(name, _)| name))),
    ]);
    values.extend(panel_map(
        [0, 1, 2].map(|part| (PARTS[part], number(vector[part]))),
    ));
    values
}

#[cfg(test)]
#[path = "align_direction_panel_tests.rs"]
mod tests;
