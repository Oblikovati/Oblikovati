// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for F09 precision locators, deviation maps, edge evaluation,
//! point containment/proximity, and minimum-distance measurement (#4256).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
        wire_surfacing_inspect::resolve_body,
    },
    identity::ReferenceEnvelope,
    kernel::{NamedSolid, body_queries::hex_key},
};
use oblikovati_api::wire::{
    BodyEdgeEvaluateResult, DeviationMapArgs, DeviationMapResult, DeviationSample, EDGE_EVAL_POINT,
    FACE_EVAL_CLOSEST_POINT, FACE_EVAL_NORMAL_AT_PARAM, FACE_EVAL_POINT_AT_PARAM,
    LocateUsingPointArgs, METHOD_BODY_EDGE_EVALUATE, METHOD_BODY_LOCATE_USING_POINT,
    METHOD_BODY_MINIMUM_DISTANCE, METHOD_INSPECT_DEVIATION_MAP, MinimumDistanceArgs,
};
use oblikovati_foundation::DomainError;
use serde::Deserialize;

const DEFAULT_SAMPLE_DENSITY: usize = 5;
type SampledFaceCloud = (Vec<[f64; 3]>, Vec<[f64; 3]>);

/// Dispatch `inspect.deviationMap`, `body.edgeEvaluate`, `body.locateUsingPoint`,
/// and `body.minimumDistance` against a live [`PartDocument`].
pub(super) fn try_dispatch_locators(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_INSPECT_DEVIATION_MAP => handle_deviation_map(doc, eval, json),
        METHOD_BODY_EDGE_EVALUATE => handle_edge_evaluate(doc, eval, json),
        METHOD_BODY_LOCATE_USING_POINT => handle_locate_using_point(doc, eval, json),
        METHOD_BODY_MINIMUM_DISTANCE => handle_minimum_distance(doc, eval, json),
        _ => return None,
    })
}

fn handle_deviation_map(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: DeviationMapArgs = decode_json(METHOD_INSPECT_DEVIATION_MAP, json)?;
    let density = parse_sample_density(args.sample_density)?;
    let evaluated = eval.evaluate(doc)?;
    let bodies: Vec<&NamedSolid> = evaluated
        .evaluation()
        .ordered_body_slots()
        .map(|(_, s)| s)
        .collect();
    if bodies.is_empty() {
        return Err(wire_err(METHOD_INSPECT_DEVIATION_MAP, "at least one body"));
    }
    let (src_body, src_faces) = resolve_body_and_faces(
        &bodies,
        &evaluated,
        &args.source_body_key,
        args.source_face_keys.as_deref().unwrap_or_default(),
        0,
        "source",
    )?;
    let fallback_tgt = usize::from(bodies.len() > 1);
    let (tgt_body, tgt_faces) = resolve_body_and_faces(
        &bodies,
        &evaluated,
        &args.target_body_key,
        args.target_face_keys.as_deref().unwrap_or_default(),
        fallback_tgt,
        "target",
    )?;
    let samples = compute_deviation_samples(
        src_body, &src_faces, tgt_body, &tgt_faces, &evaluated, density,
    )?;
    if samples.is_empty() {
        return Err(wire_err(
            METHOD_INSPECT_DEVIATION_MAP,
            "evaluable source surface samples",
        ));
    }
    encode_json(&summarize_deviation(samples))
}

fn parse_sample_density(raw: i64) -> Result<usize, DomainError> {
    if !(0..=64).contains(&raw) {
        return Err(wire_err(
            "inspect.deviationMap sampleDensity",
            format!("0..=64, got {raw}"),
        ));
    }
    if raw == 0 {
        return Ok(DEFAULT_SAMPLE_DENSITY);
    }
    Ok(usize::try_from(raw)
        .unwrap_or(DEFAULT_SAMPLE_DENSITY)
        .max(2))
}

fn summarize_deviation(samples: Vec<DeviationSample>) -> DeviationMapResult {
    let mut max_dev = 0.0_f64;
    let mut sum = 0.0_f64;
    let mut sum_sq = 0.0_f64;
    for s in &samples {
        max_dev = max_dev.max(s.distance);
        sum += s.distance;
        sum_sq += s.distance * s.distance;
    }
    let count = samples.len();
    let n = count as f64;
    DeviationMapResult {
        unit: "cm".into(),
        max_deviation: max_dev,
        mean_deviation: sum / n,
        rms_deviation: (sum_sq / n).sqrt(),
        sample_count: count as i64,
        samples: Some(samples),
    }
}

fn resolve_body_and_faces<'a>(
    bodies: &[&'a NamedSolid],
    evaluated: &EvaluatedPart,
    body_key: &str,
    requested_faces: &[String],
    fallback_idx: usize,
    label: &str,
) -> Result<(&'a NamedSolid, Vec<String>), DomainError> {
    let trimmed = body_key.trim();
    let body = if !trimmed.is_empty() {
        find_body_by_hex(bodies, evaluated, trimmed)
            .ok_or_else(|| wire_err(label, format!("existing bodyKey {trimmed:?}")))?
    } else if let Some(first_face) = requested_faces.first() {
        find_body_by_face(bodies, evaluated, first_face)
            .ok_or_else(|| wire_err(label, format!("existing faceKey {first_face:?}")))?
    } else {
        bodies[fallback_idx.min(bodies.len() - 1)]
    };
    let all_faces = face_hex_keys(body, evaluated)?;
    let faces = select_faces(&all_faces, requested_faces, label)?;
    if faces.is_empty() {
        return Err(wire_err(label, "at least one face on body"));
    }
    Ok((body, faces))
}

fn find_body_by_hex<'a>(
    bodies: &[&'a NamedSolid],
    evaluated: &EvaluatedPart,
    hex: &str,
) -> Option<&'a NamedSolid> {
    bodies.iter().copied().find(|b| {
        b.body_reference_key(evaluated.scope(), evaluated.document_guid())
            .is_ok_and(|raw| hex_key(raw).eq_ignore_ascii_case(hex))
    })
}

fn find_body_by_face<'a>(
    bodies: &[&'a NamedSolid],
    evaluated: &EvaluatedPart,
    face_key: &str,
) -> Option<&'a NamedSolid> {
    let want = face_key.trim();
    bodies.iter().copied().find(|b| {
        face_hex_keys(b, evaluated)
            .is_ok_and(|keys| keys.iter().any(|k| k.eq_ignore_ascii_case(want)))
    })
}

fn face_hex_keys(body: &NamedSolid, evaluated: &EvaluatedPart) -> Result<Vec<String>, DomainError> {
    let keys = body
        .face_reference_keys(evaluated.scope(), evaluated.document_guid())
        .map_err(|e| wire_err(METHOD_INSPECT_DEVIATION_MAP, e))?;
    Ok(keys
        .into_iter()
        .filter(|k| ReferenceEnvelope::decode(k).is_ok_and(|env| env.kind == 1))
        .map(|k| hex_key(&k))
        .collect())
}

fn select_faces(
    all_faces: &[String],
    requested: &[String],
    label: &str,
) -> Result<Vec<String>, DomainError> {
    if requested.is_empty() {
        return Ok(all_faces.to_vec());
    }
    let mut selected = Vec::with_capacity(requested.len());
    for raw in requested {
        let trimmed = raw.trim();
        if !all_faces.iter().any(|k| k.eq_ignore_ascii_case(trimmed)) {
            return Err(wire_err(label, format!("faceKey {trimmed:?} on body")));
        }
        selected.push(trimmed.to_owned());
    }
    Ok(selected)
}

fn compute_deviation_samples(
    src_body: &NamedSolid,
    src_faces: &[String],
    tgt_body: &NamedSolid,
    tgt_faces: &[String],
    evaluated: &EvaluatedPart,
    density: usize,
) -> Result<Vec<DeviationSample>, DomainError> {
    let (points, normals) = sample_source_faces(src_body, src_faces, evaluated, density)?;
    if points.is_empty() {
        return Ok(Vec::new());
    }
    project_onto_target(&points, &normals, tgt_body, tgt_faces, evaluated)
}

fn sample_source_faces(
    body: &NamedSolid,
    faces: &[String],
    evaluated: &EvaluatedPart,
    density: usize,
) -> Result<SampledFaceCloud, DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let (mut points, mut normals) = (Vec::new(), Vec::new());
    for fkey in faces {
        let probe = body
            .body_face_evaluate(scope, guid, fkey, FACE_EVAL_POINT_AT_PARAM, &[])
            .map_err(|e| wire_err(METHOD_INSPECT_DEVIATION_MAP, e))?;
        let Some(range) = probe.param_range.as_deref().filter(|r| r.len() >= 4) else {
            continue;
        };
        let uv_inputs = build_uv_grid(range, density);
        let eval = body
            .body_face_evaluate(scope, guid, fkey, FACE_EVAL_NORMAL_AT_PARAM, &uv_inputs)
            .map_err(|e| wire_err(METHOD_INSPECT_DEVIATION_MAP, e))?;
        let pts = eval.points.unwrap_or_default();
        let nrms = eval.normals.unwrap_or_default();
        for (&p, &n) in pts.as_chunks::<3>().0.iter().zip(nrms.as_chunks::<3>().0) {
            points.push(p);
            normals.push(n);
        }
    }
    Ok((points, normals))
}

fn build_uv_grid(range: &[f64], density: usize) -> Vec<f64> {
    let (u_min, v_min, u_max, v_max) = (range[0], range[1], range[2], range[3]);
    let mut uv = Vec::with_capacity(density * density * 2);
    for iu in 0..density {
        let u = u_min + ((iu as f64 + 0.5) / density as f64) * (u_max - u_min);
        for iv in 0..density {
            let v = v_min + ((iv as f64 + 0.5) / density as f64) * (v_max - v_min);
            uv.push(u);
            uv.push(v);
        }
    }
    uv
}

fn project_onto_target(
    points: &[[f64; 3]],
    normals: &[[f64; 3]],
    tgt_body: &NamedSolid,
    tgt_faces: &[String],
    evaluated: &EvaluatedPart,
) -> Result<Vec<DeviationSample>, DomainError> {
    let flat: Vec<f64> = points.iter().flat_map(|p| *p).collect();
    let mut best_dist = vec![f64::INFINITY; points.len()];
    let mut best_signed = vec![0.0_f64; points.len()];
    for tfkey in tgt_faces {
        let proj = tgt_body
            .body_face_evaluate(
                evaluated.scope(),
                evaluated.document_guid(),
                tfkey,
                FACE_EVAL_CLOSEST_POINT,
                &flat,
            )
            .map_err(|e| wire_err(METHOD_INSPECT_DEVIATION_MAP, e))?;
        let proj_pts = proj.points.unwrap_or_default();
        update_best_projections(points, normals, &proj_pts, &mut best_dist, &mut best_signed);
    }
    Ok(build_deviation_samples(points, &best_dist, &best_signed))
}

fn update_best_projections(
    points: &[[f64; 3]],
    normals: &[[f64; 3]],
    proj_pts: &[f64],
    best_dist: &mut [f64],
    best_signed: &mut [f64],
) {
    for (idx, q) in proj_pts
        .as_chunks::<3>()
        .0
        .iter()
        .take(points.len())
        .enumerate()
    {
        let p = points[idx];
        let (dx, dy, dz) = (p[0] - q[0], p[1] - q[1], p[2] - q[2]);
        let d = (dx * dx + dy * dy + dz * dz).sqrt();
        if d >= best_dist[idx] {
            continue;
        }
        best_dist[idx] = d;
        let n = normals[idx];
        best_signed[idx] = if dx * n[0] + dy * n[1] + dz * n[2] < 0.0 {
            -d
        } else {
            d
        };
    }
}

fn build_deviation_samples(
    points: &[[f64; 3]],
    best_dist: &[f64],
    best_signed: &[f64],
) -> Vec<DeviationSample> {
    (0..points.len())
        .map(|i| DeviationSample {
            point: points[i],
            distance: if best_dist[i].is_finite() {
                best_dist[i]
            } else {
                0.0
            },
            signed_distance: best_signed[i],
        })
        .collect()
}

fn handle_edge_evaluate(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: EdgeEvaluateRequest = decode_json(METHOD_BODY_EDGE_EVALUATE, json)?;
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, args.body_key.as_deref())?;
    let edge_key = if !args.edge_key.trim().is_empty() {
        args.edge_key.clone()
    } else {
        let idx = args.edge_index.unwrap_or(0);
        solid
            .edge_wire_key_at(evaluated.scope(), evaluated.document_guid(), idx)
            .map_err(|e| wire_err("edgeIndex", e))?
    };
    let mode = args
        .mode
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or(EDGE_EVAL_POINT);
    let inputs = resolve_edge_inputs(args.inputs, args.params, args.points);
    let reply = solid
        .body_edge_evaluate(
            evaluated.scope(),
            evaluated.document_guid(),
            &edge_key,
            mode,
            &inputs,
        )
        .map_err(|e| wire_err(METHOD_BODY_EDGE_EVALUATE, e))?;
    encode_json(&BodyEdgeEvaluateResult {
        points: reply.points,
        tangents: reply.tangents,
        second_derivatives: reply.second_derivatives,
        curvatures: reply.curvatures,
        curvature_normals: reply.curvature_normals,
        params: reply.params,
        param_range: reply.param_range,
    })
}

fn resolve_edge_inputs(
    inputs: Option<Vec<f64>>,
    params: Option<Vec<f64>>,
    points: Option<EdgePointInputs>,
) -> Vec<f64> {
    if let Some(vals) = inputs.filter(|v| !v.is_empty()) {
        return vals;
    }
    if let Some(vals) = params.filter(|v| !v.is_empty()) {
        return vals;
    }
    match points {
        Some(EdgePointInputs::Flat(v)) => v,
        Some(EdgePointInputs::Nested(pts)) => pts.into_iter().flatten().collect(),
        None => Vec::new(),
    }
}

fn handle_locate_using_point(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: LocateUsingPointArgs = decode_json(METHOD_BODY_LOCATE_USING_POINT, json)?;
    let point = require_xyz(args.point.as_deref(), "point")?;
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, None)?;
    let reply = solid
        .body_locate_using_point(
            evaluated.scope(),
            evaluated.document_guid(),
            point,
            &args.entity_kind,
            args.proximity_tolerance,
        )
        .map_err(|e| wire_err(METHOD_BODY_LOCATE_USING_POINT, e))?;
    encode_json(&reply)
}

fn handle_minimum_distance(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: MinimumDistanceArgs = decode_json(METHOD_BODY_MINIMUM_DISTANCE, json)?;
    let flat = args
        .points
        .as_deref()
        .filter(|v| !v.is_empty() && v.len().is_multiple_of(3))
        .ok_or_else(|| wire_err("points", "non-empty flat [x,y,z,...] coordinate array"))?;
    let points: Vec<[f64; 3]> = flat.as_chunks::<3>().0.to_vec();
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, None)?;
    let reply = solid
        .body_minimum_distance(
            evaluated.scope(),
            evaluated.document_guid(),
            &points,
            args.radius,
        )
        .map_err(|e| wire_err(METHOD_BODY_MINIMUM_DISTANCE, e))?;
    encode_json(&reply)
}

fn require_xyz(raw: Option<&[f64]>, label: &str) -> Result<[f64; 3], DomainError> {
    let vals = raw.ok_or_else(|| wire_err(label, "3 coordinates [x, y, z]"))?;
    if vals.len() != 3 || vals.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(label, format!("3 finite numbers, got {vals:?}")));
    }
    Ok([vals[0], vals[1], vals[2]])
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct EdgeEvaluateRequest {
    #[serde(default)]
    body_index: i64,
    #[serde(default)]
    body_key: Option<String>,
    #[serde(default)]
    edge_key: String,
    #[serde(default)]
    edge_index: Option<usize>,
    #[serde(default)]
    mode: Option<String>,
    #[serde(default)]
    inputs: Option<Vec<f64>>,
    #[serde(default)]
    params: Option<Vec<f64>>,
    #[serde(default)]
    points: Option<EdgePointInputs>,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum EdgePointInputs {
    Flat(Vec<f64>),
    Nested(Vec<[f64; 3]>),
}
