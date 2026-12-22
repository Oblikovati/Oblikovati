// SPDX-License-Identifier: GPL-2.0-only
//! `features.add` for `extrude`: the contract arguments and the SolidWorks extents (#4228, #4308).
use super::{
    boolean_target,
    extent::{ExtentRequest, ExtrudedProfile},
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
    },
    features::{
        feature_args::{
            datum_angle, index_arg, optional_index_arg, positive_length, require_unused,
        },
        wire_helpers::{
            dto::{parse_thin_feature_value, resolve_open_or_closed_profile},
            json_name, sketch_at_index, wire_err,
        },
    },
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;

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
    raw: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args = with_contract_names(raw);
    require_unused(&args, NOT_AVAILABLE, SUBJECT)?;
    let sketch = sketch_at_index(doc, index_arg(&args, "sketchIndex")?)?;
    let placed = doc.sketches().get(sketch);
    let wrapped = placed.is_ok_and(|placed| placed.is_wrapped_cylinder());
    let prism = match wrapped {
        true => wrapped_prism(doc, sketch, &args)?,
        false => planar_prism(doc, eval, sketch, &args)?,
    };
    let prism = PartFeatureDefinition::SketchPrism(Box::new(prism));
    Ok((json_name(raw, "Extrusion"), prism))
}

/// The panel names `sketch` and `taperDeg` have the meaning of a contract argument.
fn with_contract_names(raw: &Value) -> Value {
    let mut args = raw.clone();
    let Some(map) = args.as_object_mut() else {
        return args;
    };
    if let Some(sketch) = map.get("sketch").cloned() {
        map.entry("sketchIndex").or_insert(sketch);
    }
    if let Some(degrees) = map.get("taperDeg").and_then(Value::as_f64) {
        let taper = Value::String(format!("{degrees} deg"));
        map.entry("taper").or_insert(taper);
    }
    args
}

fn planar_prism(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    sketch: DocumentSketchId,
    args: &Value,
) -> Result<SketchPrismDefinition, DomainError> {
    let thin = parse_thin_feature_value(doc, args)?;
    let mut profiles = profile_selections(doc, sketch, args, thin.is_some())?.into_iter();
    let first = profiles.next();
    let selection = first.ok_or_else(|| wire_err("profileIndices", "at least one profile"))?;
    let taper = datum_angle(doc, args, "taper")?;
    let profile = ExtrudedProfile {
        sketch,
        selection,
        taper,
    };
    let prism = ExtentRequest { doc, eval, args }.prism(profile)?;
    let prism = with_other_profiles(prism, profiles, thin)?;
    let prism = boolean_target::apply_planar_boolean(doc, eval, prism, args)?;
    let flip = !require_unused(args, &["flipSideToCut"], SUBJECT).is_ok();
    let flipped = prism.with_flip_side_to_cut(flip);
    flipped.map_err(|cause| wire_err("extrude flipSideToCut", cause))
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

/// A profile on a cylinder makes a boss or a pocket of the cylinder that has the sketch.
fn wrapped_prism(
    doc: &PartDocument,
    sketch: DocumentSketchId,
    args: &Value,
) -> Result<SketchPrismDefinition, DomainError> {
    use crate::feature::work_geometry::DatumLength::Constant;
    let subject = "extrude on a cylinder";
    let planar_only = [
        "extent2",
        "secondDistance",
        "taper",
        "toFace",
        "toFaceGeom",
        "fromFace",
        "fromFaceGeom",
        "profileIndices",
        "flipSideToCut",
        "targetBodies",
        "bodyKey",
        "bodyFeature",
    ];
    require_unused(args, &planar_only, subject)?;
    let extent = args.get("extent").and_then(Value::as_str).unwrap_or("");
    if !matches!(extent.trim(), "" | "distance") {
        return Err(wire_err(format!("{subject} extent {extent:?}"), "distance"));
    }
    let selection = profile_selections(doc, sketch, args, false)?.remove(0);
    let depth = positive_length(doc, args, "distance", SUBJECT)?;
    let direction = match wrapped_pocket(args)? {
        true => SketchPrismDirection::Negative,
        false => SketchPrismDirection::Positive,
    };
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
