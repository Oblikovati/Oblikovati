// SPDX-License-Identifier: GPL-2.0-only
//! Read the `features.add` arguments of Move Bodies.
use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        move_body::{MoveBodyDefinition, MoveBodyOperation},
        part::PartFeatureDefinition,
        work_geometry::DatumLength,
    },
    features::{
        feature_args::{contract_args, datum_angle, datum_length, require_unused, vector_arg},
        wire_helpers::{dto::body_key_in_evaluated, json_name, wire_err},
    },
};
use oblikovati_api::wire::featureargs::{self, MoveBody, MoveBodyOp};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Make a Move Bodies feature from its contract arguments.
pub(crate) fn wire_add(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    v: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: MoveBody = contract_args(v, featureargs::KIND_MOVE_BODY)?;
    let body = body_key_in_evaluated(&eval.evaluate(doc)?, args.body_index, "bodyIndex")?;
    let steps = match args.operations.unwrap_or_default() {
        steps if steps.is_empty() => vec![single_translation(args.translation)?],
        steps => motion_steps(doc, v, steps)?,
    };
    let def = MoveBodyDefinition::new(body, steps).map_err(|cause| wire_err("moveBody", cause))?;
    let name = json_name(v, "Move");
    Ok((name, PartFeatureDefinition::MoveBody(Box::new(def))))
}

fn single_translation(translation: Option<Vec<f64>>) -> Result<MoveBodyOperation, DomainError> {
    let by = vector_arg(translation, "moveBody translation")?;
    let expected = "a translation [x, y, z] in cm, or a list of operations";
    let by = by.ok_or_else(|| wire_err("moveBody", expected))?;
    Ok(MoveBodyOperation::Translation(
        by.map(DatumLength::Constant),
    ))
}

/// The list of operations replaces `translation`.
fn motion_steps(
    doc: &PartDocument,
    v: &Value,
    steps: Vec<MoveBodyOp>,
) -> Result<Vec<MoveBodyOperation>, DomainError> {
    require_unused(v, &["translation"], "moveBody with operations:")?;
    let numbered = steps.into_iter().enumerate();
    numbered
        .map(|(index, step)| {
            let subject = format!("moveBody operations[{index}]");
            motion_step(doc, &v["operations"][index], step, &subject)
        })
        .collect()
}

fn required_vector(
    given: Option<Vec<f64>>,
    subject: &str,
    key: &str,
) -> Result<[f64; 3], DomainError> {
    let label = format!("{subject} {key}");
    vector_arg(given, &label)?.ok_or_else(|| wire_err(label, "three components"))
}

fn along_ray_step(
    doc: &PartDocument,
    raw: &Value,
    step: MoveBodyOp,
    subject: &str,
) -> Result<MoveBodyOperation, DomainError> {
    require_unused(raw, &["x", "y", "z", "point", "angle"], subject)?;
    let distance = datum_length(doc, raw, "dist")?
        .ok_or_else(|| wire_err(format!("{subject} dist"), "a value"))?;
    Ok(MoveBodyOperation::AlongRay {
        direction: required_vector(step.dir, subject, "dir")?,
        distance,
    })
}

fn rotate_about_line_step(
    doc: &PartDocument,
    raw: &Value,
    step: MoveBodyOp,
    subject: &str,
) -> Result<MoveBodyOperation, DomainError> {
    require_unused(raw, &["x", "y", "z", "dist"], subject)?;
    let angle = datum_angle(doc, raw, "angle")?
        .ok_or_else(|| wire_err(format!("{subject} angle"), "a value"))?;
    Ok(MoveBodyOperation::Rotation {
        origin: required_vector(step.point, subject, "point")?.map(DatumLength::Constant),
        direction: required_vector(step.dir, subject, "dir")?,
        angle,
    })
}

fn motion_step(
    doc: &PartDocument,
    raw: &Value,
    step: MoveBodyOp,
    subject: &str,
) -> Result<MoveBodyOperation, DomainError> {
    match step.type_.as_str() {
        "freeDrag" => {
            require_unused(raw, &["dir", "dist", "point", "angle"], subject)?;
            free_drag(doc, raw)
        }
        "alongRay" => along_ray_step(doc, raw, step, subject),
        "rotateAboutLine" => rotate_about_line_step(doc, raw, step, subject),
        other => Err(wire_err(
            format!("{subject} type {other:?}"),
            "freeDrag, alongRay, or rotateAboutLine",
        )),
    }
}

fn free_drag(doc: &PartDocument, raw: &Value) -> Result<MoveBodyOperation, DomainError> {
    let mut by = [DatumLength::Constant(0.0); 3];
    for (slot, key) in by.iter_mut().zip(["x", "y", "z"]) {
        *slot = datum_length(doc, raw, key)?.unwrap_or(*slot);
    }
    Ok(MoveBodyOperation::Translation(by))
}
