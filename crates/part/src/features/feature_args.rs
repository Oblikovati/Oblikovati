// SPDX-License-Identifier: GPL-2.0-only
//! Values that several `features.add` kinds read from their contract arguments.
//!
//! Each reader refuses a value that it cannot use. An ignored argument makes a wrong part
//! that looks correct (#4308).
use super::wire_helpers::{
    dto::parse_thin_feature_value, json_opt_angle_rad, json_opt_length_cm, wire_err,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        AuthoredFeature, FeatureId,
        part::PartFeatureDefinition,
        sketch_prism::{PrismBoolean, SketchPrismSelection, collect_named_solid_body_refs},
        thin_feature::ThinFeatureSpec,
        work_geometry::{DatumAngle, DatumLength},
    },
    sketch::SketchEntityId,
};
use oblikovati_foundation::DomainError;
use oblikovati_sketch::DocumentSketchId;
use serde_json::Value;

/// Read an angle; the name of a parameter keeps the link to that parameter.
pub(crate) fn datum_angle(
    doc: &PartDocument,
    args: &Value,
    key: &str,
) -> Result<Option<DatumAngle>, DomainError> {
    let name = args.get(key).and_then(Value::as_str).map(str::trim);
    let linked = name.filter(|name| !name.is_empty());
    if let Some(id) = linked.and_then(|name| doc.parameters().find(name)) {
        json_opt_angle_rad(doc, args, key)?;
        return Ok(Some(DatumAngle::parameter(id)));
    }
    let radians = json_opt_angle_rad(doc, args, key)?;
    let constant = radians.map(DatumAngle::constant).transpose();
    constant.map_err(|cause| wire_err(key, cause))
}

/// Read a length; the name of a parameter keeps the link to that parameter.
pub(crate) fn datum_length(
    doc: &PartDocument,
    args: &Value,
    key: &str,
) -> Result<Option<DatumLength>, DomainError> {
    let constant = json_opt_length_cm(doc, args, key)?;
    let name = args.get(key).and_then(Value::as_str).map(str::trim);
    let linked = name.and_then(|name| doc.parameters().find(name));
    Ok(linked
        .map(DatumLength::Parameter)
        .or(constant.map(DatumLength::Constant)))
}

/// Refuse arguments that would have no effect.
pub(crate) fn refuse_unused(method: &str, arguments: &[(&str, bool)]) -> Result<(), DomainError> {
    match arguments.iter().find(|(_, is_set)| *is_set) {
        Some((key, _)) => Err(wire_err(
            format!("{method} {key}"),
            "no value; it has no effect here",
        )),
        None => Ok(()),
    }
}

/// Read a required length that is more than zero.
pub(crate) fn positive_length(
    doc: &PartDocument,
    args: &Value,
    key: &str,
    subject: &str,
) -> Result<DatumLength, DomainError> {
    let refuse = |got: String| {
        wire_err(
            format!("{subject} {key}{got}"),
            "a length of more than zero",
        )
    };
    let length = datum_length(doc, args, key)?.ok_or_else(|| refuse(String::new()))?;
    let value = length.resolve(doc.parameters());
    let value = value.map_err(|cause| wire_err(format!("{subject} {key}"), cause))?;
    match value.is_finite() && value > 0.0 {
        true => Ok(length),
        false => Err(refuse(format!(" {value} cm"))),
    }
}

/// Refuse the first argument of `keys` that has a value; the engine cannot use it.
pub(crate) fn require_unused(
    args: &Value,
    keys: &[&str],
    subject: &str,
) -> Result<(), DomainError> {
    let used = |key: &&&str| args.get(**key).is_some_and(|value| !is_empty_value(value));
    match keys.iter().find(used) {
        None => Ok(()),
        Some(key) => Err(wire_err(
            format!("{subject} {key} {}", args[*key]),
            "no value; this argument is not available for this selection of arguments",
        )),
    }
}

/// The contract omits these values, so they have the meaning of an absent argument.
fn is_empty_value(value: &Value) -> bool {
    match value {
        Value::Null => true,
        Value::Bool(flag) => !flag,
        Value::Number(number) => number.as_f64() == Some(0.0),
        Value::String(text) => text.trim().is_empty(),
        Value::Array(items) => items.is_empty(),
        Value::Object(_) => false,
    }
}

/// Refuse arguments that the host cannot do, and tell the reason for each.
pub(crate) fn refuse_unavailable(
    args: &Value,
    reasons: &[(&str, &str)],
    subject: &str,
) -> Result<(), DomainError> {
    let is_set = |key: &str| args.get(key).is_some_and(|value| !is_empty_value(value));
    match reasons.iter().find(|(key, _)| is_set(key)) {
        None => Ok(()),
        Some((key, reason)) => Err(wire_err(
            format!("{subject} {key} {}", args[*key]),
            format!("no value: {reason}"),
        )),
    }
}

/// Read an angle that tilts a wall: it is less than 90 deg to each side; no value is zero.
pub(crate) fn tilt_angle(
    doc: &PartDocument,
    args: &Value,
    key: &str,
    subject: &str,
) -> Result<DatumAngle, DomainError> {
    let refuse = |cause: String| wire_err(format!("{subject} {key}"), cause);
    let none = DatumAngle::constant(0.0).map_err(|cause| refuse(cause.to_string()))?;
    let angle = datum_angle(doc, args, key)?.unwrap_or(none);
    let radians = angle.resolve(doc.parameters());
    let radians = radians.map_err(|cause| refuse(cause.to_string()))?;
    if radians.cos() > crate::tolerances::DIRECTION_TOL && radians.abs() < std::f64::consts::PI {
        return Ok(angle);
    }
    let subject = format!("{subject} {key} {} deg", radians.to_degrees());
    Err(wire_err(subject, "an angle between -90 deg and 90 deg"))
}

/// Read an optional flag; a value that is not true or false is refused.
pub(crate) fn flag_arg(args: &Value, key: &str, subject: &str) -> Result<bool, DomainError> {
    match args.get(key) {
        None | Some(Value::Null) => Ok(false),
        Some(Value::Bool(flag)) => Ok(*flag),
        Some(other) => Err(wire_err(
            format!("{subject} {key} {other}"),
            "true or false",
        )),
    }
}

/// Read a word that has one of these names; the first one is the default.
pub(crate) fn named_arg<T: Copy>(
    args: &Value,
    key: &str,
    names: &[(&str, T)],
    subject: &str,
) -> Result<T, DomainError> {
    let given = args.get(key).filter(|value| !is_empty_value(value));
    let word = given.map(|value| value.as_str().unwrap_or_default().trim());
    let mut found = names.iter();
    let found = found.find(|(name, _)| word.is_none_or(|word| word.eq_ignore_ascii_case(name)));
    found.map(|(_, value)| *value).ok_or_else(|| {
        let names: Vec<_> = names.iter().map(|(name, _)| *name).collect();
        wire_err(
            format!("{subject} {key} {}", args[key]),
            format!("one of {names:?}"),
        )
    })
}

/// Refuse a choice that is not the only one that the engine has.
pub(crate) fn require_choice(
    args: &Value,
    key: &str,
    supported: &str,
    subject: &str,
) -> Result<(), DomainError> {
    let given = args.get(key).filter(|value| !is_empty_value(value));
    match given {
        None => Ok(()),
        Some(Value::String(text)) if text.trim() == supported => Ok(()),
        Some(value) => Err(wire_err(
            format!("{subject} {key} {value}"),
            format!("{supported:?}; other choices are not available"),
        )),
    }
}

/// Read `operation`: no value and `new` make an independent body.
pub(crate) fn body_operation(
    args: &Value,
    subject: &str,
) -> Result<Option<PrismBoolean>, DomainError> {
    let expected = "new, join, cut, or intersect";
    let Some(raw) = args.get("operation").filter(|raw| !raw.is_null()) else {
        return Ok(None);
    };
    let text = raw.as_str().unwrap_or("not a text").trim();
    match text.to_ascii_lowercase().as_str() {
        "" | "new" | "newbody" | "new-body" => Ok(None),
        "join" => Ok(Some(PrismBoolean::Join)),
        "cut" => Ok(Some(PrismBoolean::Cut)),
        "intersect" => Ok(Some(PrismBoolean::Intersect)),
        _ => Err(wire_err(format!("{subject} operation {raw}"), expected)),
    }
}

/// Read `operation` together with the only solid body that it can change.
pub(crate) fn body_operation_target(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
    subject: &str,
) -> Result<Option<(PrismBoolean, Vec<u8>)>, DomainError> {
    let Some(operation) = body_operation(args, subject)? else {
        return Ok(None);
    };
    sole_solid_key(doc, eval, subject).map(|key| Some((operation, key)))
}

/// The key of the only solid body; with more bodies the choice would be a guess.
pub(crate) fn sole_solid_key(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    subject: &str,
) -> Result<Vec<u8>, DomainError> {
    let part = eval.evaluate(doc)?;
    let (scope, guid) = (part.scope(), part.document_guid());
    let solids = collect_named_solid_body_refs(part.evaluation(), None, scope, guid);
    let mut solids = solids.map_err(|cause| wire_err(subject, cause))?;
    if solids.len() != 1 {
        let expected = format!("exactly one solid body, got {}", solids.len());
        return Err(wire_err(format!("{subject} operation"), expected));
    }
    Ok(solids.remove(0).raw_key)
}

/// A sketch profile and the thin wall that can turn an open profile into a solid.
pub(crate) struct ProfileArgs {
    pub(crate) sketch: DocumentSketchId,
    pub(crate) selection: SketchPrismSelection,
    pub(crate) thin: Option<ThinFeatureSpec>,
}

/// Read `sketchIndex`, `profileIndex`, and the thin-wall fields (#4361).
///
/// `axis` is a sketch line that is not a part of an open profile.
pub(crate) fn profile_args(
    doc: &PartDocument,
    args: &Value,
    axis: Option<SketchEntityId>,
) -> Result<ProfileArgs, DomainError> {
    let thin = parse_thin_feature_value(doc, args)?;
    let sketch = super::wire_helpers::sketch_at_index(doc, index_arg(args, "sketchIndex")?)?;
    let profile = optional_index_arg(args, "profileIndex")?.unwrap_or(0);
    let profile = usize::try_from(profile).map_err(|cause| wire_err("profileIndex", cause))?;
    let open = thin.is_some();
    let selection = super::wire_helpers::dto::resolve_open_or_closed_profile;
    let selection = selection(doc, sketch, profile, axis, open)?;
    Ok(ProfileArgs {
        sketch,
        selection,
        thin,
    })
}

/// Read a required index that is zero or more.
pub(crate) fn index_arg(args: &Value, key: &str) -> Result<u64, DomainError> {
    let value = optional_index_arg(args, key)?;
    value.ok_or_else(|| wire_err(key, "a required index of zero or more"))
}

/// Read an optional index that is zero or more.
pub(crate) fn optional_index_arg(args: &Value, key: &str) -> Result<Option<u64>, DomainError> {
    let Some(raw) = args.get(key).filter(|raw| !raw.is_null()) else {
        return Ok(None);
    };
    let index = raw.as_u64();
    index
        .map(Some)
        .ok_or_else(|| wire_err(format!("{key} {raw}"), "an index of zero or more"))
}

/// Read `sourceFeatures`: each item is the name or the number of one feature.
pub(crate) fn source_features(
    doc: &PartDocument,
    args: &Value,
) -> Result<Vec<FeatureId>, DomainError> {
    let key = "sourceFeatures";
    let expected = "a list with at least one feature name or number";
    let raw = args.get(key).unwrap_or(&Value::Null);
    let items = raw.as_array().filter(|items| !items.is_empty());
    let items = items.ok_or_else(|| wire_err(format!("{key} {raw}"), expected))?;
    items.iter().map(|item| source_feature(doc, item)).collect()
}

/// Resolve one feature name or number.
pub(crate) fn source_feature(doc: &PartDocument, item: &Value) -> Result<FeatureId, DomainError> {
    let named = |feature: &&AuthoredFeature<PartFeatureDefinition>| match item {
        Value::String(name) => feature.name() == name,
        _ => item.as_u64() == Some(feature.id().0),
    };
    let mut found = doc.features().features().iter().filter(named);
    match (found.next(), found.next()) {
        (Some(only), None) => Ok(only.id()),
        (None, _) => Err(wire_err(
            format!("sourceFeatures item {item}"),
            "an existing feature name or number",
        )),
        _ => Err(wire_err(
            format!("sourceFeatures item {item}"),
            "a name that only one feature has",
        )),
    }
}

/// Decode the contract arguments of one kind.
pub(crate) fn contract_args<T: serde::de::DeserializeOwned>(
    args: &Value,
    kind: &str,
) -> Result<T, DomainError> {
    super::wire_helpers::dto::deserialize_dto(args, kind)
}

/// Read three finite components.
pub(crate) fn vector_arg(
    components: Option<Vec<f64>>,
    key: &str,
) -> Result<Option<[f64; 3]>, DomainError> {
    let Some(components) = components else {
        return Ok(None);
    };
    let vector = <[f64; 3]>::try_from(components);
    vector
        .map(Some)
        .map_err(|got| wire_err(format!("{key} {got:?}"), "three components"))
}
