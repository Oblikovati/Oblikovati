// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of a Revolve.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        sketch_prism::PrismBoolean,
        sketch_revolve::{SketchRevolveDefinition, SketchRevolveDirection, SketchRevolveError},
        work_geometry::DatumAngle,
    },
    features::{
        feature_args::{body_operation_target, contract_args, datum_angle, profile_args},
        wire_helpers::{json_bool, json_name, wire_err},
    },
    sketch::SketchEntityId,
};
use oblikovati_api::wire::featureargs::{self, Revolve};
use oblikovati_foundation::DomainError;
use serde_json::Value;
use std::f64::consts::TAU;

const ANGLE_TOLERANCE: f64 = crate::tolerances::DIRECTION_TOL;

type Built = Result<SketchRevolveDefinition, DomainError>;

fn build_revolve_def(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
    args: &Revolve,
) -> Built {
    let axis = axis_line(args)?;
    let target = body_operation_target(doc, eval, v, "revolve")?;
    let profile = profile_args(doc, v, axis)?;
    let sweep = RevolveSweep::read(doc, v, args)?;
    let def = SketchRevolveDefinition::new(profile.sketch, profile.selection, sweep.angle)
        .map_err(refused)?;
    let def = with_axis(sweep.apply(def)?, axis)?;
    with_output(def, v, target)?
        .with_thin_feature(profile.thin)
        .map_err(refused)
}

/// Make a Revolve from its contract arguments and the optional `surface` output flag.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Revolve = contract_args(v, featureargs::KIND_REVOLVE)?;
    require_angle_extent(&args)?;
    let def = build_revolve_def(doc, eval, v, &args)?;
    let base = if def.is_surface() {
        "RevolutionSrf"
    } else {
        "Revolution"
    };
    Ok((
        json_name(v, base),
        PartFeatureDefinition::SketchRevolve(Box::new(def)),
    ))
}

fn refused(cause: SketchRevolveError) -> DomainError {
    wire_err("revolve", cause)
}

fn require_angle_extent(args: &Revolve) -> Result<(), DomainError> {
    let geometric = [
        ("extent", !matches!(args.extent.trim(), "" | "angle")),
        ("toFace", !args.to_face.is_empty()),
        ("toFaceGeom", args.to_face_geom.is_some()),
        ("fromFace", !args.from_face.is_empty()),
        ("fromFaceGeom", args.from_face_geom.is_some()),
        ("profileSeed", args.profile_seed.is_some()),
    ];
    match geometric.iter().find(|(_, used)| *used) {
        None => Ok(()),
        Some((key, _)) => Err(wire_err(
            format!("revolve {key}"),
            "an angle extent; a face extent and a profile seed are not available",
        )),
    }
}

/// The axis is a line of the profile sketch; no value selects the only centerline.
fn axis_line(args: &Revolve) -> Result<Option<SketchEntityId>, DomainError> {
    let text = args.axis_ref.trim();
    if args.about_centerline || text.is_empty() {
        return Ok(None);
    }
    let number = text.strip_prefix("entity/").unwrap_or(text);
    let line = number.parse().map(SketchEntityId);
    line.map(Some).map_err(|_| {
        let expected = "entity/<number> of a line in the profile sketch";
        wire_err(format!("revolve axisRef {text:?}"), expected)
    })
}

fn with_axis(def: SketchRevolveDefinition, axis: Option<SketchEntityId>) -> Built {
    match axis {
        Some(line) => def.with_axis(line).map_err(refused),
        None => Ok(def),
    }
}

fn with_output(
    def: SketchRevolveDefinition,
    v: &Value,
    target: Option<(PrismBoolean, Vec<u8>)>,
) -> Built {
    match (json_bool(v, "surface").unwrap_or(false), target) {
        (true, Some((operation, _))) => Err(wire_err(
            format!("revolve operation {operation}"),
            "no operation for a surface output",
        )),
        (surface, None) => Ok(def.with_surface_output(surface)),
        (false, Some((operation, key))) => def.with_boolean_target(operation, key).map_err(refused),
    }
}

/// How far the profile turns to each side.
struct RevolveSweep {
    angle: DatumAngle,
    second: Option<DatumAngle>,
    direction: SketchRevolveDirection,
    full: bool,
}

impl RevolveSweep {
    fn read(doc: &PartDocument, v: &Value, args: &Revolve) -> Result<Self, DomainError> {
        let full = DatumAngle::constant(TAU).map_err(|cause| wire_err("angle", cause))?;
        let given = datum_angle(doc, v, "angle")?;
        let second = datum_angle(doc, v, "angle2")?;
        let angle = given.unwrap_or(full);
        let turn = turn(doc, angle, "angle")?;
        let other = second.map_or(Ok(0.0), |second| self::turn(doc, second, "angle2"))?;
        if turn + other > TAU + ANGLE_TOLERANCE {
            let subject = format!("revolve angles {turn} + {other} rad");
            return Err(wire_err(subject, "not more than one turn"));
        }
        Ok(Self {
            angle,
            second,
            direction: direction(&args.direction)?,
            full: second.is_none()
                && angle.parameter_id().is_none()
                && turn >= TAU - ANGLE_TOLERANCE,
        })
    }

    fn apply(&self, def: SketchRevolveDefinition) -> Built {
        match self.second {
            Some(second) => def.with_asymmetric_angle(second).map_err(refused),
            None if self.full => Ok(def.with_full_turn()),
            None => Ok(def.with_direction(self.direction)),
        }
    }
}

fn turn(doc: &PartDocument, angle: DatumAngle, key: &str) -> Result<f64, DomainError> {
    let radians = angle.resolve(doc.parameters());
    let radians = radians.map_err(|cause| wire_err(key, cause))?;
    if radians > ANGLE_TOLERANCE && radians <= TAU + ANGLE_TOLERANCE {
        return Ok(radians);
    }
    let subject = format!("revolve {key} {} deg", radians.to_degrees());
    Err(wire_err(
        subject,
        "more than 0 deg and not more than 360 deg",
    ))
}

fn direction(text: &str) -> Result<SketchRevolveDirection, DomainError> {
    match text.trim() {
        "" | "positive" => Ok(SketchRevolveDirection::Positive),
        "negative" => Ok(SketchRevolveDirection::Negative),
        "symmetric" => Ok(SketchRevolveDirection::Symmetric),
        other => Err(wire_err(
            format!("revolve direction {other:?}"),
            "positive, negative, or symmetric",
        )),
    }
}
