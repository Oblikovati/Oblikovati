// SPDX-License-Identifier: GPL-2.0-only
//! The values that the panel of a rolled edge refuses at once, also before the user selects a curve
//! (#4405).
use super::{
    fillet_flange::{self, WALL_ANGLE},
    panel_gap::{self, DISTANCE},
    side_names::{FILLET, Field, PRIMARY, SECONDARY, SideNames},
    tube_flange,
};
use crate::{
    features::{panel_values::value_text, shown_fields::is_shown, spec::prelude::*},
    surfacing::fillets_blends::edge_roll::RollSize,
};
use oblikovati_parameters::ParameterSheet;

const TOOLS: [&str; 3] = [
    fillet_flange::COMMAND,
    tube_flange::COMMAND,
    panel_gap::COMMAND,
];

/// Why the tool `command` cannot have the value of `field`. A field that is not in the panel has no
/// effect, and a text without a value has its own refusal.
///
/// Example: `let text = refusal(COMMAND, "wallAngle", &values, parameters);`
pub(crate) fn refusal(
    command: &str,
    field: &str,
    values: &InitialPanelValues,
    parameters: &ParameterSheet,
) -> Option<String> {
    let (size, dimension) = size_of(field)?;
    if !TOOLS.contains(&command) || !is_shown(command, field, values) {
        return None;
    }
    let text = value_text(values.get(field)?);
    size.refusal(number_of(&text, dimension, parameters)?)
}

/// The size that a field has, and its dimension.
fn size_of(field: &str) -> Option<(RollSize, Dimension)> {
    match field {
        WALL_ANGLE => Some((RollSize::WallAngle, Dimension::Angle)),
        DISTANCE => Some((RollSize::GapDistance, Dimension::Length)),
        _ => {
            let side = |(names, section)| size_of_side(names, section, field);
            [
                (&FILLET, RollSize::Section),
                (&PRIMARY, RollSize::GapSection),
                (&SECONDARY, RollSize::GapSection),
            ]
            .into_iter()
            .find_map(side)
        }
    }
}

fn size_of_side(
    names: &SideNames,
    section: RollSize,
    field: &str,
) -> Option<(RollSize, Dimension)> {
    let is_one_of = |fields: &[Field]| fields.iter().any(|it| it.id == field);
    if is_one_of(&names.sizes) {
        return Some((section, Dimension::Length));
    }
    if is_one_of(&names.angles) {
        return Some((RollSize::FlangeAngle, Dimension::Angle));
    }
    if field == names.factor.id {
        return Some((RollSize::FormFactor, Dimension::Unitless));
    }
    (field == names.length.id).then_some((RollSize::FlangeLength, Dimension::Length))
}

/// The value in cm or in degrees. A number without a unit has the unit of the document.
fn number_of(text: &str, dimension: Dimension, parameters: &ParameterSheet) -> Option<f64> {
    let text = text.trim();
    let text = match parameters.find(text) {
        Some(_) => text.to_owned(),
        None => parameters.qualify_authored(text, dimension),
    };
    let quantity = parameters.evaluate_expression(&text).ok()?;
    let value = (quantity.dimension == dimension).then_some(quantity.value)?;
    Some(match dimension {
        Dimension::Angle => value.to_degrees(),
        _ => value,
    })
}

#[cfg(test)]
#[path = "value_limits_tests.rs"]
mod tests;
