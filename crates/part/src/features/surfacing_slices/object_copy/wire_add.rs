// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Duplicate Object and Duplicate Mirror.
use super::{
    super::source_args::SourceArgs, GEOMETRIES, GEOMETRY, KIND_OBJECT_COPY, KIND_OBJECT_MIRROR,
    MIRROR_PLANE, NORMALS, PLANE_NORMALS, PLANES, ROTATION, SCALE, SOURCE, STORED, TIMES,
    TRANSLATION, source::ObjectSource,
};
use crate::{
    feature::FeatureId,
    features::{
        add_registry::AddedFeature,
        arg_schema::{ArgTable, contract::fields_of},
        spec::prelude::*,
    },
    surfacing::{
        object_placement::{ObjectMirror, ObjectPlacement},
        symmetry::SymmetryPlane,
        uv_directions::UvChange,
    },
};
use oblikovati_api::wire::featureargs;
use serde_json::Value;

/// The API name of each result for the normals of a mirror image. The first one is the default.
const REFLECTED: &str = "reflected";
const CHANGES: [(&str, UvChange); 3] = [
    ("swapUv", UvChange::SwapUv),
    ("reverseU", UvChange::ReverseU),
    ("reverseV", UvChange::ReverseV),
];

pub(crate) const OBJECT_COPY_ARGS: ArgTable = ArgTable {
    choice: &[(GEOMETRY, &[GEOMETRIES[0].1, GEOMETRIES[1].1])],
    ..ArgTable::of(fields_of::<featureargs::DuplicateObject>)
};
pub(crate) const OBJECT_MIRROR_ARGS: ArgTable = ArgTable {
    choice: &[
        (MIRROR_PLANE, &[PLANES[0].1, PLANES[1].1, PLANES[2].1]),
        (NORMALS, &[REFLECTED, "swapUv", "reverseU", "reverseV"]),
    ],
    ..ArgTable::of(fields_of::<featureargs::DuplicateMirror>)
};

/// Copy number `times` of an object in a row of copies.
pub(crate) fn add_object_copy(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_OBJECT_COPY;
    let given = SourceArgs { args, kind };
    let times = u32::try_from(given.count(TIMES, 1)?);
    let times = times.ok().filter(|times| *times > 0);
    let times = times.ok_or_else(|| wire_err(given.label(TIMES), "a number of 1 or more"))?;
    let placement = placement(doc, given)?.times(times);
    let source = ObjectSource::read(doc, eval, given)?;
    match given.choice_or_first(GEOMETRY, &GEOMETRIES)? == GEOMETRIES[1].1 {
        true => source.instance(doc, kind, placement),
        false => source.copy(doc, kind, placement),
    }
}

/// The image of an object at an origin plane.
pub(crate) fn add_object_mirror(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let kind = KIND_OBJECT_MIRROR;
    let given = SourceArgs { args, kind };
    let mirror = ObjectMirror {
        plane: mirror_plane(given)?,
        normals: normals(given)?,
    };
    let placement = ObjectPlacement {
        mirror: Some(mirror),
        ..Default::default()
    };
    ObjectSource::read(doc, eval, given)?.copy(doc, kind, placement)
}

fn mirror_plane(given: SourceArgs<'_>) -> Result<SymmetryPlane, DomainError> {
    let name = given.choice_or_first(MIRROR_PLANE, &PLANES)?;
    let place = PLANES.iter().position(|(_, it)| *it == name);
    let plane = SymmetryPlane::new([0.0; 3], PLANE_NORMALS[place.unwrap_or_default()]);
    plane.map_err(|cause| wire_err(given.label(MIRROR_PLANE), cause))
}

impl ObjectSource {
    /// The object of the arguments: one of the part, or the geometry that a copy keeps.
    pub(crate) fn read(
        doc: &mut PartDocument,
        eval: &mut PartEvaluationService,
        given: SourceArgs<'_>,
    ) -> Result<Self, DomainError> {
        let stored = given.count(STORED, 0)? as u64;
        if stored != 0 {
            return Self::stored_in(doc, FeatureId(stored), &given.label(STORED));
        }
        let label = given.label(SOURCE);
        let selector = given.args.get(SOURCE).cloned().unwrap_or_default();
        let selector = serde_json::from_value(selector).map_err(|cause| wire_err(&label, cause))?;
        let part = eval.evaluate(doc)?;
        Self::of((doc, &part), &selector, &label)
    }
}

fn normals(given: SourceArgs<'_>) -> Result<Option<UvChange>, DomainError> {
    let Some(name) = given.text(NORMALS).filter(|name| *name != REFLECTED) else {
        return Ok(None);
    };
    let found = CHANGES.iter().find(|(it, _)| *it == name);
    let expected = || wire_err(format!("{} {name:?}", given.label(NORMALS)), "a known name");
    found.map(|(_, change)| Some(*change)).ok_or_else(expected)
}

fn placement(doc: &PartDocument, given: SourceArgs<'_>) -> Result<ObjectPlacement, DomainError> {
    let length = |text: &str, label: &str| eval_length_expr_cm(doc, text, label, 0.0);
    let angle = |text: &str, label: &str| {
        let angle = eval_angle_expr_rad(doc, text, label, 0.0)?;
        Ok(angle.to_degrees())
    };
    let scale = |text: &str, label: &str| scale_factor(doc, text, label);
    Ok(ObjectPlacement {
        translation: three(given, TRANSLATION, 0.0, length)?,
        rotation: three(given, ROTATION, 0.0, angle)?,
        scale: three(given, SCALE, 1.0, scale)?,
        mirror: None,
    })
}

/// A number that is not 0. A negative number makes the image of the object.
pub(crate) fn scale_factor(
    doc: &PartDocument,
    text: &str,
    label: &str,
) -> Result<f64, DomainError> {
    let number = doc.parameters().evaluate_expression(text);
    let number = number.map_err(|cause| wire_err(label, cause))?.value;
    let given = format!("{label} {text:?}");
    match number.is_finite() && number != 0.0 {
        true => Ok(number),
        false => Err(wire_err(given, "a scale that is not 0")),
    }
}

/// Three expressions, for X, Y and Z.
pub(crate) fn three(
    given: SourceArgs<'_>,
    key: &str,
    default: f64,
    read: impl Fn(&str, &str) -> Result<f64, DomainError>,
) -> Result<[f64; 3], DomainError> {
    let Some(values) = given.args.get(key).filter(|it| !it.is_null()) else {
        return Ok([default; 3]);
    };
    let label = given.label(key);
    let texts = values.as_array().map(Vec::as_slice);
    let Some([Value::String(x), Value::String(y), Value::String(z)]) = texts else {
        return Err(wire_err(format!("{label} {values}"), "three expressions"));
    };
    Ok([read(x, &label)?, read(y, &label)?, read(z, &label)?])
}

/// The API name of the change that keeps the normals.
pub(super) fn normals_name(change: Option<UvChange>) -> &'static str {
    let found = CHANGES.iter().find(|(_, it)| Some(*it) == change);
    found.map_or(REFLECTED, |(name, _)| name)
}
