// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F08 diagnostic shading and surface differential/curvature evaluation (#4255).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_ext::{decode_hex_key, decode_json, encode_json},
        wire_helpers::wire_err,
    },
    kernel::NamedSolid,
};
use oblikovati_api::wire::{
    DiagnosticShadingArgs, DiagnosticShadingResult, FACE_EVAL_CURVATURE, FACE_EVAL_POINT_AT_PARAM,
    FACE_EVAL_SECOND_DERIVATIVES, FaceCurvatureSample as WireFaceCurvatureSample,
    FaceEvaluateResult, FaceSecondDerivativeSample as WireFaceSecondDerivativeSample,
    METHOD_BODY_FACE_EVALUATE, METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
};
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};

const VALID_SHADING_MODES: [&str; 7] = [
    "off",
    "zebra",
    "isophotes",
    "gaussianCurvature",
    "meanCurvature",
    "minRadius",
    "draft",
];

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
    validate_optional_vec3(args.stripe_direction.as_deref(), "stripeDirection")?;
    validate_optional_vec3(args.pull_direction.as_deref(), "pullDirection")?;
    doc.set_diagnostic_shading(DiagnosticShadingArgs {
        mode: mode.to_owned(),
        ..args
    });
    encode_json(&DiagnosticShadingResult {
        mode: mode.to_owned(),
        active: mode != "off",
    })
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
    let args: FaceEvaluateRequest = decode_json(METHOD_BODY_FACE_EVALUATE, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, args.body_key.as_deref())?;
    let face_key = resolve_face_key(solid, &evaluated, &args)?;
    let mode = args
        .mode
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or(FACE_EVAL_POINT_AT_PARAM);
    let inputs = resolve_inputs(&args);
    let response = evaluate_face_mode(solid, &evaluated, &face_key, mode, &inputs)?;
    encode_json(&response)
}

fn evaluate_face_mode(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    face_key: &str,
    mode: &str,
    inputs: &[f64],
) -> Result<FaceEvaluateResponse, DomainError> {
    if matches!(mode, FACE_EVAL_CURVATURE | FACE_EVAL_SECOND_DERIVATIVES) {
        return evaluate_face_differential(solid, evaluated, face_key, mode, inputs);
    }
    let result = solid
        .body_face_evaluate(
            evaluated.scope(),
            evaluated.document_guid(),
            face_key,
            mode,
            inputs,
        )
        .map_err(|e| wire_err(METHOD_BODY_FACE_EVALUATE, e))?;
    let point = first_vec3(result.points.as_deref());
    let normal = first_vec3(result.normals.as_deref());
    Ok(FaceEvaluateResponse {
        result,
        point,
        normal,
    })
}

fn evaluate_face_differential(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    face_key: &str,
    mode: &str,
    inputs: &[f64],
) -> Result<FaceEvaluateResponse, DomainError> {
    let diff = solid
        .body_face_evaluate_differential(
            evaluated.scope(),
            evaluated.document_guid(),
            face_key,
            mode,
            inputs,
        )
        .map_err(|e| wire_err(METHOD_BODY_FACE_EVALUATE, e))?;
    let point = first_vec3(diff.points.as_deref());
    let normal = first_vec3(diff.normals.as_deref());
    let curvature = diff.curvature.map(map_curvature_samples);
    let second_derivatives = diff.second_derivatives.map(map_second_derivative_samples);
    Ok(FaceEvaluateResponse {
        result: FaceEvaluateResult {
            points: diff.points,
            normals: diff.normals,
            u_tangents: diff.u_tangents,
            v_tangents: diff.v_tangents,
            u_vs: None,
            curvature,
            second_derivatives,
            param_range: Some(diff.param_range),
        },
        point,
        normal,
    })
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
        let target = decode_hex_key(raw_key)?;
        for solid in &bodies {
            if solid
                .body_reference_key(evaluated.scope(), evaluated.document_guid())
                .ok()
                == Some(target.as_slice())
            {
                return Ok(solid);
            }
        }
        return Err(wire_err("bodyKey", format!("existing body {raw_key:?}")));
    }
    let idx = usize::try_from(body_index)
        .map_err(|_| wire_err("bodyIndex", format!("non-negative index, got {body_index}")))?;
    bodies
        .get(idx)
        .copied()
        .ok_or_else(|| wire_err("bodyIndex", format!("existing body index {idx}")))
}

fn resolve_face_key(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &FaceEvaluateRequest,
) -> Result<String, DomainError> {
    if !args.face_key.trim().is_empty() {
        return Ok(args.face_key.clone());
    }
    let idx = args.face_index.unwrap_or(0);
    solid
        .face_wire_key_at(evaluated.scope(), evaluated.document_guid(), idx)
        .map_err(|e| wire_err("faceIndex", e))
}

fn resolve_inputs(args: &FaceEvaluateRequest) -> Vec<f64> {
    if let Some(vals) = &args.inputs
        && !vals.is_empty()
    {
        return vals.clone();
    }
    if let (Some(u), Some(v)) = (args.u, args.v) {
        return vec![u, v];
    }
    if let Some([u, v]) = args.uv {
        return vec![u, v];
    }
    if let Some([x, y, z]) = args.point {
        return vec![x, y, z];
    }
    Vec::new()
}

fn first_vec3(vals: Option<&[f64]>) -> Option<[f64; 3]> {
    vals.filter(|s| s.len() >= 3).map(|s| [s[0], s[1], s[2]])
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct FaceEvaluateRequest {
    #[serde(default)]
    body_index: i64,
    #[serde(default)]
    body_key: Option<String>,
    #[serde(default)]
    face_key: String,
    #[serde(default)]
    face_index: Option<usize>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    inputs: Option<Vec<f64>>,
    #[serde(default)]
    u: Option<f64>,
    #[serde(default)]
    v: Option<f64>,
    #[serde(default)]
    uv: Option<[f64; 2]>,
    #[serde(default)]
    point: Option<[f64; 3]>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct FaceEvaluateResponse {
    #[serde(flatten)]
    result: FaceEvaluateResult,
    #[serde(skip_serializing_if = "Option::is_none")]
    point: Option<[f64; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    normal: Option<[f64; 3]>,
}
