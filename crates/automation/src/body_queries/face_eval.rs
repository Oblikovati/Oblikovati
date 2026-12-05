// SPDX-License-Identifier: GPL-2.0-only
//! Flexible request/response handling for `body.faceEvaluate` (B5, G2, #4249, #4256):
//! supports `bodyKey`, `faceIndex` fallback, default `"pointAtParam"` mode, `u`/`v`/`uv`/`point`
//! shorthand inputs, midpoint evaluation when inputs are omitted, top-level `point`/`normal`,
//! and differential `curvature` / `secondDerivatives` modes.

use oblikovati_api::wire::{FACE_EVAL_POINT_AT_PARAM, FaceEvaluateResult};
use oblikovati_martensite::{
    FACE_EVAL_CURVATURE, FACE_EVAL_SECOND_DERIVATIVES, FaceCurvatureSample,
    FaceSecondDerivativeSample, NamedSolid,
};
use oblikovati_model::{history::DocumentEditHistory, identity::DocumentGuid};
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FaceEvaluateRequest {
    #[serde(default)]
    pub(super) body_index: i64,
    #[serde(default)]
    pub(super) body_key: Option<String>,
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
struct WireFaceCurvatureSample {
    k1: f64,
    k2: f64,
    dir1: [f64; 3],
    dir2: [f64; 3],
    gaussian: f64,
    mean: f64,
}

impl From<FaceCurvatureSample> for WireFaceCurvatureSample {
    fn from(s: FaceCurvatureSample) -> Self {
        Self {
            k1: s.k1,
            k2: s.k2,
            dir1: s.dir1,
            dir2: s.dir2,
            gaussian: s.gaussian,
            mean: s.mean,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WireFaceSecondDerivativeSample {
    duu: [f64; 3],
    duv: [f64; 3],
    dvv: [f64; 3],
}

impl From<FaceSecondDerivativeSample> for WireFaceSecondDerivativeSample {
    fn from(s: FaceSecondDerivativeSample) -> Self {
        Self {
            duu: s.duu,
            duv: s.duv,
            dvv: s.dvv,
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FaceEvaluateResponse {
    #[serde(flatten)]
    result: FaceEvaluateResult,
    #[serde(skip_serializing_if = "Option::is_none")]
    curvature: Option<Vec<WireFaceCurvatureSample>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    second_derivatives: Option<Vec<WireFaceSecondDerivativeSample>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    point: Option<[f64; 3]>,
    #[serde(skip_serializing_if = "Option::is_none")]
    normal: Option<[f64; 3]>,
}

pub(super) fn evaluate_face(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    args: &FaceEvaluateRequest,
) -> Result<FaceEvaluateResponse, String> {
    let resolved_key = if !args.face_key.trim().is_empty() {
        args.face_key.clone()
    } else if let Some(idx) = args.face_index {
        body.face_wire_key_at(history, guid, idx)?
    } else {
        args.face_key.clone()
    };
    let mode = args
        .mode
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or(FACE_EVAL_POINT_AT_PARAM);
    let inputs = resolve_inputs(args);
    if matches!(mode, FACE_EVAL_CURVATURE | FACE_EVAL_SECOND_DERIVATIVES) {
        let diff = body.body_face_evaluate_differential(
            history,
            guid,
            &resolved_key,
            mode,
            &inputs,
        )?;
        let point = diff
            .points
            .as_deref()
            .filter(|pts| pts.len() >= 3)
            .map(|pts| [pts[0], pts[1], pts[2]]);
        let normal = diff
            .normals
            .as_deref()
            .filter(|ns| ns.len() >= 3)
            .map(|ns| [ns[0], ns[1], ns[2]]);
        return Ok(FaceEvaluateResponse {
            result: FaceEvaluateResult {
                points: diff.points,
                normals: diff.normals,
                u_tangents: diff.u_tangents,
                v_tangents: diff.v_tangents,
                u_vs: None,
                param_range: Some(diff.param_range),
            },
            curvature: diff
                .curvature
                .map(|v| v.into_iter().map(Into::into).collect()),
            second_derivatives: diff
                .second_derivatives
                .map(|v| v.into_iter().map(Into::into).collect()),
            point,
            normal,
        });
    }
    let result = body.body_face_evaluate(history, guid, &resolved_key, mode, &inputs)?;
    let point = result
        .points
        .as_deref()
        .filter(|pts| pts.len() >= 3)
        .map(|pts| [pts[0], pts[1], pts[2]]);
    let normal = result
        .normals
        .as_deref()
        .filter(|ns| ns.len() >= 3)
        .map(|ns| [ns[0], ns[1], ns[2]]);
    Ok(FaceEvaluateResponse {
        result,
        curvature: None,
        second_derivatives: None,
        point,
        normal,
    })
}

fn resolve_inputs(args: &FaceEvaluateRequest) -> Vec<f64> {
    if let Some(ref vals) = args.inputs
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
