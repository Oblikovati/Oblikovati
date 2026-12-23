// SPDX-License-Identifier: GPL-2.0-only
//! `Sketch.EditCoordinateSystem`: the new origin and axis of a finished sketch.

use super::tool_recipe::SketchToolRecipe;
use oblikovati_api::wire::METHOD_SKETCH_SET_COORDINATE_FRAME;
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use serde_json::{Value, json};

/// Work points and origin points have these prefixes; other text is the key of a vertex or an edge.
const POINT_PREFIXES: [&str; 2] = ["origin/", "point/"];

/// The number of the sketch that the user gave, or `None` for an empty field.
pub(super) fn frame_sketch(recipe: &SketchToolRecipe) -> Result<Option<u64>, DomainError> {
    let raw = recipe.text("sketch");
    if raw.is_empty() {
        return Ok(None);
    }
    let number = raw.parse().map(Some);
    number.map_err(|_| recipe.refused(&format!("the number of a sketch, got {raw:?}")))
}

pub(super) fn frame_request(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Result<(&'static str, Value), DomainError> {
    let mut arguments = json!({});
    let origin = recipe.text("origin");
    if !origin.is_empty() {
        arguments["origin"] = origin_argument(recipe, origin, sheet)?;
    }
    let axis = recipe.text("axis");
    if !axis.is_empty() {
        arguments["alignment"] = json!({
            "axis": axis,
            "axisIsX": recipe.text("frameAxis") == "X",
            "reverse": recipe.text("direction") == "Reverse",
        });
    }
    if origin.is_empty() && axis.is_empty() {
        return Err(recipe.refused("an origin or an axis, got two empty fields"));
    }
    Ok((METHOD_SKETCH_SET_COORDINATE_FRAME, arguments))
}

fn origin_argument(
    recipe: &SketchToolRecipe,
    origin: &str,
    sheet: &ParameterSheet,
) -> Result<Value, DomainError> {
    if POINT_PREFIXES
        .iter()
        .any(|prefix| origin.starts_with(prefix))
    {
        return Ok(json!({"datumRef": origin}));
    }
    if !origin.contains(',') {
        return Ok(json!({"topologyKey": origin}));
    }
    let position = origin
        .split(',')
        .map(|raw| recipe.length(raw.trim(), sheet));
    let position = position.collect::<Result<Vec<f64>, _>>()?;
    if position.len() != 3 {
        let expected = format!("an origin \"x,y,z\", got {origin:?}");
        return Err(recipe.refused(&expected));
    }
    Ok(json!({"position": position}))
}
