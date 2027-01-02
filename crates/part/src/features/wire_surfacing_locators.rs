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
    BodyEdgeEvaluateArgs, BodyEdgeEvaluateResult, DeviationMapArgs, DeviationMapResult,
    DeviationSample, EDGE_EVAL_POINT, FACE_EVAL_CLOSEST_POINT, FACE_EVAL_NORMAL_AT_PARAM,
    FACE_EVAL_POINT_AT_PARAM, LocateUsingPointArgs, METHOD_BODY_EDGE_EVALUATE,
    METHOD_BODY_LOCATE_USING_POINT, METHOD_BODY_MINIMUM_DISTANCE, METHOD_INSPECT_DEVIATION_MAP,
    MinimumDistanceArgs,
};
use oblikovati_foundation::DomainError;

const DEFAULT_SAMPLE_DENSITY: usize = 5;
type SampledFaceCloud = (Vec<[f64; 3]>, Vec<[f64; 3]>);

struct BodySelection<'a> {
    body_key: &'a str,
    requested_faces: &'a [String],
    fallback_idx: usize,
    label: &'a str,
}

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

fn body_selection<'a>(
    body_key: &'a str,
    faces: &'a Option<Vec<String>>,
    fallback_idx: usize,
    label: &'static str,
) -> BodySelection<'a> {
    BodySelection {
        body_key,
        requested_faces: faces.as_deref().unwrap_or_default(),
        fallback_idx,
        label,
    }
}

fn handle_deviation_map(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: DeviationMapArgs = decode_json(METHOD_INSPECT_DEVIATION_MAP, json)?;
    let density = checked_density(&args)?;
    let evaluated = eval.evaluate(doc)?;
    let bodies = collect_evaluated_bodies(&evaluated)?;
    let src = body_selection(&args.source_body_key, &args.source_face_keys, 0, "source");
    let tgt_idx = usize::from(bodies.len() > 1);
    let tgt = body_selection(
        &args.target_body_key,
        &args.target_face_keys,
        tgt_idx,
        "target",
    );
    let samples = compute_deviation_between(&bodies, &evaluated, &src, &tgt, density)?;
    encode_json(&summarize_deviation(samples))
}

/// The density of a request that has no option without an effect.
fn checked_density(args: &DeviationMapArgs) -> Result<usize, DomainError> {
    super::wire_options::refuse_map_colors(args)?;
    parse_sample_density(args.sample_density)
}

fn collect_evaluated_bodies(evaluated: &EvaluatedPart) -> Result<Vec<&NamedSolid>, DomainError> {
    let bodies: Vec<&NamedSolid> = evaluated
        .evaluation()
        .ordered_body_slots()
        .map(|(_, s)| s)
        .collect();
    if bodies.is_empty() {
        return Err(wire_err(METHOD_INSPECT_DEVIATION_MAP, "at least one body"));
    }
    Ok(bodies)
}

fn compute_deviation_between(
    bodies: &[&NamedSolid],
    evaluated: &EvaluatedPart,
    src: &BodySelection<'_>,
    tgt: &BodySelection<'_>,
    density: usize,
) -> Result<Vec<DeviationSample>, DomainError> {
    let (src_body, src_faces) = resolve_body_and_faces(bodies, evaluated, src)?;
    let (tgt_body, tgt_faces) = resolve_body_and_faces(bodies, evaluated, tgt)?;
    let samples = compute_deviation_samples(
        src_body, &src_faces, tgt_body, &tgt_faces, evaluated, density,
    )?;
    if samples.is_empty() {
        return Err(wire_err(
            METHOD_INSPECT_DEVIATION_MAP,
            "evaluable source surface samples",
        ));
    }
    Ok(samples)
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
    sel: &BodySelection<'_>,
) -> Result<(&'a NamedSolid, Vec<String>), DomainError> {
    let body = pick_selected_body(bodies, evaluated, sel)?;
    let all_faces = face_hex_keys(body, evaluated)?;
    let faces = select_faces(&all_faces, sel.requested_faces, sel.label)?;
    if faces.is_empty() {
        return Err(wire_err(sel.label, "at least one face on body"));
    }
    Ok((body, faces))
}

fn pick_selected_body<'a>(
    bodies: &[&'a NamedSolid],
    evaluated: &EvaluatedPart,
    sel: &BodySelection<'_>,
) -> Result<&'a NamedSolid, DomainError> {
    let trimmed = sel.body_key.trim();
    if !trimmed.is_empty() {
        return find_body_by_hex(bodies, evaluated, trimmed)
            .ok_or_else(|| wire_err(sel.label, format!("existing bodyKey {trimmed:?}")));
    }
    if let Some(first_face) = sel.requested_faces.first() {
        return find_body_by_face(bodies, evaluated, first_face)
            .ok_or_else(|| wire_err(sel.label, format!("existing faceKey {first_face:?}")));
    }
    Ok(bodies[sel.fallback_idx.min(bodies.len() - 1)])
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
    let (mut points, mut normals) = (Vec::new(), Vec::new());
    for fkey in faces {
        append_face_samples(body, evaluated, fkey, density, (&mut points, &mut normals))?;
    }
    Ok((points, normals))
}

type SampleOut<'a> = (&'a mut Vec<[f64; 3]>, &'a mut Vec<[f64; 3]>);

fn append_face_samples(
    body: &NamedSolid,
    evaluated: &EvaluatedPart,
    fkey: &str,
    density: usize,
    out: SampleOut<'_>,
) -> Result<(), DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let Some(range) = face_param_range(body, evaluated, fkey)? else {
        return Ok(());
    };
    let uv = build_uv_grid(&range, density);
    let eval = body
        .body_face_evaluate(scope, guid, fkey, FACE_EVAL_NORMAL_AT_PARAM, &uv)
        .map_err(|e| wire_err(METHOD_INSPECT_DEVIATION_MAP, e))?;
    push_sample_chunks(eval.points.as_deref(), eval.normals.as_deref(), out);
    Ok(())
}

fn face_param_range(
    body: &NamedSolid,
    evaluated: &EvaluatedPart,
    fkey: &str,
) -> Result<Option<Vec<f64>>, DomainError> {
    let probe = body
        .body_face_evaluate(
            evaluated.scope(),
            evaluated.document_guid(),
            fkey,
            FACE_EVAL_POINT_AT_PARAM,
            &[],
        )
        .map_err(|e| wire_err(METHOD_INSPECT_DEVIATION_MAP, e))?;
    Ok(probe.param_range.filter(|r| r.len() >= 4))
}

fn push_sample_chunks(pts: Option<&[f64]>, nrms: Option<&[f64]>, (points, normals): SampleOut<'_>) {
    let (pts, nrms) = (pts.unwrap_or_default(), nrms.unwrap_or_default());
    for (&p, &n) in pts.as_chunks::<3>().0.iter().zip(nrms.as_chunks::<3>().0) {
        points.push(p);
        normals.push(n);
    }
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
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    for tfkey in tgt_faces {
        let proj = tgt_body
            .body_face_evaluate(scope, guid, tfkey, FACE_EVAL_CLOSEST_POINT, &flat)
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
    let chunks = proj_pts.as_chunks::<3>().0;
    for (idx, q) in chunks.iter().take(points.len()).enumerate() {
        let p = points[idx];
        let delta = [p[0] - q[0], p[1] - q[1], p[2] - q[2]];
        let d = (delta[0] * delta[0] + delta[1] * delta[1] + delta[2] * delta[2]).sqrt();
        if d < best_dist[idx] {
            best_dist[idx] = d;
            let n = normals[idx];
            let dot = delta[0] * n[0] + delta[1] * n[1] + delta[2] * n[2];
            best_signed[idx] = if dot < 0.0 { -d } else { d };
        }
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

fn eval_edge_mode(raw: &str) -> &str {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        EDGE_EVAL_POINT
    } else {
        trimmed
    }
}

fn handle_edge_evaluate(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: BodyEdgeEvaluateArgs = decode_json(METHOD_BODY_EDGE_EVALUATE, json)?;
    let evaluated = eval.evaluate(doc)?;
    let body_key = (!args.body_key.trim().is_empty()).then_some(args.body_key.as_str());
    let solid = resolve_body(&evaluated, args.body_index, body_key)?;
    let edge_key = resolve_edge_key(solid, &evaluated, &args.edge_key)?;
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let inputs = args.inputs.as_deref().unwrap_or_default();
    let reply = solid
        .body_edge_evaluate(scope, guid, &edge_key, eval_edge_mode(&args.mode), inputs)
        .map_err(|e| wire_err(METHOD_BODY_EDGE_EVALUATE, e))?;
    encode_json(&to_edge_eval_result(reply))
}

fn resolve_edge_key(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    edge_key: &str,
) -> Result<String, DomainError> {
    if !edge_key.trim().is_empty() {
        return Ok(edge_key.to_owned());
    }
    solid
        .edge_wire_key_at(evaluated.scope(), evaluated.document_guid(), 0)
        .map_err(|e| wire_err("edgeKey", e))
}

fn to_edge_eval_result(reply: crate::kernel::BodyEdgeEvaluateOutput) -> BodyEdgeEvaluateResult {
    BodyEdgeEvaluateResult {
        points: reply.points,
        tangents: reply.tangents,
        second_derivatives: reply.second_derivatives,
        curvatures: reply.curvatures,
        curvature_normals: reply.curvature_normals,
        params: reply.params,
        param_range: reply.param_range,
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
    let points = parse_xyz_points(args.points.as_deref())?;
    let evaluated = eval.evaluate(doc)?;
    let solid = resolve_body(&evaluated, args.body_index, None)?;
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let reply = solid
        .body_minimum_distance(scope, guid, &points, args.radius)
        .map_err(|e| wire_err(METHOD_BODY_MINIMUM_DISTANCE, e))?;
    encode_json(&reply)
}

fn parse_xyz_points(raw: Option<&[f64]>) -> Result<Vec<[f64; 3]>, DomainError> {
    let flat = raw
        .filter(|v| !v.is_empty() && v.len().is_multiple_of(3))
        .ok_or_else(|| wire_err("points", "non-empty flat [x,y,z,...] coordinate array"))?;
    Ok(flat.as_chunks::<3>().0.to_vec())
}

fn require_xyz(raw: Option<&[f64]>, label: &str) -> Result<[f64; 3], DomainError> {
    let vals = raw.ok_or_else(|| wire_err(label, "3 coordinates [x, y, z]"))?;
    if vals.len() != 3 || vals.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(label, format!("3 finite numbers, got {vals:?}")));
    }
    Ok([vals[0], vals[1], vals[2]])
}
