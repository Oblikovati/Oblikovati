// SPDX-License-Identifier: GPL-2.0-only
//! Edit scalar extraction and non-destructive `features.edit` callbacks for modify and refine
//! surfacing slices (`SurfaceFillet`, `Trim`, `Extend`, `AlignSurface`, `RebuildSurface`,
//! `FairSurface`).

use super::edits::{parse_bounded_int, rebuild_surfacing};
use crate::{
    feature::{
        extend_surface::{ExtendSurfaceDefinition, ExtendSurfaceExtent},
        stitch::StitchDefinition,
        surface_trim::{SurfaceTrimDefinition, SurfaceTrimSide},
        surfacing_feature::SurfacingOperation,
    },
    features::spec::prelude::*,
    surfacing::{align_rebuild::AlignSurfaceOptions, trim_extend::TrimKeepRegion},
};

pub(super) fn fillet_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::SurfaceFillet { spec } = s.operation() else {
        return Vec::new();
    };
    vec![scalar(0, "Radius", "cm", spec.radius)]
}

pub(super) fn fillet_edit(
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = first_scalar_f64(req)?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("surfaceFillet.edit", "SurfaceFillet definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::SurfaceFillet { spec } = &mut op {
        spec.radius = val;
    }
    rebuild_surfacing(s, op, "surfaceFillet.edit")
}

pub(super) fn trim_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    match def {
        PartFeatureDefinition::Surfacing(s) => surfacing_trim_scalars(s.operation()),
        PartFeatureDefinition::SurfaceTrim(t) => {
            let code = match t.recipe().remove_side {
                SurfaceTrimSide::Positive => 0.0,
                SurfaceTrimSide::Negative => 1.0,
            };
            vec![scalar(0, "Remove Side", "ul", code)]
        }
        _ => Vec::new(),
    }
}

fn surfacing_trim_scalars(op: &SurfacingOperation) -> Vec<FeatureScalar> {
    let SurfacingOperation::TrimSurface { keep, .. } = op else {
        return Vec::new();
    };
    vec![scalar(0, "Trim Mode", "ul", trim_keep_to_scalar(*keep))]
}

const fn trim_keep_to_scalar(keep: TrimKeepRegion) -> f64 {
    match keep {
        TrimKeepRegion::KeepInside => 0.0,
        TrimKeepRegion::KeepOutside => 1.0,
        TrimKeepRegion::Divide => 2.0,
    }
}

pub(super) fn trim_edit(
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    match current {
        PartFeatureDefinition::Surfacing(s) => edit_trim_surfacing(s, parse_trim_keep_edit(req)?),
        PartFeatureDefinition::SurfaceTrim(t) => edit_native_trim(t, parse_trim_side_edit(req)?),
        _ => Err(wire_err("trim.edit", "Trim definition")),
    }
}

fn parse_trim_keep_edit(req: &EditFeatureArgs) -> Result<TrimKeepRegion, DomainError> {
    if let Some(raw) = req
        .args
        .0
        .as_ref()
        .and_then(|v| v.get("trimMode"))
        .and_then(Value::as_str)
    {
        return parse_trim_keep_token(raw);
    }
    let raw = req
        .scalars
        .as_deref()
        .and_then(|s| s.first())
        .map(|s| s.value.trim())
        .ok_or_else(|| wire_err("trim.trimMode", "trimMode string or scalar in 0..=2"))?;
    parse_trim_keep_token(raw)
}

fn parse_trim_keep_token(raw: &str) -> Result<TrimKeepRegion, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "keepinside" | "inside" => Ok(TrimKeepRegion::KeepInside),
        "keepoutside" | "outside" => Ok(TrimKeepRegion::KeepOutside),
        "divide" | "both" => Ok(TrimKeepRegion::Divide),
        token => parse_trim_keep_index(token),
    }
}

fn parse_trim_keep_index(token: &str) -> Result<TrimKeepRegion, DomainError> {
    let val = token.parse::<f64>().map_err(|_| {
        wire_err(
            "trim.trimMode",
            format!("keepInside|keepOutside|divide (or 0..=2), got {token:?}"),
        )
    })?;
    match parse_bounded_int(val, 0, 2, "trim.trimMode")? {
        0 => Ok(TrimKeepRegion::KeepInside),
        1 => Ok(TrimKeepRegion::KeepOutside),
        2 => Ok(TrimKeepRegion::Divide),
        other => Err(wire_err("trim.trimMode", format!("0..=2, got {other}"))),
    }
}

fn parse_trim_side_edit(req: &EditFeatureArgs) -> Result<SurfaceTrimSide, DomainError> {
    if let Some(raw) = req
        .args
        .0
        .as_ref()
        .and_then(|v| v.get("trimMode"))
        .and_then(Value::as_str)
    {
        return parse_trim_side_token(raw);
    }
    let raw = req
        .scalars
        .as_deref()
        .and_then(|s| s.first())
        .map(|s| s.value.trim())
        .ok_or_else(|| wire_err("trim.removeSide", "positive|negative or 0|1"))?;
    parse_trim_side_token(raw)
}

fn parse_trim_side_token(raw: &str) -> Result<SurfaceTrimSide, DomainError> {
    match raw.trim().to_ascii_lowercase().as_str() {
        "positive" | "keepinside" | "inside" => Ok(SurfaceTrimSide::Positive),
        "negative" | "keepoutside" | "outside" => Ok(SurfaceTrimSide::Negative),
        token => parse_trim_side_index(token),
    }
}

fn parse_trim_side_index(token: &str) -> Result<SurfaceTrimSide, DomainError> {
    let val = token.parse::<f64>().map_err(|_| {
        wire_err(
            "trim.removeSide",
            format!("positive|negative or 0|1, got {token:?}"),
        )
    })?;
    match parse_bounded_int(val, 0, 1, "trim.removeSide")? {
        0 => Ok(SurfaceTrimSide::Positive),
        1 => Ok(SurfaceTrimSide::Negative),
        other => Err(wire_err("trim.removeSide", format!("0|1, got {other}"))),
    }
}

fn edit_trim_surfacing(
    s: &crate::feature::surfacing_feature::SurfacingFeatureDefinition,
    new_keep: TrimKeepRegion,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut op = s.operation().clone();
    if let SurfacingOperation::TrimSurface { keep, .. } = &mut op {
        *keep = new_keep;
    }
    rebuild_surfacing(s, op, "trim.edit")
}

fn edit_native_trim(
    t: &SurfaceTrimDefinition,
    side: SurfaceTrimSide,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut recipe = t.recipe();
    recipe.remove_side = side;
    let def = SurfaceTrimDefinition::from_recipe(recipe).map_err(|e| wire_err("trim.edit", e))?;
    Ok(PartFeatureDefinition::SurfaceTrim(Box::new(def)))
}

pub(super) fn extend_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    match def {
        PartFeatureDefinition::Surfacing(s) => match s.operation() {
            SurfacingOperation::ExtendSurface { distance, .. } => {
                vec![scalar(0, "Distance", "cm", distance.unwrap_or(1.0))]
            }
            _ => Vec::new(),
        },
        PartFeatureDefinition::ExtendSurface(e) => {
            let d = e.recipe().extent.distance_cm().unwrap_or(1.0);
            vec![scalar(0, "Distance", "cm", d)]
        }
        _ => Vec::new(),
    }
}

pub(super) fn extend_edit(
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = first_scalar_f64(req)?;
    match current {
        PartFeatureDefinition::Surfacing(s) => edit_extend_surfacing(s, val),
        PartFeatureDefinition::ExtendSurface(e) => edit_native_extend(e, val),
        _ => Err(wire_err("extend.edit", "Extend definition")),
    }
}

fn edit_extend_surfacing(
    s: &crate::feature::surfacing_feature::SurfacingFeatureDefinition,
    val: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut op = s.operation().clone();
    if let SurfacingOperation::ExtendSurface {
        distance, percent, ..
    } = &mut op
    {
        (*distance, *percent) = (Some(val), None);
    }
    rebuild_surfacing(s, op, "extend.edit")
}

fn edit_native_extend(
    e: &ExtendSurfaceDefinition,
    val: f64,
) -> Result<PartFeatureDefinition, DomainError> {
    let mut recipe = e.recipe();
    recipe.extent = ExtendSurfaceExtent::Distance(val);
    let def =
        ExtendSurfaceDefinition::from_recipe(recipe).map_err(|err| wire_err("extend.edit", err))?;
    Ok(PartFeatureDefinition::ExtendSurface(Box::new(def)))
}

pub(super) fn align_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::AlignSurface { options, .. } = s.operation() else {
        return Vec::new();
    };
    let scale = options.map_or(1.0, |o| o.tangent_scale);
    vec![scalar(0, "Tangent Scale", "ul", scale)]
}

pub(super) fn align_edit(
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = first_scalar_f64(req)?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("alignSurface.edit", "AlignSurface definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::AlignSurface { options, .. } = &mut op {
        let opts = options.get_or_insert_with(AlignSurfaceOptions::default);
        opts.tangent_scale = val;
    }
    rebuild_surfacing(s, op, "alignSurface.edit")
}

pub(super) fn rebuild_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::RebuildSurface { u_spans, .. } = s.operation() else {
        return Vec::new();
    };
    vec![scalar(0, "Spans U", "ul", *u_spans as f64)]
}

pub(super) fn rebuild_edit(
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let spans = parse_positive_spans(first_scalar_f64(req)?)?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("rebuildSurface.edit", "RebuildSurface definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::RebuildSurface { u_spans, .. } = &mut op {
        *u_spans = spans;
    }
    rebuild_surfacing(s, op, "rebuildSurface.edit")
}

fn parse_positive_spans(raw: f64) -> Result<usize, DomainError> {
    if !raw.is_finite() || raw < 1.0 || (raw - raw.round()).abs() > crate::tolerances::DIRECTION_TOL
    {
        return Err(wire_err(
            "rebuildSurface.spans",
            format!("positive integer >= 1, got {raw}"),
        ));
    }
    Ok(raw.round() as usize)
}

pub(super) fn fair_scalars(def: &PartFeatureDefinition, _: &ParameterSheet) -> Vec<FeatureScalar> {
    let PartFeatureDefinition::Surfacing(s) = def else {
        return Vec::new();
    };
    let SurfacingOperation::FairSurface {
        smoothing_factor, ..
    } = s.operation()
    else {
        return Vec::new();
    };
    vec![scalar(0, "Smoothing Factor", "ul", *smoothing_factor)]
}

pub(super) fn fair_edit(
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let val = first_scalar_f64(req)?;
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("fairSurface.edit", "FairSurface definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::FairSurface {
        smoothing_factor, ..
    } = &mut op
    {
        *smoothing_factor = val;
    }
    rebuild_surfacing(s, op, "fairSurface.edit")
}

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
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Stitch(s) = current else {
        let msg = format!("Stitch, got {:?}", current.kind());
        return Err(wire_err("stitch.edit", msg));
    };
    let mut recipe = s.recipe();
    let changed = apply_stitch_scalar(&mut recipe, req)?
        | apply_stitch_args(&mut recipe, req.args.0.as_ref())?;
    if !changed {
        let msg = "scalar or args (tolerance, maintainAsSurface, surfaces)";
        return Err(wire_err("stitch.edit", msg));
    }
    let updated = StitchDefinition::from_recipe(recipe).map_err(|e| wire_err("stitch.edit", e))?;
    Ok(PartFeatureDefinition::Stitch(Box::new(updated)))
}

fn apply_stitch_scalar(
    recipe: &mut crate::feature::stitch::StitchRecipe,
    req: &EditFeatureArgs,
) -> Result<bool, DomainError> {
    if !req.scalars.as_deref().is_some_and(|list| !list.is_empty()) {
        return Ok(false);
    }
    recipe.maximum_tolerance_mm = first_scalar_f64(req)? * 10.0;
    Ok(true)
}

fn validate_stitch_args_obj(val: &Value) -> Result<&serde_json::Map<String, Value>, DomainError> {
    let expected = "non-empty JSON object (tolerance, maintainAsSurface, surfaces)";
    let obj = val
        .as_object()
        .filter(|m| !m.is_empty())
        .ok_or_else(|| wire_err("stitch.edit", format!("{expected}, got {val}")))?;
    if let Some(bad) = obj
        .keys()
        .find(|k| !matches!(k.as_str(), "tolerance" | "maintainAsSurface" | "surfaces"))
    {
        return Err(wire_err(
            "stitch.edit",
            format!("{expected}, got unknown key {bad:?}"),
        ));
    }
    Ok(obj)
}

fn apply_stitch_args(
    recipe: &mut crate::feature::stitch::StitchRecipe,
    args: Option<&Value>,
) -> Result<bool, DomainError> {
    let Some(val) = args.filter(|v| !v.is_null()) else {
        return Ok(false);
    };
    let obj = validate_stitch_args_obj(val)?;
    if let Some(tol) = obj.get("tolerance") {
        recipe.maximum_tolerance_mm = parse_stitch_tolerance_arg(tol)?;
    }
    if let Some(flag) = obj.get("maintainAsSurface") {
        let err = || wire_err("stitch.maintainAsSurface", format!("boolean, got {flag}"));
        recipe.maintain_as_surface = flag.as_bool().ok_or_else(err)?;
    }
    if let Some(list) = obj.get("surfaces") {
        recipe.surfaces = parse_stitch_surfaces_arg(list)?;
    }
    Ok(true)
}

fn parse_stitch_tolerance_arg(val: &Value) -> Result<f64, DomainError> {
    if let Some(raw) = val.as_str() {
        let trimmed = raw.trim();
        if trimmed.is_empty() {
            return Err(wire_err(
                "stitch.tolerance",
                "non-empty tolerance string, got \"\"",
            ));
        }
        return crate::features::wire_ext::parse_tolerance_mm(Some(trimmed));
    }
    if let Some(n) = val.as_f64().filter(|v| v.is_finite() && *v > 0.0) {
        return Ok(n);
    }
    Err(wire_err(
        "stitch.tolerance",
        format!("positive tolerance string or number, got {val}"),
    ))
}

fn parse_stitch_surfaces_arg(val: &Value) -> Result<Vec<Vec<u8>>, DomainError> {
    let arr = val
        .as_array()
        .ok_or_else(|| wire_err("stitch.surfaces", format!("array of hex keys, got {val}")))?;
    arr.iter()
        .map(|item| {
            let s = item.as_str().ok_or_else(|| {
                wire_err("stitch.surfaces", format!("hex key string, got {item}"))
            })?;
            crate::features::wire_helpers::decode_hex_bytes("stitch.surfaces", s)
        })
        .collect()
}
