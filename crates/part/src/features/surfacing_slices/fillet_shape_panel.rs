// SPDX-License-Identifier: GPL-2.0-only
//! The crown of a chamfer and the number of spans in the panel of the surface fillet (#4405).
use super::panel_parts::{choice, number, quantity, shown_choice, toggle};
use crate::{
    features::{panel_input::PanelInput, spec::prelude::*},
    surfacing::fillets_blends::{CrownMode, FilletCrown, FilletSpans, SurfaceFilletSpec},
};
use serde_json::{Value, json};

const OFF: &str = "Off";
const PROPORTIONAL: &str = "Proportional";
const ABSOLUTE: &str = "Absolute";
/// The argument `crownValue` is a length in one mode, and a number in the other one.
const HEIGHT: &str = "crownValue";
const FRACTION: &str = "crownFraction";
const SPAN_RULES: &[(&str, &str)] = &[("Maximum", "maximum"), ("Exact", "exact")];

pub(super) const CROWN_MODE: FieldBlueprint = choice(
    "crownMode",
    "Crown Mode",
    &[OFF, PROPORTIONAL, ABSOLUTE],
    OFF,
);
pub(super) const CROWN_FRACTION: FieldBlueprint =
    quantity(FRACTION, "Crown Fraction", Dimension::Unitless, "0.1");
pub(super) const CROWN_HEIGHT: FieldBlueprint =
    quantity(HEIGHT, "Crown Height", Dimension::Length, "0.1 cm");
pub(super) const EXPLICIT: FieldBlueprint = toggle("explicitControl", "Explicit Control", false);
pub(super) const SPAN_RULE: FieldBlueprint =
    choice("spanRule", "Span Rule", &["Maximum", "Exact"], "Maximum");
pub(super) const MAX_SPANS: FieldBlueprint =
    quantity("maxSpans", "Spans", Dimension::Unitless, "16");

/// `None` for a field of another part of the panel.
pub(super) fn is_shown(field: &str, section: &str, values: &InitialPanelValues) -> Option<bool> {
    let is_chamfer = section == "Chamfer";
    let has_mode = |mode: &str| {
        let chosen = values.get("crownMode");
        is_chamfer && matches!(chosen, Some(PanelValue::Choice(name)) if name == mode)
    };
    match field {
        "crownMode" => Some(is_chamfer),
        FRACTION => Some(has_mode(PROPORTIONAL)),
        HEIGHT => Some(has_mode(ABSOLUTE)),
        "spanRule" | "maxSpans" => {
            Some(values.get("explicitControl") == Some(&PanelValue::Toggle(true)))
        }
        _ => None,
    }
}

/// The fields in `hidden` have no argument.
pub(super) fn add_shape(
    input: &mut PanelInput<'_>,
    hidden: &[&'static str],
    args: &mut Value,
) -> Result<(), DomainError> {
    if !hidden.contains(&"crownMode") {
        add_crown(input, args)?;
    }
    if input.toggle("explicitControl")? {
        args["spanRule"] = json!(input.choice_as("spanRule", SPAN_RULES)?);
        args["maxSpans"] = json!(input.count("maxSpans")?);
    }
    Ok(())
}

fn add_crown(input: &mut PanelInput<'_>, args: &mut Value) -> Result<(), DomainError> {
    let (mode, value) = match input.choice("crownMode")?.as_str() {
        PROPORTIONAL => ("proportional", input.expression(FRACTION)?),
        ABSOLUTE => ("absolute", input.expression(HEIGHT)?),
        _ => return Ok(()),
    };
    args["crownMode"] = json!(mode);
    args["crownValue"] = json!(value);
    Ok(())
}

/// `parameter` is the name of the parameter that gives the crown, when it has one.
pub(super) fn shown(spec: &SurfaceFilletSpec, parameter: Option<String>) -> InitialPanelValues {
    let mut values = shown_crown(spec.crown, parameter);
    let (rule, count) = match spec.spans {
        FilletSpans::Automatic => return values,
        FilletSpans::Maximum(count) => ("maximum", count),
        FilletSpans::Exact(count) => ("exact", count),
    };
    values.extend(panel_map([
        ("explicitControl", PanelValue::Toggle(true)),
        ("spanRule", shown_choice(SPAN_RULES, rule)),
        ("maxSpans", number(count as f64)),
    ]));
    values
}

/// A crown of 0 is a straight section.
fn shown_crown(crown: FilletCrown, parameter: Option<String>) -> InitialPanelValues {
    if crown.value == 0.0 {
        return panel_map([("crownMode", choice_value(OFF))]);
    }
    let (mode, field, value) = match crown.mode {
        CrownMode::Proportional => (PROPORTIONAL, FRACTION, number(crown.value)),
        CrownMode::Absolute => (ABSOLUTE, HEIGHT, expr_val(crown.value, "cm")),
    };
    let value = parameter.map_or(value, PanelValue::Expression);
    panel_map([("crownMode", choice_value(mode)), (field, value)])
}

#[cfg(test)]
#[path = "fillet_shape_panel_tests.rs"]
mod tests;
