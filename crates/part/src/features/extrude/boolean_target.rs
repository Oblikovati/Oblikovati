// SPDX-License-Identifier: GPL-2.0-only
//! Planar Extrude Boolean operation and multi-body scope wire resolution (#4356).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::sketch_prism::{
        NamedSolidBodyRef, PrismBoolean, SketchPrismDefinition, collect_named_solid_body_refs,
        parse_target_body_selectors, resolve_named_solid_ref_index,
    },
    features::wire_helpers::{resolve_body_key, wire_err},
};
use base64::{Engine, engine::general_purpose::STANDARD};
use oblikovati_foundation::DomainError;
use serde_json::Value;

pub(super) fn apply_planar_boolean(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    prism: SketchPrismDefinition,
    raw: &Value,
) -> Result<SketchPrismDefinition, DomainError> {
    let is_panel_default = contract_operation(raw).is_none();
    let Some(op) = extrude_operation(raw)? else {
        reject_unused_target_bodies(raw)?;
        return Ok(prism);
    };
    apply_resolved_boolean_scope(doc, eval, prism, raw, op, is_panel_default)
}

fn apply_resolved_boolean_scope(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    prism: SketchPrismDefinition,
    raw: &Value,
    op: PrismBoolean,
    is_panel_default: bool,
) -> Result<SketchPrismDefinition, DomainError> {
    if let Some(target_bodies) = raw.get("targetBodies").filter(|v| !v.is_null()) {
        let keys = resolve_target_bodies_array(doc, eval, raw, target_bodies)?;
        return prism
            .with_boolean_targets(op, keys)
            .map_err(|e| wire_err("extrude boolean", e));
    }
    if has_explicit_body_target(raw) {
        let key = resolve_explicit_body_key(doc, eval, raw)?;
        return prism
            .with_boolean_target(op, key)
            .map_err(|e| wire_err("extrude boolean", e));
    }
    apply_implicit_boolean_scope(doc, eval, prism, op, is_panel_default)
}

fn apply_implicit_boolean_scope(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    prism: SketchPrismDefinition,
    op: PrismBoolean,
    is_panel_default: bool,
) -> Result<SketchPrismDefinition, DomainError> {
    let solids = collect_evaluated_solid_keys(doc, eval)?;
    match solids.as_slice() {
        [] if is_panel_default && op == PrismBoolean::Join => Ok(prism),
        [] => Err(wire_err(
            "extrude boolean",
            format!("got 0 solid bodies; expected at least one active solid body for {op}"),
        )),
        [only] => prism
            .with_boolean_target(op, only.raw_key.clone())
            .map_err(|e| wire_err("extrude boolean", e)),
        _ => prism
            .with_auto_boolean(op)
            .map_err(|e| wire_err("extrude boolean", e)),
    }
}

fn reject_unused_target_bodies(raw: &Value) -> Result<(), DomainError> {
    if let Some(val) = raw.get("targetBodies").filter(|v| !v.is_null()) {
        return Err(wire_err(
            "targetBodies",
            format!("got {val}; only applies to join, cut, or intersect operations"),
        ));
    }
    Ok(())
}

fn resolve_target_bodies_array(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    raw: &Value,
    target_bodies: &Value,
) -> Result<Vec<Vec<u8>>, DomainError> {
    if has_explicit_body_target(raw) {
        return Err(wire_err(
            "targetBodies",
            "cannot combine targetBodies with bodyKey or bodyFeature",
        ));
    }
    let arr = target_bodies.as_array().ok_or_else(|| {
        wire_err(
            "targetBodies",
            format!("got {target_bodies}; expected a non-empty array of body names or keys"),
        )
    })?;
    let selectors = parse_target_body_selectors(arr).map_err(|e| wire_err("targetBodies", e))?;
    let solids = collect_evaluated_solid_keys(doc, eval)?;
    match_selectors_to_keys(&selectors, &solids)
}

fn match_selectors_to_keys(
    selectors: &[String],
    solids: &[NamedSolidBodyRef],
) -> Result<Vec<Vec<u8>>, DomainError> {
    let mut keys = Vec::with_capacity(selectors.len());
    for sel in selectors {
        let key = match_one_selector(sel, solids, "targetBodies")?;
        if keys.contains(&key) {
            return Err(wire_err(
                "targetBodies",
                format!("duplicate target body {sel:?}; expected distinct bodies"),
            ));
        }
        keys.push(key);
    }
    Ok(keys)
}

fn match_one_selector(
    selector: &str,
    solids: &[NamedSolidBodyRef],
    argument: &str,
) -> Result<Vec<u8>, DomainError> {
    if let Ok(decoded) = STANDARD.decode(selector)
        && let Some(found) = solids.iter().find(|body| body.raw_key == decoded)
    {
        return Ok(found.raw_key.clone());
    }
    let idx = resolve_named_solid_ref_index(selector, solids, argument)
        .map_err(|e| wire_err(argument, e))?;
    Ok(solids[idx].raw_key.clone())
}

fn collect_evaluated_solid_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> Result<Vec<NamedSolidBodyRef>, DomainError> {
    let evaluated = eval.evaluate(doc)?;
    collect_named_solid_body_refs(
        evaluated.evaluation(),
        None,
        evaluated.scope(),
        evaluated.document_guid(),
    )
    .map_err(|err| wire_err("extrude boolean", err))
}

/// The operation text; the panel names it `boolean`.
pub(super) fn operation_name(raw: &Value) -> &str {
    let panel = || raw.get("boolean").and_then(Value::as_str);
    contract_operation(raw).or_else(panel).unwrap_or_default()
}

fn contract_operation(raw: &Value) -> Option<&str> {
    let name = raw.get("operation").and_then(Value::as_str)?.trim();
    (!name.is_empty()).then_some(name)
}

/// The Boolean operation of an extrusion; `None` makes a new body.
pub(super) fn extrude_operation(raw: &Value) -> Result<Option<PrismBoolean>, DomainError> {
    parse_boolean_name(operation_name(raw))
}

/// The key of the solid body that has this name or key.
pub(super) fn body_key_named(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    name: &str,
    argument: &str,
) -> Result<Vec<u8>, DomainError> {
    let solids = collect_evaluated_solid_keys(doc, eval)?;
    match_one_selector(name, &solids, argument)
}

fn has_explicit_body_target(raw: &Value) -> bool {
    raw.get("bodyKey").is_some_and(|v| !v.is_null())
        || raw.get("bodyFeature").is_some_and(|v| !v.is_null())
}

fn resolve_explicit_body_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    raw: &Value,
) -> Result<Vec<u8>, DomainError> {
    validate_explicit_body_fields(raw)?;
    resolve_body_key(doc, eval, raw)
}

fn validate_explicit_body_fields(raw: &Value) -> Result<(), DomainError> {
    if let Some(val) = raw
        .get("bodyKey")
        .filter(|v| !v.is_null() && !v.is_string())
    {
        let msg = format!("got {val}; expected base64 string");
        return Err(wire_err("bodyKey", msg));
    }
    if let Some(val) = raw
        .get("bodyFeature")
        .filter(|v| !v.is_null() && v.as_u64().is_none())
    {
        let msg = format!("got {val}; expected non-negative integer feature id");
        return Err(wire_err("bodyFeature", msg));
    }
    Ok(())
}

fn parse_boolean_name(raw: &str) -> Result<Option<PrismBoolean>, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "" | "new" | "newbody" | "new_body" | "newsolid" => Ok(None),
        "join" => Ok(Some(PrismBoolean::Join)),
        "cut" => Ok(Some(PrismBoolean::Cut)),
        "intersect" => Ok(Some(PrismBoolean::Intersect)),
        other => Err(wire_err(
            format!("extrude operation {other:?}"),
            "new, newBody, join, cut, or intersect",
        )),
    }
}
