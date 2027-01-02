// SPDX-License-Identifier: GPL-2.0-only
//! Edit scalar extraction and non-destructive `features.edit` callbacks for modify and refine
//! surfacing slices (`SurfaceFillet`, `Trim`, `Extend`, `AlignSurface`, `RebuildSurface`,
//! `FairSurface`).

use super::edits::{parse_bounded_int, rebuild_surfacing};
pub(super) use super::edits_stitch::{stitch_edit, stitch_scalars};
use super::trim_edits::{changes_regions, edit_regions, refuse_mode_with_pins};
use crate::{
    feature::{
        extend_surface::{ExtendSurfaceDefinition, ExtendSurfaceExtent},
        surface_trim::{SurfaceTrimDefinition, SurfaceTrimSide},
        surfacing_feature::SurfacingOperation,
    },
    features::{
        spec::prelude::*,
        wire_helpers::dto::{json_selector_str, resolve_body_selector},
    },
    surfacing::{
        align_rebuild::AlignSurfaceOptions,
        fillets_blends::{FilletRadiusLaw, FilletSize, SurfaceFilletSpec},
        trim_extend::TrimKeepRegion,
    },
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
    match &spec.radius_law {
        Some(FilletRadiusLaw::MultiStation(stations)) => station_scalars(stations),
        _ => vec![scalar(0, size_name(spec.size), "cm", spec.radius)],
    }
}

fn station_scalars(stations: &[(f64, f64)]) -> Vec<FeatureScalar> {
    let numbered = (0..).zip(stations);
    numbered
        .map(|(index, (position, radius))| {
            scalar(index, &format!("Radius at {position}"), "cm", *radius)
        })
        .collect()
}

fn size_name(size: FilletSize) -> &'static str {
    match size {
        FilletSize::Radius => "Radius",
        FilletSize::ChordalDistance => "Chordal Length",
        FilletSize::TangentLength => "Tangent Length",
        FilletSize::ContactWidth => "Contact Width",
    }
}

pub(super) fn fillet_edit(
    _: &mut PartDocument,
    _: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let PartFeatureDefinition::Surfacing(s) = current else {
        return Err(wire_err("surfaceFillet.edit", "SurfaceFillet definition"));
    };
    let mut op = s.operation().clone();
    if let SurfacingOperation::SurfaceFillet { spec } = &mut op {
        edit_fillet_sizes(spec, req)?;
    }
    rebuild_surfacing(s, op, "surfaceFillet.edit")
}

/// A fillet with stations has one scalar for each station.
fn edit_fillet_sizes(
    spec: &mut SurfaceFilletSpec,
    req: &EditFeatureArgs,
) -> Result<(), DomainError> {
    let Some(law) = &mut spec.radius_law else {
        spec.radius = first_scalar_f64(req)?;
        return Ok(());
    };
    for scalar in req.scalars.as_deref().unwrap_or_default() {
        let station = usize::try_from(scalar.index).ok();
        let radius = station.and_then(|index| law.station_radius_mut(index));
        let (Some(radius), Some(value)) = (radius, scalar_f64_at(req, scalar.index)) else {
            let given = format!("surfaceFillet scalar {} = {:?}", scalar.index, scalar.value);
            return Err(wire_err(given, "a radius for the number of a station"));
        };
        *radius = value;
    }
    spec.radius = law.eval(0.0);
    Ok(())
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
    let SurfacingOperation::TrimSurface { keep, regions, .. } = op else {
        return Vec::new();
    };
    if !regions.pins.is_empty() {
        return Vec::new();
    }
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
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    current: &PartFeatureDefinition,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let args = req.args.0.as_ref();
    if matches!(current, PartFeatureDefinition::Surfacing(_)) && changes_regions(args) {
        return edit_regions(doc, eval, req);
    }
    let args = validate_trim_args(args)?;
    match current {
        PartFeatureDefinition::Surfacing(s) => edit_trim_surfacing(s, args, req),
        PartFeatureDefinition::SurfaceTrim(t) => edit_native_trim(doc, eval, t, args, req),
        other => {
            let msg = format!("Trim definition, got {:?}", other.kind());
            Err(wire_err("trim.edit", msg))
        }
    }
}

fn validate_trim_args(raw: Option<&Value>) -> Result<Option<&Value>, DomainError> {
    let Some(val) = raw.filter(|v| !v.is_null()) else {
        return Ok(None);
    };
    let expected = "JSON object (trimMode, target)";
    let obj = val
        .as_object()
        .ok_or_else(|| wire_err("trim.edit", format!("{expected}, got {val}")))?;
    if let Some(bad) = obj
        .keys()
        .find(|k| !matches!(k.as_str(), "trimMode" | "target"))
    {
        return Err(wire_err(
            "trim.edit",
            format!("{expected}, got unknown key {bad:?}"),
        ));
    }
    Ok(Some(val))
}

fn extract_opt_trim_mode<'a>(
    args: Option<&'a Value>,
    req: &'a EditFeatureArgs,
    field: &str,
    expected: &str,
) -> Result<Option<&'a str>, DomainError> {
    if let Some(val) = args
        .and_then(|v| v.get("trimMode"))
        .filter(|v| !v.is_null())
    {
        let err = || wire_err(field, format!("string trimMode ({expected}), got {val}"));
        return val.as_str().map(Some).ok_or_else(err);
    }
    let first = req.scalars.as_deref().and_then(|s| s.first());
    Ok(first.map(|s| s.value.trim()))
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

fn opt_trim_target(args: Option<&Value>) -> Result<Option<&str>, DomainError> {
    args.and_then(|v| json_selector_str(v, "target").transpose())
        .transpose()
}

fn edit_trim_surfacing(
    s: &crate::feature::surfacing_feature::SurfacingFeatureDefinition,
    args: Option<&Value>,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    if let Some(sel) = opt_trim_target(args)? {
        let msg = format!("target edit requires native SurfaceTrim, got {sel:?}");
        return Err(wire_err("trim.target", msg));
    }
    let exp = "keepInside|keepOutside|divide or 0..=2";
    let raw = extract_opt_trim_mode(args, req, "trim.trimMode", exp)?
        .ok_or_else(|| wire_err("trim.trimMode", exp))?;
    let mut op = s.operation().clone();
    if let SurfacingOperation::TrimSurface { keep, regions, .. } = &mut op {
        refuse_mode_with_pins(regions)?;
        *keep = parse_trim_keep_token(raw)?;
    }
    rebuild_surfacing(s, op, "trim.edit")
}

fn apply_native_trim_patch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    recipe: &mut crate::feature::surface_trim::SurfaceTrimRecipe,
    target: Option<&str>,
    mode: Option<&str>,
) -> Result<(), DomainError> {
    if let Some(sel) = target {
        recipe.target_body = resolve_body_selector(&eval.evaluate(doc)?, sel, "target")?;
    }
    if let Some(raw) = mode {
        recipe.remove_side = parse_trim_side_token(raw)?;
    }
    Ok(())
}

fn edit_native_trim(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    t: &SurfaceTrimDefinition,
    args: Option<&Value>,
    req: &EditFeatureArgs,
) -> Result<PartFeatureDefinition, DomainError> {
    let target = opt_trim_target(args)?;
    let mode = extract_opt_trim_mode(args, req, "trim.removeSide", "positive|negative or 0|1")?;
    if target.is_none() && mode.is_none() {
        let msg = "trimMode, target, or removeSide scalar";
        return Err(wire_err("trim.edit", msg));
    }
    let mut recipe = t.recipe();
    apply_native_trim_patch(doc, eval, &mut recipe, target, mode)?;
    SurfaceTrimDefinition::from_recipe(recipe)
        .map(|d| PartFeatureDefinition::SurfaceTrim(Box::new(d)))
        .map_err(|e| wire_err("trim.edit", e))
}

pub(super) fn extend_scalars(
    def: &PartFeatureDefinition,
    _: &ParameterSheet,
) -> Vec<FeatureScalar> {
    match def {
        PartFeatureDefinition::Surfacing(s) => surfacing_extend_scalars(s.operation()),
        PartFeatureDefinition::ExtendSurface(e) => {
            let d = e.recipe().extent.distance_cm().unwrap_or(1.0);
            vec![scalar(0, "Distance", "cm", d)]
        }
        _ => Vec::new(),
    }
}

fn surfacing_extend_scalars(op: &SurfacingOperation) -> Vec<FeatureScalar> {
    let SurfacingOperation::ExtendSurface {
        distance, percent, ..
    } = op
    else {
        return Vec::new();
    };
    vec![match percent {
        Some(part) => scalar(0, "Percentage", "ul", *part),
        None => scalar(0, "Distance", "cm", distance.unwrap_or(1.0)),
    }]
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
        // The number replaces the size that the feature has: a percentage stays a percentage.
        match percent {
            Some(part) => *part = val,
            None => *distance = Some(val),
        }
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
        // One value is for the complete edge.
        opts.tangent_scale_ends = None;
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
