// SPDX-License-Identifier: GPL-2.0-only
//! The options of a surface offset in a request.
use super::{
    super::source_args::SourceArgs, CORNERS, DEGREES, EDGE_ACCURACY, EXPLICIT, FIRST_DEGREE,
    FIRST_SPANS, FLIPS, MIN_SPAN, MODE, MODES, SHRINK, SPANS, STRUCTURE, TOLERANCE,
};
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::surfacing_feature::offset_operation,
    features::{
        add_registry::AddedFeature,
        panel_edit::same_number,
        wire_helpers::wire_err,
        wire_surfacing_refs::{
            eval_length_expr, finalize_with_refs, live_sources, single_body_refs,
        },
        wire_surfacing_selected::selected_surfaces,
    },
    surfacing::advanced_ops::{LEAST_SPAN_CM, OffsetMode, OffsetRecipe},
};
use oblikovati_api::wire::featureargs::{KIND_SURFACE_OFFSET, SurfaceOffset};
use oblikovati_foundation::DomainError;
use serde_json::Value;
use std::{fmt::Display, ops::RangeInclusive};

const MM_PER_CM: f64 = 10.0;
/// The limits and the first value of the contract, in cm.
const TOLERANCES: RangeInclusive<f64> = 1.0e-5..=1.0; // tol:surface-fit — 0.0001 to 10 mm
const SPAN_LENGTHS: RangeInclusive<f64> = LEAST_SPAN_CM..=100.0;
const FIRST_SIZE: f64 = 0.01;
const MAX_DISTANCE: f64 = 100.0;
/// The options that an offset with a distance for each corner does not have.
const OTHER_OPTIONS: &[&str] = &[
    MODE,
    TOLERANCE,
    MIN_SPAN,
    STRUCTURE,
    FLIPS,
    SHRINK,
    EDGE_ACCURACY,
];
const DEGREE_LIMITS: RangeInclusive<usize> = 1..=11;
const SPAN_LIMITS: RangeInclusive<usize> = 1..=100;

/// Make a surface offset from the arguments of `features.add`.
///
/// Example: `add_surface_offset(doc, eval, &json!({ "surfaceKeys": [key], "distance": "1 mm" }))?;`
pub(crate) fn add_surface_offset(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    args: &Value,
) -> AddedFeature {
    let typed = serde_json::from_value::<SurfaceOffset>(args.clone()).map_err(refuse)?;
    let recipe = read_recipe(doc, args)?;
    let distance = read_distance(doc, &typed.distance, &recipe)?;
    let selected = selected_surfaces(doc, eval, args, 1, KIND_SURFACE_OFFSET)?.remove(0);
    let source = selected.geom_ref;
    let source = source.ok_or_else(|| refuse("a referenced surface"))?;
    let (sources, before) = (live_sources(doc, eval, [&source])?, doc.first_rolled_back());
    let made = offset_operation(&sources, &source, before, (distance, recipe));
    let refs = single_body_refs(Some(source));
    finalize_with_refs(doc, KIND_SURFACE_OFFSET, made.map_err(refuse)?, refs)
}

fn refuse(cause: impl Display) -> DomainError {
    wire_err(KIND_SURFACE_OFFSET, cause)
}

/// The one distance, which is zero when each corner has its own.
fn read_distance(
    doc: &PartDocument,
    text: &str,
    recipe: &OffsetRecipe,
) -> Result<f64, DomainError> {
    let label = "surfaceOffset.distance";
    if recipe.corners.is_some() && text.is_empty() {
        return Ok(0.0);
    }
    let distance = eval_length_expr(doc, text, label)?;
    match recipe.corners {
        Some(_) if distance == 0.0 => Ok(distance),
        Some(_) => Err(wire_err(
            format!("{label} {text:?}"),
            format!("0 mm with {CORNERS}"),
        )),
        None => check_distances(label, &[distance]).map(|()| distance),
    }
}

fn check_distances(label: &str, distances: &[f64]) -> Result<(), DomainError> {
    let subject = || format!("{label} {:?} cm", distances);
    if distances
        .iter()
        .any(|distance| distance.abs() > MAX_DISTANCE)
    {
        return Err(wire_err(subject(), "lengths from -1000 to 1000 mm"));
    }
    match distances.iter().all(|distance| *distance == 0.0) {
        true => Err(wire_err(subject(), "Offset distance must be non-zero")),
        false => Ok(()),
    }
}

/// The distances at the four corners. An option of the other offsets has no effect with them.
fn read_corners(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<Option<[f64; 4]>, DomainError> {
    let given = source.args.get(CORNERS).filter(|given| !given.is_null());
    let Some(given) = given else {
        return Ok(None);
    };
    let label = source.label(CORNERS);
    let texts: [String; 4] = serde_json::from_value(given.clone())
        .map_err(|_| wire_err(format!("{label} {given}"), "four lengths"))?;
    let mut distances = [0.0; 4];
    for (distance, text) in distances.iter_mut().zip(&texts) {
        *distance = eval_length_expr(doc, text, &label)?;
    }
    check_distances(&label, &distances)?;
    Ok(Some(distances))
}

/// The options of the request `args`.
///
/// A request without a mode and without its sizes gives the offset from before the modes, which is
/// more accurate than the first tolerance of the contract.
fn read_recipe(doc: &PartDocument, args: &Value) -> Result<OffsetRecipe, DomainError> {
    let source = SourceArgs {
        args,
        kind: KIND_SURFACE_OFFSET,
    };
    let corners = read_corners(doc, source)?;
    if corners.is_some() {
        refuse_given(source, OTHER_OPTIONS, &format!("no value with {CORNERS}"))?;
    }
    Ok(OffsetRecipe {
        corners,
        mode: read_mode(doc, source)?,
        flipped: read_flip(source)?,
        full_surface: !source.switch(SHRINK, true)?,
        edge_accuracy: source.switch(EDGE_ACCURACY, false)?,
    })
}

fn read_mode(
    doc: &PartDocument,
    source: SourceArgs<'_>,
) -> Result<Option<OffsetMode>, DomainError> {
    let given = |key: &str| source.args.get(key).is_some_and(|value| !value.is_null());
    let name = source.choice_or_first(MODE, MODES)?;
    refuse_unused(source, name)?;
    Ok(OffsetRecipe::stored(match name {
        "cvOffset" => OffsetMode::CvOffset,
        "explicit" => read_structure(source)?,
        "original" => OffsetMode::Original,
        _ if ![MODE, TOLERANCE, MIN_SPAN].into_iter().any(given) => return Ok(None),
        _ => OffsetMode::Automatic {
            tolerance: size_in(doc, source, TOLERANCE, TOLERANCES)?,
            min_span: size_in(doc, source, MIN_SPAN, SPAN_LENGTHS)?,
        },
    }))
}

/// An argument that the mode does not read is not ignored.
fn refuse_unused(source: SourceArgs<'_>, mode: &str) -> Result<(), DomainError> {
    let unused: &[&str] = match mode {
        "automatic" => &[STRUCTURE],
        "explicit" => &[TOLERANCE, MIN_SPAN],
        _ => &[TOLERANCE, MIN_SPAN, STRUCTURE],
    };
    refuse_given(source, unused, &format!("no value with {MODE} {mode:?}"))
}

fn refuse_given(source: SourceArgs<'_>, keys: &[&str], expected: &str) -> Result<(), DomainError> {
    let is_given = |key: &&&str| source.args.get(**key).is_some_and(|value| !value.is_null());
    match keys.iter().find(is_given) {
        None => Ok(()),
        Some(key) => Err(wire_err(
            format!("{} {}", source.label(key), source.args[*key]),
            expected,
        )),
    }
}

fn size_in(
    doc: &PartDocument,
    source: SourceArgs<'_>,
    key: &str,
    limits: RangeInclusive<f64>,
) -> Result<f64, DomainError> {
    let size = source.length_or(doc, key, FIRST_SIZE)?;
    let is_end = |end: &f64| same_number(size / end, 1.0);
    if limits.contains(&size) || is_end(limits.start()) || is_end(limits.end()) {
        return Ok(size);
    }
    let [low, high, given] = [*limits.start(), *limits.end(), size].map(|cm| cm * MM_PER_CM);
    Err(wire_err(
        format!("{} {given} mm", source.label(key)),
        format!("a length from {low} to {high} mm"),
    ))
}

fn read_structure(source: SourceArgs<'_>) -> Result<OffsetMode, DomainError> {
    let none = Value::Null;
    let structure = SourceArgs {
        args: source.args.get(STRUCTURE).unwrap_or(&none),
        kind: "surfaceOffset.structure",
    };
    refuse_other_fields(structure)?;
    let pair = |keys: [&str; 2], first, limits: RangeInclusive<usize>| {
        let [u, v] = keys.map(|key| count_in(structure, key, first, &limits));
        Ok::<_, DomainError>([u?, v?])
    };
    Ok(OffsetMode::Explicit {
        degrees: pair(DEGREES, FIRST_DEGREE, DEGREE_LIMITS)?,
        spans: pair(SPANS, FIRST_SPANS, SPAN_LIMITS)?,
    })
}

/// The contract shares the structure with other tools, and has more fields than an offset uses.
fn refuse_other_fields(structure: SourceArgs<'_>) -> Result<(), DomainError> {
    let is_used = |key: &str| key == EXPLICIT || DEGREES.contains(&key) || SPANS.contains(&key);
    let has_effect = |value: &Value| match value {
        Value::Null | Value::Bool(false) => false,
        Value::Number(number) => number.as_f64() != Some(0.0),
        Value::String(text) => !text.is_empty(),
        _ => true,
    };
    let given = structure.args.as_object().into_iter().flatten();
    let mut others = given.filter(|(key, value)| !is_used(key) && has_effect(value));
    match others.next() {
        None => Ok(()),
        Some((key, value)) => Err(wire_err(
            format!("{} {value}", structure.label(key)),
            format!("only {DEGREES:?} and {SPANS:?} for a surface offset"),
        )),
    }
}

/// Zero is the automatic count of the contract, which is the first value here.
fn count_in(
    source: SourceArgs<'_>,
    key: &str,
    first: usize,
    limits: &RangeInclusive<usize>,
) -> Result<usize, DomainError> {
    match source.count(key, 0)? {
        0 => Ok(first),
        count if limits.contains(&count) => Ok(count),
        count => Err(wire_err(
            format!("{} {count}", source.label(key)),
            format!("a whole number from {} to {}", limits.start(), limits.end()),
        )),
    }
}

/// The side of the one surface that this tool offsets.
fn read_flip(source: SourceArgs<'_>) -> Result<bool, DomainError> {
    let given = source.args.get(FLIPS).cloned().unwrap_or(Value::Null);
    let subject = || format!("{} {given}", source.label(FLIPS));
    let sides = serde_json::from_value::<Option<Vec<bool>>>(given.clone());
    let sides = sides.map_err(|cause| wire_err(subject(), cause))?;
    match sides.as_deref() {
        None | Some([]) => Ok(false),
        Some([side]) => Ok(*side),
        Some(_) => Err(wire_err(subject(), "one side for the one surface")),
    }
}
