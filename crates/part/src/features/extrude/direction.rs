// SPDX-License-Identifier: GPL-2.0-only
//! The side of the sketch on which the Extrude panel makes material (#4424).
use crate::document::PartDocument;
use crate::feature::sketch_prism::{SketchPrismExtent, SketchPrismRecipe, ThroughAllDirection};
use crate::features::panel_input::PanelInput;
use crate::features::panel_values::length_value;
use crate::features::spec::{InitialPanelValues, expr_val};
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::DomainError;
use serde_json::{Map, Value, json};

/// The direction with one distance for each side of the sketch.
pub(crate) const ASYMMETRIC: &str = "Asymmetric";
pub(super) const DIRECTIONS: &[&str] = &["Default", "Flipped", "Symmetric", ASYMMETRIC];

/// The direction arguments of the request.
///
/// The default direction stays out of the request, because a pocket in a cylinder finds its own.
pub(super) fn arguments(
    input: &mut PanelInput<'_>,
    extent: &str,
) -> Result<Map<String, Value>, DomainError> {
    let names = [
        ("Default", ""),
        ("Flipped", "negative"),
        ("Symmetric", "symmetric"),
        (ASYMMETRIC, ASYMMETRIC),
    ];
    let direction = input.choice_as("direction", &names)?;
    let mut args = Map::new();
    if direction != ASYMMETRIC {
        input.not_applicable(&["distance2"]);
        args.extend((!direction.is_empty()).then(|| ("direction".into(), json!(direction))));
        return Ok(args);
    }
    if extent != "distance" {
        return Err(input.refuse("direction", "Asymmetric only for the extent Distance"));
    }
    let second = input.expression("distance2")?;
    args.insert("secondDistance".into(), json!(second));
    Ok(args)
}

/// Give the taper the other sign.
pub(super) fn reverse_taper(values: &mut InitialPanelValues) {
    let Some(PanelValue::Expression(taper)) = values.get("taper") else {
        return;
    };
    let reversed = negated(taper);
    values.insert("taper".into(), PanelValue::Expression(reversed));
}

fn negated(expression: &str) -> String {
    let text = expression.trim();
    let (sign, size) = match text.strip_prefix('-') {
        Some(size) => ("", size.trim_start()),
        None => ("-", text),
    };
    match size.contains(['+', '-', '*', '/']) {
        true => format!("-1 * ({text})"),
        false => format!("{sign}{size}"),
    }
}

/// The name of the direction in the panel.
pub(super) fn shown(recipe: &SketchPrismRecipe) -> &'static str {
    match &recipe.extent {
        Some(SketchPrismExtent::ThroughAll { direction }) => match direction {
            ThroughAllDirection::Positive => "Default",
            ThroughAllDirection::Negative => "Flipped",
            ThroughAllDirection::Symmetric => "Symmetric",
        },
        _ if recipe.second_depth.is_some() => ASYMMETRIC,
        _ if recipe.centered_normal => "Symmetric",
        _ if recipe.reversed_normal => "Flipped",
        _ => "Default",
    }
}

pub(super) fn shown_second_distance(recipe: &SketchPrismRecipe, doc: &PartDocument) -> PanelValue {
    let second = recipe.second_depth.as_ref();
    second.map_or_else(|| expr_val(10.0, "mm"), |length| length_value(length, doc))
}
