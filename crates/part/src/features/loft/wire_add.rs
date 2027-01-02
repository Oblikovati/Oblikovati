// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of `loft`.
//!
//! A loft goes through two closed profiles or more. Between two circles it can also follow one
//! straight center line with one section between the ends, or leave the first circle of a
//! surface at an angle.
use crate::{
    document::PartDocument,
    feature::{
        part::PartFeatureDefinition,
        sketch_loft::{
            LoftTakeoffCondition, SketchLoftCenterLine, SketchLoftDefinition, SketchLoftOutput,
            SketchLoftPlacedSection, SketchLoftProfile, SketchLoftRail, SketchLoftRecipe,
            SketchLoftSection, SketchLoftSections, loop_boundary,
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
    "last",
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
    let recipe = build_loft_recipe(doc, v, &args)?;
    let def = SketchLoftDefinition::from_recipe(recipe).map_err(|cause| wire_err("loft", cause))?;
    // A surface has its own numbers, as for Revolve and Sweep.
    let base = match def.recipe().output {
        SketchLoftOutput::Solid => "Loft",
        SketchLoftOutput::Surface => "LoftSrf",
    };
    Ok((
        json_name(v, base),
        PartFeatureDefinition::SketchLoft(Box::new(def)),
    ))
}

fn build_loft_recipe(
    doc: &PartDocument,
    v: &Value,
    args: &Loft,
) -> Result<SketchLoftRecipe, DomainError> {
    let rails = parse_guide_rails(doc, args.rails.as_deref().unwrap_or_default())?;
    let center_line = parse_opt_center_line(doc, args.centerline.as_deref())?;
    let takeoff = parse_opt_takeoff(doc, args.first.as_deref())?;
    let placed = placed_section(args.area_graph.as_deref().unwrap_or_default())?;
    Ok(SketchLoftRecipe {
        sections: sections(doc, v, !rails.is_empty())?,
        output: output(&args.operation)?,
        center_line,
        placed,
        takeoff,
        rails,
        closed: args.closed,
    })
}

fn parse_opt_center_line(
    doc: &PartDocument,
    raw: Option<&LoftRail>,
) -> Result<Option<SketchLoftCenterLine>, DomainError> {
    raw.map(|r| center_line(doc, r)).transpose()
}

fn parse_opt_takeoff(
    doc: &PartDocument,
    raw: Option<&oblikovati_api::wire::featureargs::LoftEnd>,
) -> Result<Option<LoftTakeoffCondition>, DomainError> {
    Ok(raw.map(|e| takeoff(doc, e)).transpose()?.flatten())
}

fn parse_guide_rails(
    doc: &PartDocument,
    rails: &[LoftRail],
) -> Result<Vec<SketchLoftRail>, DomainError> {
    rails.iter().map(|rail| guide_rail(doc, rail)).collect()
}

fn sections(
    doc: &PartDocument,
    v: &Value,
    has_rails: bool,
) -> Result<SketchLoftSections, DomainError> {
    let items = v["sections"]
        .as_array()
        .map(Vec::as_slice)
        .unwrap_or_default();
    if items.len() < 2 {
        let msg = format!("loft with {} sections", items.len());
        return Err(wire_err(msg, "two sections or more"));
    }
    let profiles = parse_loft_profiles(doc, items)?;
    require_own_planes(doc, &profiles)?;
    if !has_rails && let Some(circles) = two_circle_sections(doc, &profiles) {
        return Ok(SketchLoftSections::Circles(circles));
    }
    Ok(SketchLoftSections::Profiles(profiles))
}

fn parse_loft_profiles(
    doc: &PartDocument,
    items: &[Value],
) -> Result<Vec<SketchLoftProfile>, DomainError> {
    items.iter().map(|i| profile(doc, i)).collect()
}

/// Two profiles of one 2D sketch are in one plane, and no wall can go between them.
fn require_own_planes(
    doc: &PartDocument,
    profiles: &[SketchLoftProfile],
) -> Result<(), DomainError> {
    let planar = profiles.iter().map(|section| section.sketch);
    let planar: Vec<_> = planar
        .filter(|id| doc.sketches().spatial(*id).is_none())
        .collect();
    let repeated = (1..planar.len()).find(|index| planar[..*index].contains(&planar[*index]));
    let Some(index) = repeated else {
        return Ok(());
    };
    let subject = format!("loft with two sections in the sketch {:?}", planar[index]);
    Err(wire_err(subject, "each 2D profile in its own sketch"))
}

fn two_circle_sections(
    doc: &PartDocument,
    profiles: &[SketchLoftProfile],
) -> Option<[SketchLoftSection; 2]> {
    let [first, last] = profiles else {
        return None;
    };
    Some([circle_of(doc, first)?, circle_of(doc, last)?])
}

fn profile(doc: &PartDocument, v: &Value) -> Result<SketchLoftProfile, DomainError> {
    let other_forms = ["point", "faceRef", "featureId", "edgeRef"];
    require_unused(v, &other_forms, "loft section")?;
    if v.get("sketch3dIndex").is_some_and(|raw| !raw.is_null()) {
        return spatial_profile(doc, v);
    }
    let sketch = sketch_at_index(doc, index(v, "sketchIndex")?)?;
    let profile = index(v, "profileIndex")? as usize;
    let selection = resolve_open_or_closed_profile(doc, sketch, profile, None, false)?;
    if !selection.holes.is_empty() {
        let subject = format!("loft section {v} with {} holes", selection.holes.len());
        return Err(wire_err(subject, "a profile without holes"));
    }
    let boundary = selection.outer;
    Ok(SketchLoftProfile { sketch, boundary })
}

/// A loop of a 3D sketch, by the index that `sketch3d.profiles` gives.
fn spatial_profile(doc: &PartDocument, v: &Value) -> Result<SketchLoftProfile, DomainError> {
    let index = index(v, "sketch3dIndex")? as usize;
    let sketches = doc.sketches().spatial_sketches();
    let sketch = sketches.get(index).ok_or_else(|| {
        let subject = format!("loft section sketch3dIndex {index}");
        wire_err(subject, format!("a 3D sketch below {}", sketches.len()))
    })?;
    let profile = self::index(v, "profileIndex")? as usize;
    let loops = sketch.closed_loops();
    let found = loops.get(profile).ok_or_else(|| {
        let subject = format!("loft section profileIndex {profile} of the 3D sketch {index}");
        wire_err(subject, format!("one of its {} closed loops", loops.len()))
    })?;
    Ok(SketchLoftProfile {
        sketch: sketch.id(),
        boundary: loop_boundary(&found.boundary),
    })
}

/// The number of the profile in its sketch that has only the curves of this section.
pub(super) fn profile_index(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    curves: &[SketchEntityId],
) -> Option<usize> {
    if let Some(sketch) = doc.sketches().spatial(sketch) {
        return sketch.closed_loops().iter().position(|found| {
            let boundary = found.boundary.iter().map(|side| side.0);
            boundary.eq(curves.iter().copied())
        });
    }
    let profile = |index| resolve_open_or_closed_profile(doc, sketch, index, None, false).ok();
    let is_section = |profile: SketchPrismSelection| {
        let boundary = profile.outer.iter().map(|member| member.curve);
        profile.holes.is_empty() && boundary.eq(curves.iter().copied())
    };
    (0..).map_while(profile).position(is_section)
}

fn index(v: &Value, key: &str) -> Result<u64, DomainError> {
    let raw = v.get(key).filter(|raw| !raw.is_null());
    let value = raw.map_or(Some(0), Value::as_u64);
    value.ok_or_else(|| wire_err(format!("loft section {key} {}", v[key]), "zero or more"))
}

/// The circle that is the full boundary of a section.
fn circle_of(doc: &PartDocument, section: &SketchLoftProfile) -> Option<SketchLoftSection> {
    let [only] = section.boundary.as_slice() else {
        return None;
    };
    let sketch = section.sketch;
    let placed = doc.sketches().get(sketch).ok()?;
    let circle = placed
        .geometry()
        .circle(only.curve)
        .ok()
        .map(|_| only.curve)?;
    Some(SketchLoftSection { sketch, circle })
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
    if rail.points.as_ref().is_some_and(|pts| !pts.is_empty()) {
        return Err(wire_err("loft centerline points", "a path of a sketch"));
    }
    let refuse = || {
        let subj = format!(
            "loft centerline sketch {}, path {}",
            rail.path_sketch_index, rail.path_index
        );
        wire_err(subj, "one straight sketch line")
    };
    let sketch = sketch_at_index(
        doc,
        u64::try_from(rail.path_sketch_index).map_err(|_| refuse())?,
    )?;
    let placed = doc.sketches().get(sketch).map_err(|_| refuse())?;
    let path = usize::try_from(rail.path_index).map_err(|_| refuse())?;
    let line = single_line_in_path(placed.geometry(), path).ok_or_else(refuse)?;
    Ok(SketchLoftCenterLine { sketch, line })
}

fn single_line_in_path(geom: &crate::sketch::Sketch2D, path: usize) -> Option<SketchEntityId> {
    let paths = planar_sweep_paths(geom);
    match paths.get(path).map(Vec::as_slice) {
        Some([only]) if geom.line(only.curve).is_ok() => Some(only.curve),
        _ => None,
    }
}

fn guide_rail(doc: &PartDocument, rail: &LoftRail) -> Result<SketchLoftRail, DomainError> {
    let err = || rail_err(rail);
    if rail.points.as_ref().is_some_and(|pts| !pts.is_empty()) {
        return Err(wire_err("loft rail points", "a path of a sketch"));
    }
    let idx = u64::try_from(rail.path_sketch_index).map_err(|_| err())?;
    let sketch = sketch_at_index(doc, idx)?;
    let placed = doc.sketches().get(sketch).map_err(|_| err())?;
    let path = usize::try_from(rail.path_index).map_err(|_| err())?;
    let paths = planar_sweep_paths(placed.geometry());
    let [only] = paths.get(path).map(Vec::as_slice).unwrap_or_default() else {
        return Err(err());
    };
    Ok(SketchLoftRail {
        sketch,
        curve: only.curve,
    })
}

fn rail_err(rail: &LoftRail) -> DomainError {
    let subject = format!(
        "loft rail sketch {}, path {}",
        rail.path_sketch_index, rail.path_index
    );
    wire_err(subject, "one sketch curve")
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
