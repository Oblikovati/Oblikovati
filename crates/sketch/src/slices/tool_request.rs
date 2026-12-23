// SPDX-License-Identifier: GPL-2.0-only
//! The 2D sketch tools that a contract method already does: the tool sends the same request as an
//! API client, so there is one implementation of each.

use super::{
    SketchToolKind,
    tool_fields::TEXT_STYLES,
    tool_frame::frame_request,
    tool_recipe::{SketchToolRecipe, ToolEntity, ToolPoint},
};
use oblikovati_api::types::SKETCH_TEXT_FIELD_PLACEHOLDER;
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
    use SketchToolKind as K;
    matches!(
        kind,
        K::Text
            | K::EquationCurve
            | K::BridgeCurve
            | K::Offset
            | K::Move
            | K::Copy
            | K::Mirror
            | K::RectangularPattern
            | K::CircularPattern
            | K::AutoDimension
            | K::ProjectGeometry
            | K::CreateBlock
            | K::PlaceBlock
            | K::ExplodeBlock
            | K::RegionProperties
            | K::EditCoordinateSystem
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
        K::Offset => {
            let distance = format!("{} cm", recipe.value("primary", sheet)?);
            Ok((
                METHOD_SKETCH_OFFSET,
                json!({"entities": ids, "distance": distance}),
            ))
        }
        K::Move | K::Copy => {
            let (from, to) = (point(recipe, points, 0)?, point(recipe, points, 1)?);
            let vector = [to[0] - from[0], to[1] - from[1]];
            let op = if recipe.kind == K::Move {
                "move"
            } else {
                "copy"
            };
            transform(json!({"op": op, "entities": ids, "vector": vector}))
        }
        K::Mirror => mirror(recipe, &ids),
        K::RegionProperties => {
            let profile = recipe.count("profile", 0..=i64::MAX)?;
            Ok((
                METHOD_SKETCH_REGION_PROPERTIES,
                json!({"profileIndex": profile}),
            ))
        }
        K::EditCoordinateSystem => frame_request(recipe, sheet),
        _ => pattern_or_block(recipe, points, &ids, sheet),
    }
}

fn pattern_or_block(
    recipe: &SketchToolRecipe,
    points: &[ToolPoint],
    ids: &[u64],
    sheet: &ParameterSheet,
) -> Result<ToolRequest, DomainError> {
    use SketchToolKind as K;
    let name = recipe.text("text");
    match recipe.kind {
        K::RectangularPattern => rectangular_pattern(recipe, ids, sheet),
        K::CircularPattern => {
            let angle = format!("{} rad", recipe.value("primary", sheet)?);
            let (count, center) = (recipe.count("sides", 2..=1000)?, point(recipe, points, 0)?);
            Ok((
                METHOD_SKETCH_ADD_PATTERN,
                json!({"kind": "circular", "entities": ids, "count": count, "angle": angle, "center": center}),
            ))
        }
        K::AutoDimension => Ok((METHOD_SKETCH_AUTO_DIMENSION, json!({}))),
        K::CreateBlock => Ok((
            METHOD_SKETCH_BLOCK_DEFINITION_CREATE,
            json!({"name": name, "entityRefs": ids}),
        )),
        K::PlaceBlock => Ok((
            METHOD_SKETCH_ADD_BLOCK_INSTANCE,
            json!({"definition": name, "position": point(recipe, points, 0)?}),
        )),
        K::ExplodeBlock => {
            let instance = ids
                .first()
                .ok_or_else(|| recipe.refused("one selected block instance"))?;
            Ok((
                METHOD_SKETCH_EXPLODE_BLOCK_INSTANCE,
                json!({"instanceId": instance}),
            ))
        }
        other => Err(recipe.refused(&format!("a tool with a contract method, got {other:?}"))),
    }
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
    let (content, linked) = linked_text(content, sheet);
    let runs = style_runs(recipe.text("text_style"), &content);
    Ok((
        METHOD_SKETCH_ADD_TEXT,
        json!({
            "anchor": anchor, "text": content, "height": height,
            "formattingRuns": runs, "linkedFields": linked
        }),
    ))
}

/// One run for all characters, or no run for plain text.
fn style_runs(style: &str, content: &str) -> Value {
    if style == TEXT_STYLES[0] {
        return json!([]);
    }
    json!([{
        "start": 0, "end": content.chars().count(),
        "bold": style.contains("Bold"), "italic": style.contains("Italic"),
        "underline": style == "Underline", "strikeThrough": style == "Strikethrough"
    }])
}

/// Link each `<name>` that names a parameter; the other characters stay as the user typed them.
fn linked_text(raw: &str, sheet: &ParameterSheet) -> (String, Vec<Value>) {
    let (mut content, mut linked) = (String::new(), Vec::new());
    let mut rest = raw;
    while let Some((before, after)) = rest.split_once('<') {
        content.push_str(before);
        let name = after
            .split_once('>')
            .map(|(name, tail)| (name.trim(), tail));
        let Some((name, tail)) = name.filter(|(name, _)| sheet.find(name).is_some()) else {
            content.push('<');
            rest = after;
            continue;
        };
        let at = content.chars().count();
        linked.push(json!({"at": at, "kind": "modelParameter", "parameter": name}));
        content.push_str(SKETCH_TEXT_FIELD_PLACEHOLDER);
        rest = tail;
    }
    content.push_str(rest);
    (content, linked)
}

fn equation_curve(
    recipe: &SketchToolRecipe,
    sheet: &ParameterSheet,
) -> Result<ToolRequest, DomainError> {
    let raw = recipe.text("text");
    let (x, y) = raw
        .split_once(';')
        .ok_or_else(|| recipe.refused(&format!("two equations \"x(t); y(t)\", got {raw:?}")))?;
    Ok((
        METHOD_SKETCH_ADD_ENTITY,
        json!({
            "kind": "equationCurve",
            "variant": "parametric",
            "xExpr": x.trim(),
            "yExpr": y.trim(),
            "t0": recipe.value("primary", sheet)?,
            "t1": recipe.value("secondary", sheet)?,
            "construction": recipe.construction,
        }),
    ))
}

/// The picked positions select the ends of the curves that the bridge connects.
fn bridge_curve(
    recipe: &SketchToolRecipe,
    entities: &[ToolEntity],
) -> Result<ToolRequest, DomainError> {
    let [a, b] = entities else {
        let expected = format!("two selected curves, got {}", entities.len());
        return Err(recipe.refused(&expected));
    };
    let (Some(near_a), Some(near_b)) = (a.at, b.at) else {
        return Err(recipe.refused("the picked position on each curve"));
    };
    Ok((
        METHOD_SKETCH_ADD_ENTITY,
        json!({
            "kind": "bridgeCurve",
            "entityRefs": [a.id.0, b.id.0],
            "points": [near_a, near_b],
            "construction": recipe.construction,
        }),
    ))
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
