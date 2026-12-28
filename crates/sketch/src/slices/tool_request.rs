// SPDX-License-Identifier: GPL-2.0-only
//! The 2D sketch tools that a contract method already does: the tool sends the same request as an
//! API client, so there is one implementation of each.

use super::{
    SketchToolKind,
    text_markup::read_marks,
    tool_frame::frame_request,
    tool_recipe::{SketchToolRecipe, ToolEntity, ToolPoint},
};
use oblikovati_api::wire::{
    METHOD_SKETCH_ADD_BLOCK_INSTANCE, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_ADD_PATTERN,
    METHOD_SKETCH_ADD_TEXT, METHOD_SKETCH_AUTO_DIMENSION, METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
    METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE, METHOD_SKETCH_OFFSET, METHOD_SKETCH_PROJECT,
    METHOD_SKETCH_REGION_PROPERTIES, METHOD_SKETCH_TRANSFORM,
};
use oblikovati_foundation::DomainError;
use oblikovati_parameters::ParameterSheet;
use serde_json::{Value, json};

/// A contract method and its arguments, without the sketch index.
pub(super) type ToolRequest = (&'static str, Value);

/// True when a contract method does the work of `kind`.
pub(super) fn uses_contract(kind: SketchToolKind) -> bool {
    uses_creation_contract(kind) || uses_edit_contract(kind)
}

fn uses_creation_contract(kind: SketchToolKind) -> bool {
    use SketchToolKind as K;
    matches!(
        kind,
        K::Text
            | K::EquationCurve
            | K::BridgeCurve
            | K::Offset
            | K::AutoDimension
            | K::ProjectGeometry
            | K::RegionProperties
            | K::EditCoordinateSystem
    )
}

fn uses_edit_contract(kind: SketchToolKind) -> bool {
    use SketchToolKind as K;
    matches!(
        kind,
        K::Move
            | K::Copy
            | K::Mirror
            | K::RectangularPattern
            | K::CircularPattern
            | K::CreateBlock
            | K::PlaceBlock
            | K::ExplodeBlock
    )
}

/// The request of a tool whose picks are already evaluated.
pub(super) fn tool_request(
    recipe: &SketchToolRecipe,
    points: &[ToolPoint],
    entities: &[ToolEntity],
    sheet: &ParameterSheet,
) -> Result<ToolRequest, DomainError> {
    use SketchToolKind as K;
    let ids: Vec<u64> = entities.iter().map(|entity| entity.id.0).collect();
    match recipe.kind {
        K::Text => text(recipe, point(recipe, points, 0)?, sheet),
        K::EquationCurve => equation_curve(recipe, sheet),
        K::BridgeCurve => bridge_curve(recipe, entities),
        K::Offset => offset_request(recipe, &ids, sheet),
        K::Move | K::Copy => move_or_copy(recipe, points, &ids),
        K::Mirror => mirror(recipe, &ids),
        K::RegionProperties => region_properties_request(recipe),
        K::EditCoordinateSystem => frame_request(recipe, sheet),
        _ => pattern_or_block(recipe, points, &ids, sheet),
    }
}

fn offset_request(
    recipe: &SketchToolRecipe,
    ids: &[u64],
    sheet: &ParameterSheet,
) -> Result<ToolRequest, DomainError> {
    let distance = format!("{} cm", recipe.value("primary", sheet)?);
    Ok((
        METHOD_SKETCH_OFFSET,
        json!({"entities": ids, "distance": distance}),
    ))
}

fn move_or_copy(
    recipe: &SketchToolRecipe,
    points: &[ToolPoint],
    ids: &[u64],
) -> Result<ToolRequest, DomainError> {
    let (from, to) = (point(recipe, points, 0)?, point(recipe, points, 1)?);
    let vector = [to[0] - from[0], to[1] - from[1]];
    let op = if recipe.kind == SketchToolKind::Move && !recipe.copy {
        "move"
    } else {
        "copy"
    };
    transform(json!({"op": op, "entities": ids, "vector": vector}))
}

fn region_properties_request(recipe: &SketchToolRecipe) -> Result<ToolRequest, DomainError> {
    let profile = recipe.count("profile", 0..=i64::MAX)?;
    Ok((
        METHOD_SKETCH_REGION_PROPERTIES,
        json!({"profileIndex": profile}),
    ))
}

fn pattern_or_block(
    recipe: &SketchToolRecipe,
    points: &[ToolPoint],
    ids: &[u64],
    sheet: &ParameterSheet,
) -> Result<ToolRequest, DomainError> {
    use SketchToolKind as K;
    match recipe.kind {
        K::RectangularPattern => rectangular_pattern(recipe, ids, sheet),
        K::CircularPattern => circular_pattern(recipe, points, ids, sheet),
        K::AutoDimension => Ok((METHOD_SKETCH_AUTO_DIMENSION, json!({}))),
        K::CreateBlock => Ok((
            METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
            json!({"name": recipe.text("text"), "entityRefs": ids}),
        )),
        K::PlaceBlock => place_block(recipe, points),
        K::ExplodeBlock => explode_block(recipe, ids),
        other => Err(recipe.refused(&format!("a tool with a contract method, got {other:?}"))),
    }
}

fn place_block(
    recipe: &SketchToolRecipe,
    points: &[ToolPoint],
) -> Result<ToolRequest, DomainError> {
    let position = point(recipe, points, 0)?;
    Ok((
        METHOD_SKETCH_ADD_BLOCK_INSTANCE,
        json!({"definition": recipe.text("text"), "position": position}),
    ))
}

fn circular_pattern(
    recipe: &SketchToolRecipe,
    points: &[ToolPoint],
    ids: &[u64],
    sheet: &ParameterSheet,
) -> Result<ToolRequest, DomainError> {
    let angle = format!("{} rad", recipe.value("primary", sheet)?);
    let (count, center) = (recipe.count("sides", 2..=1000)?, point(recipe, points, 0)?);
    Ok((
        METHOD_SKETCH_ADD_PATTERN,
        json!({"kind": "circular", "entities": ids, "count": count, "angle": angle, "center": center}),
    ))
}

fn explode_block(recipe: &SketchToolRecipe, ids: &[u64]) -> Result<ToolRequest, DomainError> {
    let instance = ids
        .first()
        .ok_or_else(|| recipe.refused("one selected block instance"))?;
    Ok((
        METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
        json!({"instanceId": instance}),
    ))
}

/// Projected geometry is outside the sketch, thus its references are keys and not entity IDs.
pub(super) fn project_request(recipe: &SketchToolRecipe) -> ToolRequest {
    (METHOD_SKETCH_PROJECT, json!({"refs": recipe.entities}))
}

fn transform(arguments: Value) -> Result<ToolRequest, DomainError> {
    Ok((METHOD_SKETCH_TRANSFORM, arguments))
}

fn point(
    recipe: &SketchToolRecipe,
    points: &[ToolPoint],
    index: usize,
) -> Result<[f64; 2], DomainError> {
    points.get(index).map(|point| point.at).ok_or_else(|| {
        recipe.refused(&format!(
            "at least {} points, got {}",
            index + 1,
            points.len()
        ))
    })
}

fn text(
    recipe: &SketchToolRecipe,
    anchor: [f64; 2],
    sheet: &ParameterSheet,
) -> Result<ToolRequest, DomainError> {
    let content = recipe.text("text");
    if content.is_empty() {
        return Err(recipe.refused("text, got an empty field"));
    }
    let height = format!("{} cm", recipe.value("primary", sheet)?);
    validate_text_stretch(recipe, sheet)?;
    let parsed = read_marks(content, recipe.text("text_style"), sheet);
    if parsed.content.is_empty() {
        return Err(recipe.refused(&format!("characters between marks, got {content:?}")));
    }
    Ok((
        METHOD_SKETCH_ADD_TEXT,
        text_request_args(anchor, height, recipe, parsed),
    ))
}

fn validate_text_stretch(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Result<(), DomainError> {
    if !recipe.text("stretch").is_empty() && recipe.value("stretch", sheet)? <= 0.0 {
        return Err(recipe.refused("Stretch > 0, got a non-positive value"));
    }
    Ok(())
}

fn text_request_args(
    anchor: [f64; 2],
    height: String,
    recipe: &SketchToolRecipe,
    parsed: super::text_markup::MarkedText,
) -> serde_json::Value {
    let mut args = json!({
        "anchor": anchor, "text": parsed.content, "height": height,
        "formattingRuns": parsed.runs, "linkedFields": parsed.linked
    });
    if let Some(obj) = args.as_object_mut() {
        for (key, field) in [("font", "font"), ("rotation", "start_angle")] {
            let val = recipe.text(field);
            if !val.is_empty() {
                obj.insert(key.into(), json!(val));
            }
        }
    }
    args
}

fn equation_curve(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Result<ToolRequest, DomainError> {
    let raw = recipe.text("text");
    let (x, y) = raw
        .split_once(';')
        .ok_or_else(|| recipe.refused(&format!("two equations \"x(t); y(t)\", got {raw:?}")))?;
    let (t0, t1) = (
        recipe.value("primary", sheet)?,
        recipe.value("secondary", sheet)?,
    );
    let args = json!({
        "kind": "equationCurve", "variant": "parametric", "xExpr": x.trim(),
        "yExpr": y.trim(), "t0": t0, "t1": t1, "construction": recipe.construction,
    });
    Ok((METHOD_SKETCH_ADD_ENTITY, args))
}

/// The picked positions select the ends of the curves that the bridge connects.
fn bridge_curve(
    recipe: &SketchToolRecipe,
    entities: &[ToolEntity],
) -> Result<ToolRequest, DomainError> {
    let [a, b] = entities else {
        return Err(recipe.refused(&format!("two selected curves, got {}", entities.len())));
    };
    let (Some(near_a), Some(near_b)) = (a.at, b.at) else {
        return Err(recipe.refused("the picked position on each curve"));
    };
    let args = json!({
        "kind": "bridgeCurve", "entityRefs": [a.id.0, b.id.0],
        "points": [near_a, near_b], "construction": recipe.construction,
    });
    Ok((METHOD_SKETCH_ADD_ENTITY, args))
}

/// The last selected entity is the mirror line.
fn mirror(recipe: &SketchToolRecipe, ids: &[u64]) -> Result<ToolRequest, DomainError> {
    let [entities @ .., line] = ids else {
        return Err(recipe.refused("the entities, then the mirror line"));
    };
    if entities.is_empty() {
        return Err(recipe.refused("at least one entity before the mirror line"));
    }
    transform(json!({"op": "mirror", "entities": entities, "mirrorLine": line}))
}

fn rectangular_pattern(
    recipe: &SketchToolRecipe,
    ids: &[u64],
    sheet: &ParameterSheet,
) -> Result<ToolRequest, DomainError> {
    Ok((
        METHOD_SKETCH_ADD_PATTERN,
        json!({
            "kind": "rectangular",
            "entities": ids,
            "count1": recipe.count("sides", 1..=1000)?,
            "count2": recipe.count("rows", 1..=1000)?,
            "spacing1": format!("{} cm", recipe.value("primary", sheet)?),
            "spacing2": format!("{} cm", recipe.value("secondary", sheet)?),
            "dir1": [1.0, 0.0],
            "dir2": [0.0, 1.0],
        }),
    ))
}
