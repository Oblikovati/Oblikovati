// SPDX-License-Identifier: GPL-2.0-only
//! Flexible request/response handling for `body.faceEvaluate` (B5, #4256):
//! supports `faceIndex` fallback, default `"pointAtParam"` mode, `u`/`v`/`uv`/`point`
//! shorthand inputs, midpoint evaluation when inputs are omitted, and top-level `point`/`normal`.

use oblikovati_api::wire::{FACE_EVAL_POINT_AT_PARAM, FaceEvaluateResult};
use oblikovati_martensite::NamedSolid;
use oblikovati_model::{history::DocumentEditHistory, identity::DocumentGuid};
use serde::{Deserialize, Serialize};

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct FaceEvaluateRequest {
    #[serde(default)]
    pub(super) body_index: i64,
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
pub(super) struct FaceEvaluateResponse {
    #[serde(flatten)]
    result: FaceEvaluateResult,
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
