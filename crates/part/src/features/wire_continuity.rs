// SPDX-License-Identifier: GPL-2.0-only
//! Multi-sample geometric continuity analysis (`analysis.continuity`) across B-Rep surface
//! boundary edges and curve endpoints (#4304).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_continuity_curve::{
            CurvatureNormMode, angle_between_deg, first_xyz, resolve_edge_key,
            same_curvature_limit, sample_curve_endpoints, uniform_params, unit_or_x,
        },
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
        wire_surfacing_inspect::resolve_body,
    },
    kernel::{
        NamedSolid,
        body_queries::{
            EDGE_EVAL_CLOSEST_POINT, EDGE_EVAL_POINT, EDGE_EVAL_TANGENT, FACE_EVAL_CURVATURE,
        },
    },
    tolerances::PICK_HIT_TOL_CM,
    vec3::{cross, dist, dot, scale},
};
use oblikovati_api::wire::{
    AnalysisContinuityArgs, AnalysisContinuityResult, ContinuityEntityRef, ContinuitySample,
    ContinuityTolerances, FACE_EVAL_CLOSEST_POINT, FACE_EVAL_NORMAL_AT_PARAM,
    METHOD_ANALYSIS_CONTINUITY,
};
use oblikovati_foundation::DomainError;

const DEFAULT_CONTINUITY_SAMPLES: usize = 17;

/// Evaluate `analysis.continuity` across two surface edges or curve endpoints.
pub(super) fn handle_continuity(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: AnalysisContinuityArgs = decode_json(METHOD_ANALYSIS_CONTINUITY, json)?;
    let (norm, norm_name) = CurvatureNormMode::parse(&args.curvature_normalization)?;
    let evaluated = eval.evaluate(doc)?;
    let solid_a = resolve_side_body(&evaluated, &args.a)?;
    let solid_b = resolve_side_body(&evaluated, &args.b)?;
    let (mode, samples) = evaluate_continuity_samples(solid_a, solid_b, &evaluated, &args, norm)?;
    let rates = samples.iter().map(|sample| sample.g3_rate_diff);
    let max_rate = rates.fold(0.0, f64::max);
    let mut summary = summarize_continuity(mode, norm_name, samples, args.tolerances.as_deref());
    summary.max_g3_rate_diff = max_rate;
    encode_json(&summary)
}

fn resolve_side_body<'a>(
    evaluated: &'a EvaluatedPart,
    side: &ContinuityEntityRef,
) -> Result<&'a NamedSolid, DomainError> {
    let key = (!side.body_key.trim().is_empty()).then_some(side.body_key.as_str());
    resolve_body(evaluated, side.body_index, key)
}

fn evaluate_continuity_samples(
    solid_a: &NamedSolid,
    solid_b: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &AnalysisContinuityArgs,
    norm: CurvatureNormMode,
) -> Result<(&'static str, Vec<ContinuitySample>), DomainError> {
    if is_curve_endpoint_mode(solid_a, solid_b, evaluated, args) {
        let sample = sample_curve_endpoints(solid_a, solid_b, evaluated, args, norm)?;
        return Ok(("curveEndpoint", vec![sample]));
    }
    let count = resolve_sample_count(args.samples);
    let samples = sample_surface_edges(solid_a, solid_b, evaluated, args, count, norm)?;
    Ok(("surfaceEdge", samples))
}

fn is_curve_endpoint_mode(
    solid_a: &NamedSolid,
    solid_b: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &AnalysisContinuityArgs,
) -> bool {
    if !args.a.endpoint.trim().is_empty() || !args.b.endpoint.trim().is_empty() {
        return true;
    }
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    let fa = solid_a.face_reference_keys(scope, guid).unwrap_or_default();
    let fb = solid_b.face_reference_keys(scope, guid).unwrap_or_default();
    fa.is_empty() && fb.is_empty()
}

fn resolve_sample_count(raw: i64) -> usize {
    if raw <= 0 {
        return DEFAULT_CONTINUITY_SAMPLES;
    }
    usize::try_from(raw)
        .unwrap_or(DEFAULT_CONTINUITY_SAMPLES)
        .clamp(2, 256)
}

struct SeamEvalCtx<'a> {
    solid_a: &'a NamedSolid,
    solid_b: &'a NamedSolid,
    evaluated: &'a EvaluatedPart,
    face_a: String,
    face_b: String,
    edge_b: Option<String>,
    align_shell: bool,
    norm: CurvatureNormMode,
}

fn build_seam_ctx<'a>(
    solid_a: &'a NamedSolid,
    solid_b: &'a NamedSolid,
    evaluated: &'a EvaluatedPart,
    (face_a, face_b): (String, String),
    edge_b: &str,
    norm: CurvatureNormMode,
) -> SeamEvalCtx<'a> {
    SeamEvalCtx {
        solid_a,
        solid_b,
        evaluated,
        face_a,
        face_b,
        edge_b: (!edge_b.trim().is_empty()).then(|| edge_b.trim().to_owned()),
        align_shell: solid_a.is_surface() || solid_b.is_surface(),
        norm,
    }
}

fn sample_surface_edges(
    solid_a: &NamedSolid,
    solid_b: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &AnalysisContinuityArgs,
    count: usize,
    norm: CurvatureNormMode,
) -> Result<Vec<ContinuitySample>, DomainError> {
    let edge_a = resolve_edge_key(solid_a, evaluated, &args.a.edge_key)?;
    let faces = resolve_face_pair(solid_a, solid_b, evaluated, args, &edge_a)?;
    let ctx = build_seam_ctx(solid_a, solid_b, evaluated, faces, &args.b.edge_key, norm);
    collect_seam_samples(&ctx, &edge_a, &uniform_params([0.0, 1.0], count))
}

/// The samples at the `parts` (0 to 1) of the parameter range of the edge.
fn collect_seam_samples(
    ctx: &SeamEvalCtx<'_>,
    edge_a: &str,
    parts: &[f64],
) -> Result<Vec<ContinuitySample>, DomainError> {
    let (params, pts_a, tans_a) =
        evaluate_edge_tangents(ctx.solid_a, ctx.evaluated, edge_a, parts)?;
    let mut out = Vec::with_capacity(params.len());
    let same_curvature = same_curvature_limit(&pts_a);
    for (i, &t) in params.iter().enumerate() {
        let pa = [pts_a[i * 3], pts_a[i * 3 + 1], pts_a[i * 3 + 2]];
        let tan = [tans_a[i * 3], tans_a[i * 3 + 1], tans_a[i * 3 + 2]];
        out.push(eval_one_seam_sample(ctx, (t, same_curvature), pa, tan)?);
    }
    Ok(out)
}

/// Sign that flips the partner normal `nb` onto the side of `na` when the shells are aligned.
pub(super) fn partner_normal_sign(align_shell: bool, na: [f64; 3], nb: [f64; 3]) -> f64 {
    if align_shell && dot(na, nb) < 0.0 {
        -1.0
    } else {
        1.0
    }
}

fn eval_one_seam_sample(
    ctx: &SeamEvalCtx<'_>,
    at: (f64, f64),
    pa: [f64; 3],
    tan: [f64; 3],
) -> Result<ContinuitySample, DomainError> {
    let edge_b = ctx.edge_b.as_deref();
    let pb = project_to_partner(ctx.solid_b, ctx.evaluated, edge_b, &ctx.face_b, pa)?;
    let side_a = seam_side(ctx.solid_a, ctx.evaluated, &ctx.face_a, pa, tan)?;
    let side_b = seam_side(ctx.solid_b, ctx.evaluated, &ctx.face_b, pb, tan)?;
    Ok(assemble_seam_sample(ctx, at, (pa, pb), side_a, side_b))
}

/// The normal of a face at the seam, its curvature across the seam (1/cm), and how fast this
/// curvature changes (1/cm²).
type SeamSide = ([f64; 3], f64, f64);

fn assemble_seam_sample(
    ctx: &SeamEvalCtx<'_>,
    (t, same_curvature): (f64, f64),
    (pa, pb): ([f64; 3], [f64; 3]),
    (na, ka, rate_a): SeamSide,
    (nb, kb, rate_b): SeamSide,
) -> ContinuitySample {
    let sign = partner_normal_sign(ctx.align_shell, na, nb);
    ContinuitySample {
        t,
        point_a: pa,
        point_b: pb,
        g0_gap: dist(pa, pb),
        g1_angle_deg: angle_between_deg(na, scale(nb, sign)),
        g2_curv_diff: ctx.norm.diff((ka, kb * sign), same_curvature),
        // A normal that points to the other side also turns the direction across the seam, and
        // the two changes of the sign cancel.
        g3_rate_diff: (rate_a - rate_b).abs(),
    }
}

fn resolve_face_pair(
    solid_a: &NamedSolid,
    solid_b: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &AnalysisContinuityArgs,
    edge_a: &str,
) -> Result<(String, String), DomainError> {
    if args.a.face_key.trim().is_empty() && args.b.face_key.trim().is_empty() {
        let inc_a = solid_a
            .incident_face_keys_for_edge(evaluated.scope(), evaluated.document_guid(), edge_a)
            .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
        if std::ptr::eq(solid_a, solid_b) && inc_a.len() >= 2 {
            return Ok((inc_a[0].clone(), inc_a[1].clone()));
        }
    }
    let fa = resolve_face_for_edge(solid_a, evaluated, &args.a.face_key, Some(edge_a))?;
    let eb = (!args.b.edge_key.trim().is_empty()).then_some(args.b.edge_key.trim());
    let fb = resolve_face_for_edge(solid_b, evaluated, &args.b.face_key, eb)?;
    Ok((fa, fb))
}

fn resolve_face_for_edge(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    explicit_face: &str,
    edge_hint: Option<&str>,
) -> Result<String, DomainError> {
    if !explicit_face.trim().is_empty() {
        return Ok(explicit_face.trim().to_owned());
    }
    if let Some(face) = first_incident_face(solid, evaluated, edge_hint)? {
        return Ok(face);
    }
    solid
        .face_wire_key_at(evaluated.scope(), evaluated.document_guid(), 0)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))
}

fn first_incident_face(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    edge_hint: Option<&str>,
) -> Result<Option<String>, DomainError> {
    let Some(ek) = edge_hint else {
        return Ok(None);
    };
    let inc = solid
        .incident_face_keys_for_edge(evaluated.scope(), evaluated.document_guid(), ek)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    Ok(inc.into_iter().next())
}

type EdgeTangentSamples = (Vec<f64>, Vec<f64>, Vec<f64>);

fn evaluate_edge_tangents(
    solid: &NamedSolid,
    ev: &EvaluatedPart,
    key: &str,
    parts: &[f64],
) -> Result<EdgeTangentSamples, DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let evaluate = |what, params: &[f64]| {
        let found = solid.body_edge_evaluate(scope, guid, key, what, params);
        found.map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))
    };
    let [start, end] = evaluate(EDGE_EVAL_POINT, &[])?.param_range;
    let params = params_at(parts, [start, end]);
    let out = evaluate(EDGE_EVAL_TANGENT, &params)?;
    Ok((
        params,
        out.points.unwrap_or_default(),
        out.tangents.unwrap_or_default(),
    ))
}

fn params_at(parts: &[f64], [start, end]: [f64; 2]) -> Vec<f64> {
    let param = |part| start + (end - start) * part;
    parts.iter().map(param).collect()
}

fn project_to_partner(
    solid_b: &NamedSolid,
    evaluated: &EvaluatedPart,
    edge_b: Option<&str>,
    face_b: &str,
    point_a: [f64; 3],
) -> Result<[f64; 3], DomainError> {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    if let Some(eb) = edge_b {
        let ev = solid_b
            .body_edge_evaluate(scope, guid, eb, EDGE_EVAL_CLOSEST_POINT, &point_a)
            .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
        return first_xyz(ev.points.as_deref());
    }
    let ev = solid_b
        .body_face_evaluate(scope, guid, face_b, FACE_EVAL_CLOSEST_POINT, &point_a)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    first_xyz(ev.points.as_deref())
}

fn seam_side(
    solid: &NamedSolid,
    ev: &EvaluatedPart,
    face_key: &str,
    point: [f64; 3],
    edge_tan: [f64; 3],
) -> Result<SeamSide, DomainError> {
    let (uv, diff) = eval_face_diff_at_point(solid, ev, face_key, point)?;
    let normal = first_xyz(diff.normals.as_deref())
        .or_else(|_| fallback_face_normal(solid, ev, face_key, &uv))?;
    let curvature = normal_curvature_across_seam(&diff, normal, edge_tan).ok_or_else(|| {
        wire_err(
            METHOD_ANALYSIS_CONTINUITY,
            format!("face {face_key:?} at uv {uv:?}: expected a curvature sample, got none"),
        )
    })?;
    let rate = rate_across_seam(solid, ev, (face_key, uv), (normal, edge_tan))?;
    Ok((normal, curvature, rate))
}

/// The change of the curvature across the seam. A face without a tangent plane at the seam, such
/// as the top of a cone, gives 0, as its curvature does.
fn rate_across_seam(
    solid: &NamedSolid,
    ev: &EvaluatedPart,
    (face_key, uv): (&str, [f64; 2]),
    (normal, edge_tan): ([f64; 3], [f64; 3]),
) -> Result<f64, DomainError> {
    let directions = (normal, across_seam(normal, edge_tan));
    solid
        .body_face_curvature_rate(ev.scope(), ev.document_guid(), face_key, uv, directions)
        .map(Option::unwrap_or_default)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))
}

/// The unit direction in the face that is square to the seam.
fn across_seam(normal: [f64; 3], edge_tan: [f64; 3]) -> [f64; 3] {
    unit_or_x(cross(normal, unit_or_x(edge_tan)))
}

type FaceDiffSample = (
    [f64; 2],
    crate::kernel::body_queries::FaceDifferentialOutput,
);

fn eval_face_diff_at_point(
    solid: &NamedSolid,
    ev: &EvaluatedPart,
    face_key: &str,
    point: [f64; 3],
) -> Result<FaceDiffSample, DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let proj = solid
        .body_face_evaluate(scope, guid, face_key, FACE_EVAL_CLOSEST_POINT, &point)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    let uv = first_uv(proj.u_vs.as_deref());
    let diff = solid
        .body_face_evaluate_differential(scope, guid, face_key, FACE_EVAL_CURVATURE, &uv)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    Ok((uv, diff))
}

/// Curvature normal to the seam, or `None` when the kernel gave no sample. A missing sample is
/// not a flat face: a zero here would report false G2 continuity.
fn normal_curvature_across_seam(
    diff: &crate::kernel::body_queries::FaceDifferentialOutput,
    normal: [f64; 3],
    edge_tan: [f64; 3],
) -> Option<f64> {
    let c = diff.curvature.as_deref()?.first()?;
    let across = across_seam(normal, edge_tan);
    let (c1, c2) = (dot(across, c.dir1), dot(across, c.dir2));
    Some(c.k1 * c1 * c1 + c.k2 * c2 * c2)
}

fn fallback_face_normal(
    solid: &NamedSolid,
    ev: &EvaluatedPart,
    face_key: &str,
    uv: &[f64; 2],
) -> Result<[f64; 3], DomainError> {
    let out = solid
        .body_face_evaluate(
            ev.scope(),
            ev.document_guid(),
            face_key,
            FACE_EVAL_NORMAL_AT_PARAM,
            uv,
        )
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    first_xyz(out.normals.as_deref())
}

fn summarize_continuity(
    mode: &'static str,
    norm_name: &'static str,
    samples: Vec<ContinuitySample>,
    tol: Option<&ContinuityTolerances>,
) -> AnalysisContinuityResult {
    let (pos_tol, tan_tol, curv_tol) = continuity_tolerances(tol);
    let (max_g0, max_g1, max_g2) = max_continuity_deviations(&samples);
    let pass_g0 = max_g0 <= pos_tol;
    let pass_g1 = pass_g0 && max_g1 <= tan_tol;
    let pass_g2 = pass_g1 && max_g2 <= curv_tol;
    build_continuity_dto(
        (mode, norm_name),
        (max_g0, max_g1, max_g2),
        (pass_g0, pass_g1, pass_g2),
        samples,
    )
}

fn max_continuity_deviations(samples: &[ContinuitySample]) -> (f64, f64, f64) {
    samples.iter().fold((0.0, 0.0, 0.0), |(g0, g1, g2), s| {
        (
            g0.max(s.g0_gap),
            g1.max(s.g1_angle_deg),
            g2.max(s.g2_curv_diff),
        )
    })
}

fn build_continuity_dto(
    (mode, norm_name): (&'static str, &'static str),
    (max_g0_gap, max_g1_angle_deg, max_g2_curv_diff): (f64, f64, f64),
    (pass_g0, pass_g1, pass_g2): (bool, bool, bool),
    samples: Vec<ContinuitySample>,
) -> AnalysisContinuityResult {
    AnalysisContinuityResult {
        mode: mode.to_owned(),
        curvature_normalization: norm_name.to_owned(),
        max_g0_gap,
        max_g1_angle_deg,
        max_g2_curv_diff,
        pass_g0,
        pass_g1,
        pass_g2,
        achieved: achieved_label(pass_g0, pass_g1, pass_g2).to_owned(),
        samples: (!samples.is_empty()).then_some(samples),
        ..Default::default()
    }
}

fn achieved_label(pass_g0: bool, pass_g1: bool, pass_g2: bool) -> &'static str {
    match (pass_g0, pass_g1, pass_g2) {
        (_, _, true) => "G2",
        (_, true, _) => "G1",
        (true, _, _) => "G0",
        _ => "none",
    }
}

fn continuity_tolerances(t: Option<&ContinuityTolerances>) -> (f64, f64, f64) {
    let pos = t
        .map(|v| v.position)
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(PICK_HIT_TOL_CM);
    let tan = t
        .map(|v| v.tangent_deg)
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(0.5);
    let curv = t
        .map(|v| v.curvature_rel)
        .filter(|v| v.is_finite() && *v > 0.0)
        .unwrap_or(0.05);
    (pos, tan, curv)
}

fn first_uv(raw: Option<&[f64]>) -> [f64; 2] {
    match raw {
        Some(s) if s.len() >= 2 => [s[0], s[1]],
        _ => [0.5, 0.5],
    }
}

#[path = "wire_continuity_shared.rs"]
pub(crate) mod shared;

#[cfg(test)]
#[path = "wire_continuity_tests.rs"]
mod tests;
