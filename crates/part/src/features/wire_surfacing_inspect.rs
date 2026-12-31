// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F08 diagnostic shading and surface differential/curvature evaluation (#4255).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::{decode_hex_bytes, wire_err},
    },
    kernel::NamedSolid,
};
use oblikovati_api::wire::{
    DiagnosticShadingArgs, DiagnosticShadingResult, FACE_EVAL_CURVATURE, FACE_EVAL_POINT_AT_PARAM,
    FACE_EVAL_SECOND_DERIVATIVES, FaceCurvatureSample as WireFaceCurvatureSample, FaceEvaluateArgs,
    FaceEvaluateResult, FaceSecondDerivativeSample as WireFaceSecondDerivativeSample,
    METHOD_BODY_FACE_EVALUATE, METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
};
use oblikovati_foundation::DomainError;

const VALID_SHADING_MODES: [&str; 6] = [
    "off",
    "zebra",
    "isophotes",
    "gaussianCurvature",
    "meanCurvature",
    "draft",
];

const CURVATURE_MODES: [&str; 2] = ["gaussianCurvature", "meanCurvature"];

/// Dispatch `inspect.setDiagnosticShading` and `body.faceEvaluate` against a live [`PartDocument`].
pub(super) fn try_dispatch_inspect(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_INSPECT_SET_DIAGNOSTIC_SHADING => handle_set_diagnostic_shading(doc, json),
        METHOD_BODY_FACE_EVALUATE => handle_face_evaluate(doc, eval, json),
        _ => return None,
    })
}

fn handle_set_diagnostic_shading(
    doc: &mut PartDocument,
    json: &str,
) -> Result<String, DomainError> {
    let args: DiagnosticShadingArgs = decode_json(METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, json)?;
    let mode = validate_shading_args(&args)?.to_owned();
    let active = mode != "off";
    doc.set_diagnostic_shading(DiagnosticShadingArgs {
        mode: mode.clone(),
        ..args
    });
    encode_json(&DiagnosticShadingResult { mode, active })
}

fn validate_shading_args(args: &DiagnosticShadingArgs) -> Result<&str, DomainError> {
    let mode = args.mode.trim();
    if !VALID_SHADING_MODES.contains(&mode) {
        return Err(wire_err(
            "inspect.setDiagnosticShading mode",
            format!("one of {VALID_SHADING_MODES:?}, got {mode:?}"),
        ));
    }
    if args.stripe_count < 0 {
        return Err(wire_err(
            "inspect.setDiagnosticShading stripeCount",
            format!("non-negative count, got {}", args.stripe_count),
        ));
    }
    refuse_unused_shading_options(args)?;
    validate_value_range(args)?;
    validate_optional_vec3(args.pull_direction.as_deref(), "pullDirection")?;
    Ok(mode)
}

/// The picture colors the whole part in one way, thus an option for less has no effect (#4423).
fn refuse_unused_shading_options(args: &DiagnosticShadingArgs) -> Result<(), DomainError> {
    let has_range = CURVATURE_MODES.contains(&args.mode.trim());
    let chosen = |keys: &Option<Vec<String>>| keys.as_ref().is_some_and(|keys| !keys.is_empty());
    let unused = [
        ("bodyKeys", chosen(&args.body_keys)),
        ("faceKeys", chosen(&args.face_keys)),
        ("stripeDirection", args.stripe_direction.is_some()),
        ("minValue", !has_range && args.min_value.is_some()),
        ("maxValue", !has_range && args.max_value.is_some()),
    ];
    let set = unused.iter().filter(|(_, is_set)| *is_set);
    let names: Vec<_> = set.map(|(name, _)| *name).collect();
    match names.as_slice() {
        [] => Ok(()),
        names => Err(wire_err(
            "inspect.setDiagnosticShading",
            format!("no {}: this version cannot show it", names.join(", ")),
        )),
    }
}

/// The curvatures with the first and the last color. The two values come together.
fn validate_value_range(args: &DiagnosticShadingArgs) -> Result<(), DomainError> {
    let ends = [&args.min_value, &args.max_value].map(|end| end.as_deref().copied());
    match ends {
        [None, None] => Ok(()),
        [Some(least), Some(greatest)] if least < greatest => Ok(()),
        _ => Err(wire_err(
            "inspect.setDiagnosticShading minValue and maxValue",
            format!("a minValue that is less than the maxValue, got {ends:?}"),
        )),
    }
}

fn validate_optional_vec3(raw: Option<&[f64]>, label: &str) -> Result<(), DomainError> {
    let Some(vals) = raw.filter(|v| !v.is_empty()) else {
        return Ok(());
    };
    if vals.len() != 3 || vals.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(label, format!("3 finite numbers, got {vals:?}")));
    }
    let norm_sq = vals[0] * vals[0] + vals[1] * vals[1] + vals[2] * vals[2];
    let min_norm_sq = crate::tolerances::SINGULARITY_TOL * crate::tolerances::SINGULARITY_TOL;
    if norm_sq <= min_norm_sq {
        return Err(wire_err(label, "non-zero direction vector"));
    }
    Ok(())
}

fn handle_face_evaluate(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: FaceEvaluateArgs = decode_json(METHOD_BODY_FACE_EVALUATE, json)?;
    let evaluated = eval.evaluate(doc)?;
    let body_key = (!args.body_key.trim().is_empty()).then_some(args.body_key.as_str());
    let solid = resolve_body(&evaluated, args.body_index, body_key)?;
    let face_key = resolve_face_key(solid, &evaluated, &args.face_key)?;
    let mode = match args.mode.trim() {
        "" => FACE_EVAL_POINT_AT_PARAM,
        other => other,
    };
    let inputs = args.inputs.as_deref().unwrap_or_default();
    let result = evaluate_face_mode(solid, &evaluated, &face_key, mode, inputs)?;
    encode_json(&result)
}

fn evaluate_face_mode(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    face_key: &str,
    mode: &str,
    inputs: &[f64],
) -> Result<FaceEvaluateResult, DomainError> {
    if matches!(mode, FACE_EVAL_CURVATURE | FACE_EVAL_SECOND_DERIVATIVES) {
        return evaluate_face_differential(solid, evaluated, face_key, mode, inputs);
    }
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    solid
        .body_face_evaluate(scope, guid, face_key, mode, inputs)
        .map_err(|e| wire_err(METHOD_BODY_FACE_EVALUATE, e))
}

fn evaluate_face_differential(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    face_key: &str,
    mode: &str,
    inputs: &[f64],
) -> Result<FaceEvaluateResult, DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let diff = solid
        .body_face_evaluate_differential(scope, guid, face_key, mode, inputs)
        .map_err(|e| wire_err(METHOD_BODY_FACE_EVALUATE, e))?;
    Ok(differential_to_result(diff))
}

fn differential_to_result(diff: crate::kernel::FaceDifferentialOutput) -> FaceEvaluateResult {
    FaceEvaluateResult {
        points: diff.points,
        normals: diff.normals,
        u_tangents: diff.u_tangents,
        v_tangents: diff.v_tangents,
        u_vs: None,
        curvature: diff.curvature.map(map_curvature_samples),
        second_derivatives: diff.second_derivatives.map(map_second_derivative_samples),
        param_range: Some(diff.param_range),
    }
}

fn map_curvature_samples(
    samples: Vec<crate::kernel::FaceCurvatureSample>,
) -> Vec<WireFaceCurvatureSample> {
    samples
        .into_iter()
        .map(|s| WireFaceCurvatureSample {
            k1: s.k1,
            k2: s.k2,
            dir1: s.dir1,
            dir2: s.dir2,
            gaussian: s.gaussian,
            mean: s.mean,
        })
        .collect()
}

fn map_second_derivative_samples(
    samples: Vec<crate::kernel::FaceSecondDerivativeSample>,
) -> Vec<WireFaceSecondDerivativeSample> {
    samples
        .into_iter()
        .map(|s| WireFaceSecondDerivativeSample {
            duu: s.duu,
            duv: s.duv,
            dvv: s.dvv,
        })
        .collect()
}

pub(super) fn resolve_body<'a>(
    evaluated: &'a EvaluatedPart,
    body_index: i64,
    body_key: Option<&str>,
) -> Result<&'a NamedSolid, DomainError> {
    let bodies: Vec<&NamedSolid> = evaluated
        .evaluation()
        .ordered_body_slots()
        .map(|(_, s)| s)
        .collect();
    if let Some(raw_key) = body_key.map(str::trim).filter(|k| !k.is_empty()) {
        return find_body_by_key(&bodies, evaluated, raw_key);
    }
    let idx = usize::try_from(body_index)
        .map_err(|_| wire_err("bodyIndex", format!("non-negative index, got {body_index}")))?;
    bodies
        .get(idx)
        .copied()
        .ok_or_else(|| wire_err("bodyIndex", format!("existing body index {idx}")))
}

fn find_body_by_key<'a>(
    bodies: &[&'a NamedSolid],
    evaluated: &EvaluatedPart,
    raw_key: &str,
) -> Result<&'a NamedSolid, DomainError> {
    let target = decode_hex_bytes("bodyKey", raw_key)?;
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    bodies
        .iter()
        .copied()
        .find(|solid| solid.body_reference_key(scope, guid).ok() == Some(target.as_slice()))
        .ok_or_else(|| wire_err("bodyKey", format!("existing body {raw_key:?}")))
}

fn resolve_face_key(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    face_key: &str,
) -> Result<String, DomainError> {
    if !face_key.trim().is_empty() {
        return Ok(face_key.to_owned());
    }
    solid
        .face_wire_key_at(evaluated.scope(), evaluated.document_guid(), 0)
        .map_err(|e| wire_err("faceKey", e))
}
