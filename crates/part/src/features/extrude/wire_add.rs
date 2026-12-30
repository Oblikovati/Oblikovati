// SPDX-License-Identifier: GPL-2.0-only
//! `features.add` for `extrude`: the contract arguments and the SolidWorks extents (#4228, #4308).
use super::{
    boolean_target, end_faces,
    extent::{ExtentRequest, ExtrudedProfile},
    face_profile,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_prism::{
            SketchPrismDefinition, SketchPrismDirection, SketchPrismOutput, SketchPrismSelection,
        },
        thin_feature::ThinFeatureSpec,
        work_geometry::{DatumAngle, DatumLength},
    },
    features::{
        feature_args::{
            datum_angle, index_arg, optional_index_arg, positive_length, require_unused,
        },
        wire_helpers::{
            dto::{parse_thin_feature_value, resolve_open_or_closed_profile},
            json_bool, json_name, sketch_at_index, wire_err,
        },
    },
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use serde_json::{Value, json};

const SUBJECT: &str = "extrude";
/// The host has no answer for these arguments, so it refuses them.
const NOT_AVAILABLE: &[&str] = &[
    "profileSeeds",
    "toBodyGeom",
    "toBodyGeom2",
    "targetBodyGeom",
];

pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    require_unused(args, NOT_AVAILABLE, SUBJECT)?;
    let of_face = face_profile::with_sketch_of_face(doc, eval, args)?;
    let args = of_face.as_ref().unwrap_or(args);
    let sketch = sketch_at_index(doc, index_arg(args, "sketchIndex")?)?;
    let placed = doc.sketches().get(sketch);
    let wrapped = placed.is_ok_and(|placed| placed.is_wrapped_cylinder());
    let prism = match wrapped {
        true => wrapped_prism(doc, sketch, args)?,
        false => planar_prism(doc, eval, sketch, args)?,
    };
    let name = json_name(args, base_name(&prism));
    Ok((name, PartFeatureDefinition::SketchPrism(Box::new(prism))))
}

fn base_name(prism: &SketchPrismDefinition) -> &'static str {
    match prism.is_surface() {
        true => "ExtrusionSrf",
        false => "Extrusion",
    }
}

/// The extents whose taper can change. The others end at a face, and their sides stay normal.
const TAPERED_EXTENTS: &[&str] = &[
    "",
    "distance",
    "blind",
    "mid-plane",
    "distance-from-face",
    "through-all",
    "through-all-both",
];

/// Give each side of a new extrusion a taper of zero, which becomes a parameter as in Inventor.
pub(crate) fn default_tapers(doc: &PartDocument, args: &mut Value) {
    if is_set(args, "taper") || !can_have_tapers(doc, args) {
        return;
    }
    args["taper"] = json!("0 deg");
    let has_second_side = is_set(args, "extent2") || is_set(args, "secondDistance");
    if has_second_side && !is_set(args, "secondTaper") {
        args["secondTaper"] = json!("0 deg");
    }
}

fn is_set(args: &Value, key: &str) -> bool {
    args.get(key).is_some_and(|value| !value.is_null())
}

/// A distance that is a plain number makes no parameter, thus its taper makes none (#4432).
fn can_have_tapers(doc: &PartDocument, args: &Value) -> bool {
    let is_number = |key: &&str| args.get(*key).is_some_and(Value::is_number);
    let is_tapered = |key: &&str| {
        let extent = args.get(*key).and_then(Value::as_str).unwrap_or_default();
        TAPERED_EXTENTS.contains(&extent.trim().to_ascii_lowercase().as_str())
    };
    let sketch = index_arg(args, "sketchIndex").and_then(|index| sketch_at_index(doc, index));
    let placed = sketch.ok().and_then(|id| doc.sketches().get(id).ok());
    placed.is_some_and(|placed| !placed.is_wrapped_cylinder())
        && !["distance", "distance2", "secondDistance"]
            .iter()
            .any(is_number)
        && ["extent", "extent2"].iter().all(is_tapered)
}

/// Two literal tapers of zero are no taper; a parameter can get another value later.
fn planar_tapers(doc: &PartDocument, args: &Value) -> Result<[Option<DatumAngle>; 2], DomainError> {
    let tapers = [
        datum_angle(doc, args, "taper")?,
        datum_angle(doc, args, "secondTaper")?,
    ];
    let is_zero = |taper: &Option<DatumAngle>| {
        taper.is_none_or(|taper| taper.source() == DatumLength::Constant(0.0))
    };
    Ok(match tapers.iter().all(is_zero) {
        true => [None, None],
        false => tapers,
    })
}

fn planar_profile(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    selection: SketchPrismSelection,
    args: &Value,
) -> Result<ExtrudedProfile, DomainError> {
    Ok(ExtrudedProfile {
        sketch,
        selection,
        tapers: planar_tapers(doc, args)?,
    })
}

fn planar_prism(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    sketch: DocumentSketchId,
    args: &Value,
) -> Result<SketchPrismDefinition, DomainError> {
    let thin = parse_thin_feature_value(doc, args)?;
    let surface = json_bool(args, "surface").unwrap_or(false);
    let is_open = surface || thin.is_some();
    let mut profiles = profile_selections(doc, sketch, args, is_open)?.into_iter();
    let selection = profiles
        .next()
        .ok_or_else(|| wire_err("profileIndices", "at least one profile"))?;
    let profile = planar_profile(doc, sketch, selection, args)?;
    let prism = ExtentRequest { doc, eval, args }.prism(profile)?;
    let prism = with_other_profiles(prism, profiles, thin)?;
    let prism = boolean_target::apply_planar_boolean(doc, eval, prism, args)?;
    with_output(prism, args, surface)
}

/// The side that a cut removes, or a surface and not a solid.
fn with_output(
    prism: SketchPrismDefinition,
    args: &Value,
    surface: bool,
) -> Result<SketchPrismDefinition, DomainError> {
    let flip = require_unused(args, &["flipSideToCut"], SUBJECT).is_err();
    let prism = prism.with_flip_side_to_cut(flip);
    let prism = prism.map_err(|cause| wire_err("extrude flipSideToCut", cause))?;
    let output = prism.with_surface_output(surface);
    let output = output.map_err(|cause| wire_err("extrude surface", cause))?;
    end_faces::with_end_faces(output, args)
}

/// Read `profileIndices`, or the one `profileIndex`.
fn profile_selections(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    args: &Value,
    open: bool,
) -> Result<Vec<SketchPrismSelection>, DomainError> {
    let single = [optional_index_arg(args, "profileIndex")?.unwrap_or(0)];
    let indices = match args.get("profileIndices").filter(|raw| !raw.is_null()) {
        None => single.to_vec(),
        Some(raw) => index_list(raw)?,
    };
    let select = |index: u64| {
        let index = usize::try_from(index).map_err(|cause| wire_err("profileIndex", cause))?;
        resolve_open_or_closed_profile(doc, sketch, index, None, open)
    };
    indices.into_iter().map(select).collect()
}

fn index_list(raw: &Value) -> Result<Vec<u64>, DomainError> {
    let refuse = || {
        let expected = "a list with at least one different index of zero or more";
        wire_err(format!("profileIndices {raw}"), expected)
    };
    let indices: Vec<u64> = serde_json::from_value(raw.clone()).map_err(|_| refuse())?;
    let different: std::collections::BTreeSet<_> = indices.iter().collect();
    match !indices.is_empty() && different.len() == indices.len() {
        true => Ok(indices),
        false => Err(refuse()),
    }
}

fn with_other_profiles(
    prism: SketchPrismDefinition,
    others: impl Iterator<Item = SketchPrismSelection>,
    thin: Option<ThinFeatureSpec>,
) -> Result<SketchPrismDefinition, DomainError> {
    let slots = (1..).zip(others);
    let outputs = slots.map(|(slot, selection)| SketchPrismOutput { slot, selection });
    prism
        .with_additional_outputs(outputs.collect())
        .and_then(|prism| prism.with_thin_feature(thin))
        .map_err(|cause| wire_err(SUBJECT, cause))
}

const WRAPPED_PLANAR_ONLY: &[&str] = &[
    "surface",
    "extent2",
    "secondDistance",
    "taper",
    "secondTaper",
    "toFace",
    "toFaceGeom",
    "fromFace",
    "fromFaceGeom",
    "profileIndices",
    "flipSideToCut",
    "extendFace",
    "alternateSolution",
    "targetBodies",
    "bodyKey",
    "bodyFeature",
];

fn wrapped_direction(args: &Value) -> Result<SketchPrismDirection, DomainError> {
    Ok(match wrapped_pocket(args)? {
        true => SketchPrismDirection::Negative,
        false => SketchPrismDirection::Positive,
    })
}

/// A profile on a cylinder makes a boss or a pocket of the cylinder that has the sketch.
fn wrapped_prism(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    args: &Value,
) -> Result<SketchPrismDefinition, DomainError> {
    use crate::feature::work_geometry::DatumLength::Constant;
    let subject = "extrude on a cylinder";
    require_unused(args, WRAPPED_PLANAR_ONLY, subject)?;
    let extent = args.get("extent").and_then(Value::as_str).unwrap_or("");
    if !matches!(extent.trim(), "" | "distance") {
        return Err(wire_err(format!("{subject} extent {extent:?}"), "distance"));
    }
    let selection = profile_selections(doc, sketch, args, false)?.remove(0);
    let depth = positive_length(doc, args, "distance", SUBJECT)?;
    let direction = wrapped_direction(args)?;
    SketchPrismDefinition::new(sketch, selection, [Constant(0.0), Constant(0.0), depth])
        .and_then(|prism| prism.with_direction(direction))
        .map_err(|cause| wire_err(subject, cause))
}

fn wrapped_pocket(args: &Value) -> Result<bool, DomainError> {
    let word = |key: &str| {
        let text = args.get(key).and_then(Value::as_str).unwrap_or_default();
        text.trim().to_ascii_lowercase()
    };
    let (direction, operation) = (word("direction"), boolean_target::operation_name(args));
    match (direction.as_str(), operation.to_ascii_lowercase().as_str()) {
        ("" | "positive", "" | "new" | "join" | "newbody" | "new_body" | "boss") => Ok(false),
        ("negative" | "flipped", "" | "cut" | "pocket") | ("", "cut" | "pocket") => Ok(true),
        (direction, operation) => Err(wire_err(
            format!("wrapped cylinder direction {direction:?} operation {operation:?}"),
            "positive/join for boss or negative/flipped/cut for pocket",
        )),
    }
}
