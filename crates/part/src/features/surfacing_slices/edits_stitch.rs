// SPDX-License-Identifier: GPL-2.0-only
//! Edit scalar extraction and non-destructive `features.edit` callbacks for `Modify.Stitch`.

use super::stitch_options::{is_option, require_one_tolerance, with_options};
use crate::{
    feature::stitch::{StitchDefinition, StitchRecipe},
    features::{
        spec::prelude::*,
        wire_ext::parse_tolerance_mm,
        wire_helpers::dto::{
            evaluate_before_feature, resolve_body_selector, unique_body_source_index,
        },
    },
};

pub(super) fn stitch_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Stitch(s) = def else {
        return Vec::new();
    };
    // The tolerance of the document is no value of the feature.
    if s.options().use_document_tolerance {
        return Vec::new();
    }
    vec![scalar(0, "Tolerance", "cm", s.maximum_tolerance_mm() * 0.1)]
}

fn expect_stitch(current: &PartFeatureDefinition) -> Result<&StitchDefinition, DomainError> {
    let PartFeatureDefinition::Stitch(s) = current else {
        let msg = format!("Stitch, got {:?}", current.kind());
        return Err(wire_err("stitch.edit", msg));
    };
    Ok(s)
}

pub(super) fn stitch_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let s = expect_stitch(current)?;
    let mut recipe = s.recipe();
    let edited_id = crate::feature::FeatureId(req.id);
    let changed = apply_stitch_scalar(&mut recipe, req)?
        | apply_stitch_args(doc, eval, s, edited_id, &mut recipe, req.args.0.as_ref())?;
    if !changed {
        return Err(no_stitch_edit_error(req));
    }
    build_stitch_definition(recipe, edited_id)
}

fn no_stitch_edit_error(req: &EditFeatureArgs) -> DomainError {
    let msg = format!(
        "scalar or args (tolerance, maintainAsSurface, targetBodyKeys), got scalars={:?}, args={:?}",
        req.scalars, req.args.0
    );
    wire_err("stitch.edit", msg)
}

fn build_stitch_definition(
    recipe: StitchRecipe,
    edited_id: crate::feature::FeatureId,
) -> Result<PartFeatureDefinition, DomainError> {
    let updated = StitchDefinition::from_recipe(recipe).map_err(|e| wire_err("stitch.edit", e))?;
    if updated.surface_sources().contains(&edited_id) {
        let msg = format!("non-self surface body, got feature {}", edited_id.0);
        return Err(wire_err("stitch.surfaces", msg));
    }
    Ok(PartFeatureDefinition::Stitch(Box::new(updated)))
}

fn apply_stitch_scalar(
    recipe: &mut StitchRecipe,
    req: &EditFeatureArgs,
) -> Result<bool, DomainError> {
    if !req.scalars.as_deref().is_some_and(|list| !list.is_empty()) {
        return Ok(false);
    }
    let tolerance = first_scalar_f64(req)?;
    require_one_tolerance(recipe.options, &format!("{tolerance} cm"))?;
    recipe.maximum_tolerance_mm = tolerance * 10.0;
    Ok(true)
}

const STITCH_KEYS: [&str; 4] = [
    "tolerance",
    "maintainAsSurface",
    "surfaces",
    "targetBodyKeys",
];

fn validate_stitch_args_obj(val: &Value) -> Result<&serde_json::Map<String, Value>, DomainError> {
    let exp = "non-empty JSON object (tolerance, maintainAsSurface, targetBodyKeys)";
    let obj = val
        .as_object()
        .filter(|m| !m.is_empty())
        .ok_or_else(|| wire_err("stitch.edit", format!("{exp}, got {val}")))?;
    let is_known = |key: &str| STITCH_KEYS.contains(&key) || is_option(key);
    if let Some(bad) = obj.keys().find(|key| !is_known(key)) {
        let msg = format!("{exp}, got unknown key {bad:?}");
        return Err(wire_err("stitch.edit", msg));
    }
    Ok(obj)
}

fn apply_stitch_args(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &StitchDefinition,
    edited_id: crate::feature::FeatureId,
    recipe: &mut StitchRecipe,
    args: Option<&Value>,
) -> Result<bool, DomainError> {
    let Some(val) = args.filter(|v| !v.is_null()) else {
        return Ok(false);
    };
    let obj = validate_stitch_args_obj(val)?;
    apply_tolerance(doc, recipe, val)?;
    apply_stitch_args_obj(doc, eval, current, edited_id, recipe, obj)?;
    Ok(true)
}

/// Change the options and the tolerance. A stitch that stops to use the tolerance of the document
/// gets the usual one when the request has none.
fn apply_tolerance(
    doc: &PartDocument,
    recipe: &mut StitchRecipe,
    args: &Value,
) -> Result<(), DomainError> {
    let before = recipe.options;
    recipe.options = with_options(args, before)?;
    let tolerance = args.get("tolerance").filter(|it| !it.is_null());
    if recipe.options.use_document_tolerance {
        let text = tolerance.map(|it| it.as_str().map_or_else(|| it.to_string(), str::to_owned));
        return require_one_tolerance(recipe.options, &text.unwrap_or_default());
    }
    if let Some(tolerance) = tolerance {
        recipe.maximum_tolerance_mm = parse_stitch_tolerance_arg(doc, tolerance)?;
    } else if before.use_document_tolerance {
        recipe.maximum_tolerance_mm = parse_tolerance_mm(doc, None)?;
    }
    Ok(())
}

fn apply_stitch_args_obj(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &StitchDefinition,
    edited_id: crate::feature::FeatureId,
    recipe: &mut StitchRecipe,
    obj: &serde_json::Map<String, Value>,
) -> Result<(), DomainError> {
    if let Some(f) = obj.get("maintainAsSurface") {
        recipe.maintain_as_surface = parse_stitch_bool(f)?;
    }
    if let Some(raw) = extract_stitch_bodies_arg(obj)? {
        recipe.surfaces = parse_stitch_surfaces(doc, eval, current, edited_id, raw)?;
    }
    Ok(())
}

fn extract_stitch_bodies_arg(
    obj: &serde_json::Map<String, Value>,
) -> Result<Option<&Value>, DomainError> {
    match (obj.get("targetBodyKeys"), obj.get("surfaces")) {
        (Some(keys), Some(surfaces)) => Err(wire_err(
            "stitch.edit",
            format!("targetBodyKeys or surfaces, got both {keys} and {surfaces}"),
        )),
        (keys, surfaces) => Ok(keys.or(surfaces)),
    }
}

fn parse_stitch_bool(val: &Value) -> Result<bool, DomainError> {
    val.as_bool()
        .ok_or_else(|| wire_err("stitch.maintainAsSurface", format!("boolean, got {val}")))
}

fn has_multiple_outputs(
    evaluated: &crate::eval::EvaluatedPart,
    current: &StitchDefinition,
    id: u64,
) -> bool {
    let live = evaluated
        .evaluation()
        .ordered_body_slots()
        .filter(|((fid, _), _)| fid.0 == id)
        .count();
    let prior = current
        .surface_sources()
        .iter()
        .filter(|s| s.0 == id)
        .count();
    live > 1 || prior > 1
}

fn parse_body_selector_id(raw: &str) -> Option<u64> {
    raw.trim()
        .strip_prefix("body:")
        .and_then(|s| s.parse::<u64>().ok())
}

fn validate_stitch_body_selector(
    evaluated: &crate::eval::EvaluatedPart,
    current: &StitchDefinition,
    edited_id: crate::feature::FeatureId,
    raw: &str,
) -> Result<(), DomainError> {
    let Some(id) = parse_body_selector_id(raw) else {
        return Ok(());
    };
    if id == edited_id.0 {
        let msg = format!("non-self surface body, got {raw:?}");
        return Err(wire_err("stitch.surfaces", msg));
    }
    if has_multiple_outputs(evaluated, current, id) {
        let msg = format!("distinct hex keys for multi-output producer, got {raw:?}");
        return Err(wire_err("stitch.surfaces", msg));
    }
    Ok(())
}

fn parse_stitch_surface_item(
    evaluated: &crate::eval::EvaluatedPart,
    current: &StitchDefinition,
    edited_id: crate::feature::FeatureId,
    item: &Value,
) -> Result<Vec<u8>, DomainError> {
    let msg = format!("string selector/key, got {item}");
    let s = item
        .as_str()
        .ok_or_else(|| wire_err("stitch.surfaces", msg))?;
    validate_stitch_body_selector(evaluated, current, edited_id, s)?;
    resolve_body_selector(evaluated, s, "surfaces").or_else(|err| {
        unique_body_source_index(current.surface_sources(), s)
            .and_then(|i| current.surfaces().get(i).cloned())
            .ok_or(err)
    })
}

fn parse_stitch_surfaces(
    doc: &PartDocument,
    eval: &mut PartEvaluationService,
    current: &StitchDefinition,
    edited_id: crate::feature::FeatureId,
    raw: &Value,
) -> Result<Vec<Vec<u8>>, DomainError> {
    let msg = format!("array of selectors/keys, got {raw}");
    let arr = raw
        .as_array()
        .ok_or_else(|| wire_err("stitch.surfaces", msg))?;
    let evaluated = evaluate_before_feature(doc, eval, edited_id, "stitch.edit")?;
    arr.iter()
        .map(|item| parse_stitch_surface_item(&evaluated, current, edited_id, item))
        .collect()
}

fn parse_stitch_tolerance_arg(doc: &PartDocument, val: &Value) -> Result<f64, DomainError> {
    if let Some(raw) = val.as_str() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(wire_err(
                "stitch.tolerance",
                "non-empty tolerance, got \"\"",
            ));
        }
        return parse_tolerance_mm(doc, Some(trimmed));
    }
    if let Some(n) = val.as_f64().filter(|v| v.is_finite() && *v > 0.0) {
        return Ok(n);
    }
    let msg = format!("positive tolerance string or number, got {val}");
    Err(wire_err("stitch.tolerance", msg))
}
