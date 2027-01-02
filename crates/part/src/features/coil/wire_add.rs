// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Coil (#316, #1883, #4359, #4360).
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_coil::{
            CoilAxisSource, CoilEndTreatment, CoilHandedness, CoilMethod, SketchCoilDefinition,
            SketchCoilRecipe,
        },
        sketch_revolve::RevolveBooleanRecipe,
        work_geometry::{DatumAngle, DatumLength},
    },
    features::{
        add_registry::AddedFeature,
        feature_args::{
            body_operation_target, contract_args, datum_angle, flag_arg, profile_args, tilt_angle,
        },
        wire_helpers::{axis_ref, json_datum_length, json_name, wire_err},
    },
    sketch::SketchEntityId,
};
use oblikovati_api::wire::featureargs::{self, Coil};
use oblikovati_foundation::{Dimension, DomainError};
use serde_json::Value;

/// Make a Coil from its contract arguments and the direction flags.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> AddedFeature {
    let args: Coil = contract_args(v, featureargs::KIND_COIL)?;
    let target = body_operation_target(doc, eval, v, "coil")?;
    let profile = profile_args(doc, v, None)?;
    if profile.thin.is_some() {
        return Err(wire_err("coil thin wall", "closed profile without thin"));
    }
    let recipe = build_coil_recipe(doc, v, &args, profile, target)?;
    let def = SketchCoilDefinition::from_recipe(&recipe).map_err(|c| wire_err("coil", c))?;
    Ok((
        json_name(v, "Coil"),
        PartFeatureDefinition::SketchCoil(Box::new(def)),
    ))
}

struct CoilGeom {
    axis: CoilAxisSource,
    axis_reversed: bool,
    method: CoilMethod,
    taper: crate::feature::work_geometry::DatumAngle,
    handedness: crate::feature::sketch_coil::CoilHandedness,
}

fn parse_coil_geom(doc: &PartDocument, v: &Value, args: &Coil) -> Result<CoilGeom, DomainError> {
    Ok(CoilGeom {
        axis: coil_axis(&args.axis_ref)?,
        axis_reversed: is_axis_reversed(v)?,
        method: coil_method(args)?,
        taper: tilt_angle(doc, v, "taper", "coil")?,
        handedness: handedness(&args.handedness)?,
    })
}

type CoilTarget = Option<(crate::feature::sketch_prism::PrismBoolean, Vec<u8>)>;

fn build_coil_recipe(
    doc: &PartDocument,
    v: &Value,
    args: &Coil,
    profile: crate::features::feature_args::ProfileArgs,
    target: CoilTarget,
) -> Result<SketchCoilRecipe, DomainError> {
    let (start_end, end_end) = coil_ends(doc, v)?;
    let sizing = coil_sizing(doc, v, args)?;
    let g = parse_coil_geom(doc, v, args)?;
    let mut recipe = assemble_coil_recipe((profile, g, sizing));
    recipe.start_end = start_end;
    recipe.end_end = end_end;
    recipe.boolean_target = target.map(|(operation, key)| RevolveBooleanRecipe { operation, key });
    Ok(recipe)
}

type CoilParts = (
    crate::features::feature_args::ProfileArgs,
    CoilGeom,
    CoilSizing,
);

fn assemble_coil_recipe((p, g, (pitch, revolutions, height)): CoilParts) -> SketchCoilRecipe {
    SketchCoilRecipe {
        version: 1,
        sketch: p.sketch,
        selection: p.selection,
        axis: g.axis,
        axis_reversed: g.axis_reversed,
        method: g.method,
        pitch,
        revolutions,
        height,
        taper: g.taper,
        handedness: g.handedness,
        start_end: None,
        end_end: None,
        boolean_target: None,
    }
}

type CoilSizing = (Option<DatumLength>, Option<f64>, Option<DatumLength>);

fn coil_sizing(doc: &PartDocument, v: &Value, args: &Coil) -> Result<CoilSizing, DomainError> {
    Ok((
        positive_length(doc, v, "pitch")?,
        positive_turns(doc, &args.revolutions)?,
        positive_length(doc, v, "height")?,
    ))
}

fn coil_ends(
    doc: &PartDocument,
    v: &Value,
) -> Result<(Option<CoilEndTreatment>, Option<CoilEndTreatment>), DomainError> {
    let start = end_treatment(doc, v, ["startFlatAngle", "startTransitionAngle"])?;
    let end = end_treatment(doc, v, ["endFlatAngle", "endTransitionAngle"])?;
    Ok((start, end))
}

/// Two of pitch, revolutions, and height set the helix; a spiral has no height.
fn coil_method(args: &Coil) -> Result<CoilMethod, DomainError> {
    let given = [&args.pitch, &args.revolutions, &args.height].map(|t| !t.trim().is_empty());
    match args.type_.trim().to_ascii_lowercase().as_str() {
        "spiral" => spiral_method(args, given),
        "" | "helical" => helical_method(given),
        other => Err(wire_err(
            format!("coil type {other:?}"),
            "helical or spiral",
        )),
    }
}

fn spiral_method(args: &Coil, given: [bool; 3]) -> Result<CoilMethod, DomainError> {
    if !args.taper.trim().is_empty() {
        return Err(wire_err(
            format!("coil taper {:?}", args.taper),
            "no taper for a flat spiral",
        ));
    }
    match given {
        [true, true, false] => Ok(CoilMethod::Spiral),
        _ => Err(wire_err(
            "coil spiral",
            "pitch and revolutions, without a height",
        )),
    }
}

fn helical_method(given: [bool; 3]) -> Result<CoilMethod, DomainError> {
    match given {
        [true, true, false] => Ok(CoilMethod::PitchAndRevolution),
        [false, true, true] => Ok(CoilMethod::RevolutionAndHeight),
        [true, false, true] => Ok(CoilMethod::PitchAndHeight),
        _ => Err(wire_err(
            "coil",
            "exactly two of pitch, revolutions, and height",
        )),
    }
}

fn coil_axis(text: &str) -> Result<CoilAxisSource, DomainError> {
    let text = text.trim();
    if let Some(line) = text.strip_prefix("entity/") {
        let line = line.parse().map(SketchEntityId);
        let expected = "entity/<number> of a sketch line";
        let line = line.map_err(|_| wire_err(format!("coil axisRef {text:?}"), expected))?;
        return Ok(CoilAxisSource::SketchLine(line));
    }
    let named = if text.is_empty() {
        "origin/axis/z"
    } else {
        text
    };
    axis_ref(named).map(CoilAxisSource::WorkAxis)
}

/// Each of the three direction arguments turns the axis around one time.
fn is_axis_reversed(v: &Value) -> Result<bool, DomainError> {
    let negative = match v.get("direction") {
        None | Some(Value::Null) => false,
        Some(raw) => match raw.as_str().map(str::trim) {
            Some("" | "positive") => false,
            Some("negative") => true,
            _ => {
                return Err(wire_err(
                    format!("coil direction {raw}"),
                    "positive or negative",
                ));
            }
        },
    };
    Ok(flag_arg(v, "flipDirection", "coil")? ^ flag_arg(v, "axisReversed", "coil")? ^ negative)
}

fn positive_length(
    doc: &PartDocument,
    v: &Value,
    key: &str,
) -> Result<Option<DatumLength>, DomainError> {
    let given = v[key].as_str().unwrap_or_default().trim();
    if given.is_empty() {
        return Ok(None);
    }
    let length = json_datum_length(doc, v, key, 0.0)?;
    let value = length
        .resolve(doc.parameters())
        .map_err(|c| wire_err(key, c))?;
    if value > 0.0 {
        return Ok(Some(length));
    }
    let msg = format!("coil {key} {given:?}");
    Err(wire_err(msg, "a length of more than zero"))
}

fn positive_turns(doc: &PartDocument, text: &str) -> Result<Option<f64>, DomainError> {
    let text = text.trim();
    if text.is_empty() {
        return Ok(None);
    }
    let subject = || format!("coil revolutions {text:?}");
    let turns = doc.parameters().evaluate_expression(text);
    let turns = turns.map_err(|cause| wire_err(subject(), cause))?;
    if turns.dimension == Dimension::Unitless && turns.value > 0.0 {
        return Ok(Some(turns.value));
    }
    Err(wire_err(
        subject(),
        "a number of more than zero without a unit",
    ))
}

fn handedness(text: &str) -> Result<CoilHandedness, DomainError> {
    match text.trim().to_ascii_lowercase().as_str() {
        "" | "right" => Ok(CoilHandedness::Right),
        "left" => Ok(CoilHandedness::Left),
        other => Err(wire_err(
            format!("coil handedness {other:?}"),
            "right or left",
        )),
    }
}

fn end_treatment(
    doc: &PartDocument,
    v: &Value,
    [flat, transition]: [&str; 2],
) -> Result<Option<CoilEndTreatment>, DomainError> {
    let flat_angle = end_angle(doc, v, flat)?;
    let transition_angle = end_angle(doc, v, transition)?;
    if flat_angle.is_none() && transition_angle.is_none() {
        return Ok(None);
    }
    let none = DatumAngle::constant(0.0).map_err(|cause| wire_err("coil end", cause))?;
    Ok(Some(CoilEndTreatment {
        flat_angle: flat_angle.unwrap_or(none),
        transition_angle: transition_angle.unwrap_or(none),
    }))
}

fn end_angle(doc: &PartDocument, v: &Value, key: &str) -> Result<Option<DatumAngle>, DomainError> {
    let Some(angle) = datum_angle(doc, v, key)? else {
        return Ok(None);
    };
    let radians = resolved(doc, angle, key)?;
    if radians >= 0.0 {
        return Ok(Some(angle));
    }
    let subject = format!("coil {key} {} deg", radians.to_degrees());
    Err(wire_err(subject, "an angle of zero or more"))
}

fn resolved(doc: &PartDocument, angle: DatumAngle, key: &str) -> Result<f64, DomainError> {
    let radians = angle.resolve(doc.parameters());
    radians.map_err(|cause| wire_err(format!("coil {key}"), cause))
}
