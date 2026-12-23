// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of `loft`.
//!
//! The engine makes a loft through two circles. It can follow one straight center line with one
//! section between the ends, or leave the first circle of a surface at an angle.
use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        sketch_loft::{
            LoftTakeoffCondition, SketchLoftCenterLine, SketchLoftDefinition, SketchLoftOutput,
            SketchLoftPlacedSection, SketchLoftRecipe, SketchLoftSection,
        },
        sketch_prism::SketchPrismSelection,
        sketch_sweep::planar_sweep_paths,
    },
    features::{
        feature_args::{contract_args, require_unused},
        wire_helpers::{
            dto::{eval_angle_expr_rad, resolve_open_or_closed_profile},
            json_name, sketch_at_index, wire_err,
        },
    },
    sketch::SketchEntityId,
};
use oblikovati_api::wire::featureargs::{self, Loft, LoftAreaStop, LoftEnd, LoftRail};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;

const NOT_AVAILABLE: &[&str] = &[
    "closed",
    "last",
    "rails",
    "mapCurves",
    "crownMode",
    "crownValue",
    "crownShape",
    "crownPosition",
    "crownFlip",
    "flowStart",
    "flowEnd",
    "explicitControl",
    "degreeU",
    "degreeV",
    "rebuild",
    "rebuildSpans",
    "topology",
    "minSpanLength",
];

pub(crate) fn wire_add(
    doc: &PartDocument,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Loft = contract_args(v, featureargs::KIND_LOFT)?;
    require_unused(v, NOT_AVAILABLE, "loft")?;
    let recipe = SketchLoftRecipe {
        sections: sections(doc, v)?,
        output: output(&args.operation)?,
        center_line: args
            .centerline
            .as_deref()
            .map(|rail| center_line(doc, rail))
            .transpose()?,
        placed: placed_section(args.area_graph.as_deref().unwrap_or_default())?,
        takeoff: args
            .first
            .as_deref()
            .map(|end| takeoff(doc, end))
            .transpose()?
            .flatten(),
    };
    let def = SketchLoftDefinition::from_recipe(recipe).map_err(|cause| wire_err("loft", cause))?;
    let def = PartFeatureDefinition::SketchLoft(Box::new(def));
    Ok((json_name(v, "Loft"), def))
}

fn sections(doc: &PartDocument, v: &Value) -> Result<[SketchLoftSection; 2], DomainError> {
    let items = v["sections"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    let [first, last] = items else {
        let subject = format!("loft with {} sections", items.len());
        return Err(wire_err(subject, "two sections"));
    };
    Ok([section(doc, first)?, section(doc, last)?])
}

fn section(doc: &PartDocument, v: &Value) -> Result<SketchLoftSection, DomainError> {
    let other_forms = ["point", "faceRef", "featureId", "edgeRef"];
    require_unused(v, &other_forms, "loft section")?;
    let sketch = index(v, "sketchIndex")?;
    let sketch = sketch_at_index(doc, sketch)?;
    let profile = index(v, "profileIndex")? as usize;
    let selection = resolve_open_or_closed_profile(doc, sketch, profile, None, false)?;
    let circle = match (selection.outer.as_slice(), selection.holes.as_slice()) {
        ([only], []) => circle_of(doc, sketch, only.curve),
        _ => None,
    };
    let circle = circle.ok_or_else(|| {
        let subject = format!("loft section {v}");
        wire_err(subject, "a profile that is one circle")
    })?;
    Ok(SketchLoftSection { sketch, circle })
}

/// The number of the profile that is only this circle.
pub(super) fn circle_profile_index(
    doc: &PartDocument,
    section: &SketchLoftSection,
) -> Option<usize> {
    let profile =
        |index| resolve_open_or_closed_profile(doc, section.sketch, index, None, false).ok();
    let is_section = |profile: SketchPrismSelection| {
        let [only] = profile.outer.as_slice() else {
            return false;
        };
        profile.holes.is_empty() && only.curve == section.circle
    };
    (0..).map_while(profile).position(is_section)
}

fn index(v: &Value, key: &str) -> Result<u64, DomainError> {
    let raw = v.get(key).filter(|raw| !raw.is_null());
    let value = raw.map_or(Some(0), Value::as_u64);
    value.ok_or_else(|| wire_err(format!("loft section {key} {}", v[key]), "zero or more"))
}

fn circle_of(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    curve: SketchEntityId,
) -> Option<SketchEntityId> {
    let sketch = doc.sketches().get(sketch).ok()?;
    sketch.geometry().circle(curve).ok().map(|_| curve)
}

/// The engine has no boolean for a loft, so a solid is always a new body.
fn output(operation: &str) -> Result<SketchLoftOutput, DomainError> {
    match operation.trim() {
        "" | "new" => Ok(SketchLoftOutput::Solid),
        "surface" => Ok(SketchLoftOutput::Surface),
        other => Err(wire_err(
            format!("loft operation {other:?}"),
            "new or surface",
        )),
    }
}

fn center_line(doc: &PartDocument, rail: &LoftRail) -> Result<SketchLoftCenterLine, DomainError> {
    let refuse = || {
        let (sketch, path) = (rail.path_sketch_index, rail.path_index);
        let subject = format!("loft centerline sketch {sketch}, path {path}");
        wire_err(subject, "one straight sketch line")
    };
    if rail
        .points
        .as_ref()
        .is_some_and(|points| !points.is_empty())
    {
        return Err(wire_err("loft centerline points", "a path of a sketch"));
    }
    let sketch = u64::try_from(rail.path_sketch_index).map_err(|_| refuse())?;
    let sketch = sketch_at_index(doc, sketch)?;
    let placed = doc.sketches().get(sketch).map_err(|_| refuse())?;
    let path = usize::try_from(rail.path_index).map_err(|_| refuse())?;
    let paths = planar_sweep_paths(placed.geometry());
    let line = match paths.get(path).map(Vec::as_slice) {
        Some([only]) if placed.geometry().line(only.curve).is_ok() => only.curve,
        _ => return Err(refuse()),
    };
    Ok(SketchLoftCenterLine { sketch, line })
}

/// The contract keeps the area at both ends, so only a stop between them has an effect.
fn placed_section(stops: &[LoftAreaStop]) -> Result<Option<SketchLoftPlacedSection>, DomainError> {
    let is_plain_end = |stop: &&LoftAreaStop| (stop.t == 0.0 || stop.t == 1.0) && stop.scale == 1.0;
    let between: Vec<_> = stops.iter().filter(|stop| !is_plain_end(stop)).collect();
    match between.as_slice() {
        [] => Ok(None),
        [stop] => SketchLoftPlacedSection::new(stop.t, stop.scale)
            .map(Some)
            .map_err(|cause| wire_err("loft areaGraph", cause)),
        many => {
            let subject = format!("loft areaGraph with {} stops between the ends", many.len());
            Err(wire_err(subject, "one stop"))
        }
    }
}

fn takeoff(doc: &PartDocument, end: &LoftEnd) -> Result<Option<LoftTakeoffCondition>, DomainError> {
    match end.condition.trim() {
        "" | "free" => return Ok(None),
        "angle" if !end.reversed => {}
        other => {
            let subject = format!("loft first condition {other:?}, reversed {}", end.reversed);
            return Err(wire_err(subject, "free, or angle that is not reversed"));
        }
    }
    let angle = eval_angle_expr_rad(doc, &end.angle, "loft first angle", 90.0)?;
    // The contract omits a zero, and its default weight is one.
    let weight = if end.impact == 0.0 { 1.0 } else { end.impact };
    LoftTakeoffCondition::new(angle.to_degrees(), weight)
        .map(Some)
        .map_err(|cause| wire_err("loft first", cause))
}
