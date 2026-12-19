// SPDX-License-Identifier: GPL-2.0-only
//! Multi-sample geometric continuity analysis (`analysis.continuity`) across B-Rep surface
//! boundary edges and curve endpoints (#4304).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{
        wire_continuity_curve::{
            CurvatureNormMode, angle_between_deg, first_xyz, resolve_edge_key,
            sample_curve_endpoints, uniform_params, unit_or_x,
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
    tolerances::{PICK_HIT_TOL_CM, PLANARITY_SEW_TOL},
    vec3::{cross, dist, dot},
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
    let summary = summarize_continuity(mode, norm_name, samples, args.tolerances.as_deref());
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

fn sample_surface_edges(
    solid_a: &NamedSolid,
    solid_b: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &AnalysisContinuityArgs,
    count: usize,
    norm: CurvatureNormMode,
) -> Result<Vec<ContinuitySample>, DomainError> {
    let edge_a = resolve_edge_key(solid_a, evaluated, &args.a.edge_key)?;
    let (face_a, face_b) = resolve_face_pair(solid_a, solid_b, evaluated, args, &edge_a)?;
    let edge_b = (!args.b.edge_key.trim().is_empty()).then(|| args.b.edge_key.trim().to_owned());
    let align_shell = solid_a.is_surface() || solid_b.is_surface();
    let ctx = SeamEvalCtx {
        solid_a,
        solid_b,
        evaluated,
        face_a,
        face_b,
        edge_b,
        align_shell,
        norm,
    };
    collect_seam_samples(&ctx, &edge_a, count)
}

fn collect_seam_samples(
    ctx: &SeamEvalCtx<'_>,
    edge_a: &str,
    count: usize,
) -> Result<Vec<ContinuitySample>, DomainError> {
    let (params, pts_a, tans_a) =
        evaluate_edge_tangents(ctx.solid_a, ctx.evaluated, edge_a, count)?;
    let mut out = Vec::with_capacity(params.len());
    for (i, &t) in params.iter().enumerate() {
        let pa = [pts_a[i * 3], pts_a[i * 3 + 1], pts_a[i * 3 + 2]];
        let tan = [tans_a[i * 3], tans_a[i * 3 + 1], tans_a[i * 3 + 2]];
        out.push(eval_one_seam_sample(ctx, t, pa, tan)?);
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
    t: f64,
    pa: [f64; 3],
    tan: [f64; 3],
) -> Result<ContinuitySample, DomainError> {
    let pb = project_to_partner(
        ctx.solid_b,
        ctx.evaluated,
        ctx.edge_b.as_deref(),
        &ctx.face_b,
        pa,
    )?;
    let (na, ka) = face_seam_normal_and_curv(ctx.solid_a, ctx.evaluated, &ctx.face_a, pa, tan)?;
    let (nb, kb) = face_seam_normal_and_curv(ctx.solid_b, ctx.evaluated, &ctx.face_b, pb, tan)?;
    let sign = partner_normal_sign(ctx.align_shell, na, nb);
    let nb_adj = [nb[0] * sign, nb[1] * sign, nb[2] * sign];
    Ok(ContinuitySample {
        t,
        point_a: pa,
        point_b: pb,
        g0_gap: dist(pa, pb),
        g1_angle_deg: angle_between_deg(na, nb_adj),
        g2_curv_diff: ctx.norm.diff(ka, kb * sign),
        g3_rate_diff: 0.0,
    })
}

fn resolve_face_pair(
    solid_a: &NamedSolid,
    solid_b: &NamedSolid,
    evaluated: &EvaluatedPart,
    args: &AnalysisContinuityArgs,
    edge_a: &str,
) -> Result<(String, String), DomainError> {
    if args.a.face_key.trim().is_empty() && args.b.face_key.trim().is_empty() {
        let inc_a = incident_face_keys(solid_a, evaluated, edge_a);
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
    if let Some(ek) = edge_hint
        && let Some(first) = incident_face_keys(solid, evaluated, ek).into_iter().next()
    {
        return Ok(first);
    }
    solid
        .face_wire_key_at(evaluated.scope(), evaluated.document_guid(), 0)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))
}

pub(super) fn incident_face_keys(
    solid: &NamedSolid,
    ev: &EvaluatedPart,
    edge_key: &str,
) -> Vec<String> {
    let Some(mid) = edge_midpoint(solid, ev, edge_key) else {
        return Vec::new();
    };
    solid
        .face_reference_keys(ev.scope(), ev.document_guid())
        .unwrap_or_default()
        .into_iter()
        .map(|raw| crate::kernel::body_queries::hex_key(&raw))
        .filter(|fk| face_touches_point(solid, ev, fk, mid))
        .collect()
}

fn edge_midpoint(solid: &NamedSolid, ev: &EvaluatedPart, edge_key: &str) -> Option<[f64; 3]> {
    solid
        .body_edge_evaluate(
            ev.scope(),
            ev.document_guid(),
            edge_key,
            EDGE_EVAL_POINT,
            &[],
        )
        .ok()
        .and_then(|r| first_xyz(r.points.as_deref()).ok())
}

fn face_touches_point(
    solid: &NamedSolid,
    evaluated: &EvaluatedPart,
    face_key: &str,
    pt: [f64; 3],
) -> bool {
    let (scope, guid) = (evaluated.scope(), evaluated.document_guid());
    solid
        .body_face_evaluate(scope, guid, face_key, FACE_EVAL_CLOSEST_POINT, &pt)
        .ok()
        .and_then(|r| first_xyz(r.points.as_deref()).ok())
        .is_some_and(|proj| dist(proj, pt) <= PLANARITY_SEW_TOL)
}

type EdgeTangentSamples = (Vec<f64>, Vec<f64>, Vec<f64>);

fn evaluate_edge_tangents(
    solid: &NamedSolid,
    ev: &EvaluatedPart,
    key: &str,
    count: usize,
) -> Result<EdgeTangentSamples, DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let r0 = solid
        .body_edge_evaluate(scope, guid, key, EDGE_EVAL_POINT, &[])
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    let params = uniform_params(r0.param_range, count);
    let out = solid
        .body_edge_evaluate(scope, guid, key, EDGE_EVAL_TANGENT, &params)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    Ok((
        params,
        out.points.unwrap_or_default(),
        out.tangents.unwrap_or_default(),
    ))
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

fn face_seam_normal_and_curv(
    solid: &NamedSolid,
    ev: &EvaluatedPart,
    face_key: &str,
    point: [f64; 3],
    edge_tan: [f64; 3],
) -> Result<([f64; 3], f64), DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let proj = solid
        .body_face_evaluate(scope, guid, face_key, FACE_EVAL_CLOSEST_POINT, &point)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    let uv = first_uv(proj.u_vs.as_deref());
    let diff = solid
        .body_face_evaluate_differential(scope, guid, face_key, FACE_EVAL_CURVATURE, &uv)
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
    let normal = first_xyz(diff.normals.as_deref())
        .or_else(|_| fallback_face_normal(solid, ev, face_key, &uv))?;
    Ok((
        normal,
        normal_curvature_across_seam(&diff, normal, edge_tan),
    ))
}

fn normal_curvature_across_seam(
    diff: &crate::kernel::body_queries::FaceDifferentialOutput,
    normal: [f64; 3],
    edge_tan: [f64; 3],
) -> f64 {
    let Some(c) = diff.curvature.as_deref().and_then(|list| list.first()) else {
        return 0.0;
    };
    let across = unit_or_x(cross(normal, unit_or_x(edge_tan)));
    let (c1, c2) = (dot(across, c.dir1), dot(across, c.dir2));
    c.k1 * c1 * c1 + c.k2 * c2 * c2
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
        mode,
        norm_name,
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
    mode: &'static str,
    norm_name: &'static str,
    (max_g0_gap, max_g1_angle_deg, max_g2_curv_diff): (f64, f64, f64),
    (pass_g0, pass_g1, pass_g2): (bool, bool, bool),
    samples: Vec<ContinuitySample>,
) -> AnalysisContinuityResult {
    let achieved = achieved_label(pass_g0, pass_g1, pass_g2).to_owned();
    let samples = (!samples.is_empty()).then_some(samples);
    AnalysisContinuityResult {
        mode: mode.to_owned(),
        curvature_normalization: norm_name.to_owned(),
        max_g0_gap,
        max_g1_angle_deg,
        max_g2_curv_diff,
        pass_g0,
        pass_g1,
        pass_g2,
        achieved,
        samples,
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
