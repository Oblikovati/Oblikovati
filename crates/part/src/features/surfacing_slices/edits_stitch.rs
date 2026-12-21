// SPDX-License-Identifier: GPL-2.0-only
//! Edit scalar extraction and non-destructive `features.edit` callbacks for `Modify.Stitch`.

use crate::{
    feature::stitch::{StitchDefinition, StitchRecipe},
    features::{spec::prelude::*, wire_helpers::dto::resolve_body_selector},
};

pub(super) fn stitch_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Stitch(s) = def else {
        return Vec::new();
    };
    vec![scalar(0, "Tolerance", "cm", s.maximum_tolerance_mm() * 0.1)]
}

pub(super) fn stitch_edit(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Stitch(s) = current else {
        let msg = format!("Stitch, got {:?}", current.kind());
        return Err(wire_err("stitch.edit", msg));
    };
    let mut recipe = s.recipe();
    let changed = apply_stitch_scalar(&mut recipe, req)?
        | apply_stitch_args(doc, eval, s, &mut recipe, req.args.0.as_ref())?;
    if !changed {
        let msg = "scalar or args (tolerance, maintainAsSurface, surfaces)";
        return Err(wire_err("stitch.edit", msg));
    }
    let updated = StitchDefinition::from_recipe(recipe).map_err(|e| wire_err("stitch.edit", e))?;
    Ok(PartFeatureDefinition::Stitch(Box::new(updated)))
}

fn apply_stitch_scalar(
    recipe: &mut StitchRecipe,
    req: &EditFeatureArgs,
) -> Result<bool, DomainError> {
    if !req.scalars.as_deref().is_some_and(|list| !list.is_empty()) {
        return Ok(false);
    }
    recipe.maximum_tolerance_mm = first_scalar_f64(req)? * 10.0;
    Ok(true)
}

fn validate_stitch_args_obj(val: &Value) -> Result<&serde_json::Map<String, Value>, DomainError> {
    let exp = "non-empty JSON object (tolerance, maintainAsSurface, surfaces)";
    let obj = val
        .as_object()
        .filter(|m| !m.is_empty())
        .ok_or_else(|| wire_err("stitch.edit", format!("{exp}, got {val}")))?;
    if let Some(bad) = obj
        .keys()
        .find(|k| !matches!(k.as_str(), "tolerance" | "maintainAsSurface" | "surfaces"))
    {
        let msg = format!("{exp}, got unknown key {bad:?}");
        return Err(wire_err("stitch.edit", msg));
    }
    Ok(obj)
}

fn apply_stitch_args(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &StitchDefinition,
    recipe: &mut StitchRecipe,
    args: Option<&Value>,
) -> Result<bool, DomainError> {
    let Some(val) = args.filter(|v| !v.is_null()) else {
        return Ok(false);
    };
    apply_stitch_args_obj(doc, eval, current, recipe, validate_stitch_args_obj(val)?)?;
    Ok(true)
}

fn apply_stitch_args_obj(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &StitchDefinition,
    recipe: &mut StitchRecipe,
    obj: &serde_json::Map<String, Value>,
) -> Result<(), DomainError> {
    if let Some(tol) = obj.get("tolerance") {
        recipe.maximum_tolerance_mm = parse_stitch_tolerance_arg(tol)?;
    }
    if let Some(f) = obj.get("maintainAsSurface") {
        recipe.maintain_as_surface = parse_stitch_bool(f)?;
    }
    if let Some(raw) = obj.get("surfaces") {
        recipe.surfaces = parse_stitch_surfaces(doc, eval, current, raw)?;
    }
    Ok(())
}

fn parse_stitch_bool(val: &Value) -> Result<bool, DomainError> {
    val.as_bool()
        .ok_or_else(|| wire_err("stitch.maintainAsSurface", format!("boolean, got {val}")))
}

fn existing_stitch_surface(current: &StitchDefinition, raw: &str) -> Option<Vec<u8>> {
    let id = raw
        .trim()
        .strip_prefix("body:")
        .and_then(|s| s.parse::<u64>().ok())?;
    current
        .surface_sources()
        .iter()
        .zip(current.surfaces())
        .find(|(src, _)| src.0 == id)
        .map(|(_, key)| key.clone())
}

fn parse_stitch_surface_item(
    evaluated: &crate::eval::EvaluatedPart,
    current: &StitchDefinition,
    item: &Value,
) -> Result<Vec<u8>, DomainError> {
    let msg = format!("string selector/key, got {item}");
    let s = item
        .as_str()
        .ok_or_else(|| wire_err("stitch.surfaces", msg))?;
    resolve_body_selector(evaluated, s, "surfaces")
        .or_else(|err| existing_stitch_surface(current, s).ok_or(err))
}

fn parse_stitch_surfaces(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &StitchDefinition,
    raw: &Value,
) -> Result<Vec<Vec<u8>>, DomainError> {
    let msg = format!("array of selectors/keys, got {raw}");
    let arr = raw
        .as_array()
        .ok_or_else(|| wire_err("stitch.surfaces", msg))?;
    let evaluated = eval.evaluate(doc)?;
    arr.iter()
        .map(|item| parse_stitch_surface_item(&evaluated, current, item))
        .collect()
}

fn parse_stitch_tolerance_arg(val: &Value) -> Result<f64, DomainError> {
    if let Some(raw) = val.as_str() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(wire_err(
                "stitch.tolerance",
                "non-empty tolerance, got \"\"",
            ));
        }
        return crate::features::wire_ext::parse_tolerance_mm(Some(trimmed));
    }
    if let Some(n) = val.as_f64().filter(|v| v.is_finite() && *v > 0.0) {
        return Ok(n);
    }
    let msg = format!("positive tolerance string or number, got {val}");
    Err(wire_err("stitch.tolerance", msg))
}
