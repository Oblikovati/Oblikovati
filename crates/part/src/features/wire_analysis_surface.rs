// SPDX-License-Identifier: GPL-2.0-only
//! Wave 8D-7 Part analysis (`measure`, `modelHealth`, `continuity`) and surface
//! (`surface.continuity`, `surface.worldToUv`) wire handlers.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::surfacing_feature::{SurfacingGeometryRef, resolve_surface_ref},
    features::{
        wire_ext::{decode_json, encode_json, wire_body_queries::body_at},
        wire_helpers::wire_err,
    },
    surfacing::{
        ClassAContinuityTolerances, SurfaceBoundaryEdge,
        align_rebuild::measure_surface_edge_continuity, primary_surfaces::NurbsSurfacePatch,
    },
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DomainError;
use serde::{Deserialize, Serialize};

/// Wire method name for surface-to-surface edge continuity inspection.
pub const METHOD_SURFACE_CONTINUITY: &str = "surface.continuity";
/// Wire method name for world-space point to parametric `(u, v)` projection.
pub const METHOD_SURFACE_WORLD_TO_UV: &str = "surface.worldToUv";

pub(super) fn try_dispatch(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    json: &str,
) -> Option<Result<String, DomainError>> {
    Some(match method {
        METHOD_SURFACE_CONTINUITY => handle_surface_continuity(doc, eval, json),
        METHOD_SURFACE_WORLD_TO_UV => handle_world_to_uv(doc, json),
        _ => return None,
    })
}

fn default_samples() -> usize {
    17
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SurfaceContReq {
    body_a: String,
    edge_a: SurfaceBoundaryEdge,
    body_b: String,
    edge_b: SurfaceBoundaryEdge,
    #[serde(default = "default_samples")]
    samples: usize,
    #[serde(default)]
    face_index_a: usize,
    #[serde(default)]
    face_index_b: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SurfaceContRes {
    max_gap: f64,
    max_angle_deg: f64,
    max_curvature_diff: f64,
    g0: bool,
    g1: bool,
    g2: bool,
    samples: usize,
}

fn resolve_patch(
    doc: &PartDocument,
    name: &str,
    face_index: usize,
) -> Result<NurbsSurfacePatch, DomainError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(wire_err("surface body", "name must not be empty"));
    }
    let snap = doc.to_eval_snapshot();
    let direct = SurfacingGeometryRef::surface_body(trimmed, face_index);
    if let Ok(patch) = resolve_surface_ref(&snap, &direct) {
        return Ok(patch);
    }
    if let Some(num) = trimmed
        .strip_prefix("Srf")
        .and_then(|s| s.parse::<usize>().ok())
        && num > 0
    {
        let mut count = 0usize;
        for feat in doc.features().features() {
            if let crate::feature::part::PartFeatureDefinition::Surfacing(def) = feat.definition()
                && def.in_place_target_feature_name().is_none()
                && def.operation().build_patch().is_ok()
            {
                count += 1;
                if count == num {
                    let rf = SurfacingGeometryRef::surface_body(feat.name(), face_index);
                    return resolve_surface_ref(&snap, &rf).map_err(|e| wire_err("surface", e));
                }
            }
        }
    }
    Err(wire_err("surface body", format!("{trimmed:?} not found")))
}

fn handle_surface_continuity(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    if let Ok(val) = serde_json::from_str::<serde_json::Value>(json)
        && val.get("a").is_some()
        && val.get("b").is_some()
    {
        return crate::features::wire_continuity::handle_continuity(doc, eval, json);
    }
    let args: SurfaceContReq = decode_json(METHOD_SURFACE_CONTINUITY, json)?;
    let pa = resolve_patch(doc, &args.body_a, args.face_index_a)?;
    let pb = resolve_patch(doc, &args.body_b, args.face_index_b)?;
    let rep = measure_surface_edge_continuity(&pa, args.edge_a, &pb, args.edge_b, args.samples)
        .map_err(|e| wire_err(METHOD_SURFACE_CONTINUITY, e))?;
    let tol = ClassAContinuityTolerances::default();
    let max_gap = rep.max_position_gap_mm * 0.1;
    let g0 = tol.passes_g0(max_gap);
    let g1 = g0 && tol.passes_g1(rep.max_tangent_angle_deg);
    let g2 = g1
        && rep.max_curvature_rel_err.is_finite()
        && rep.max_curvature_rel_err <= tol.curvature_ratio;
    encode_json(&SurfaceContRes {
        max_gap,
        max_angle_deg: rep.max_tangent_angle_deg,
        max_curvature_diff: rep.max_curvature_rel_err,
        g0,
        g1,
        g2,
        samples: rep.samples,
    })
}

fn evaluate_continuity_samples(
    evaluated: &crate::eval::EvaluatedPart,
    body_a: &crate::kernel::NamedSolid,
    ref_a: &ContinuityEntityRef,
    body_b: &crate::kernel::NamedSolid,
    ref_b: &ContinuityEntityRef,
    norm: &str,
    requested_samples: i64,
) -> Result<(&'static str, Vec<ContinuitySample>), DomainError> {
    let scope = evaluated.scope();
    let guid = evaluated.document_guid();
    let edge_a = if !ref_a.edge_key.trim().is_empty() {
        ref_a.edge_key.trim().to_owned()
    } else {
        body_a
            .edge_wire_key_at(scope, guid, 0)
            .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?
    };
    let edge_b = if !ref_b.edge_key.trim().is_empty() {
        ref_b.edge_key.trim().to_owned()
    } else {
        body_b
            .edge_wire_key_at(scope, guid, 0)
            .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?
    };
    let range_a = body_a
        .body_edge_evaluate(scope, guid, &edge_a, EDGE_EVAL_POINT, &[])
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?
        .param_range;
    let range_b = body_b
        .body_edge_evaluate(scope, guid, &edge_b, EDGE_EVAL_POINT, &[])
        .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?
        .param_range;
    let count = usize::try_from(requested_samples).unwrap_or(5).clamp(2, 65);
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let u = i as f64 / (count - 1) as f64;
        let ta = range_a[0] + (range_a[1] - range_a[0]) * u;
        let tb = range_b[0] + (range_b[1] - range_b[0]) * u;
        let ea = body_a
            .body_edge_evaluate(scope, guid, &edge_a, EDGE_EVAL_CURVATURE, &[ta])
            .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
        let eb = body_b
            .body_edge_evaluate(scope, guid, &edge_b, EDGE_EVAL_CURVATURE, &[tb])
            .map_err(|e| wire_err(METHOD_ANALYSIS_CONTINUITY, e))?;
        let pa = first_pt(ea.points.as_deref());
        let pb = first_pt(eb.points.as_deref());
        let da = first_pt(ea.tangents.as_deref());
        let db = first_pt(eb.tangents.as_deref());
        let ka = ea
            .curvatures
            .as_deref()
            .and_then(|c| c.first())
            .copied()
            .unwrap_or(0.0);
        let kb = eb
            .curvatures
            .as_deref()
            .and_then(|c| c.first())
            .copied()
            .unwrap_or(0.0);
        out.push(ContinuitySample {
            t: ta,
            point_a: pa,
            point_b: pb,
            g0_gap: ((pa[0] - pb[0]).powi(2) + (pa[1] - pb[1]).powi(2) + (pa[2] - pb[2]).powi(2))
                .sqrt(),
            g1_angle_deg: vec_angle_deg(da, db),
            g2_curv_diff: norm_curv_diff(norm, ka, kb),
            g3_rate_diff: 0.0,
        });
    }
    let mode = if !ref_a.face_key.is_empty() && !ref_b.face_key.is_empty() {
        "surfaceEdge"
    } else {
        "curveEndpoint"
    };
    Ok((mode, out))
}

fn first_pt(flat: Option<&[f64]>) -> [f64; 3] {
    flat.filter(|s| s.len() >= 3)
        .map_or([0.0; 3], |s| [s[0], s[1], s[2]])
}

fn vec_angle_deg(a: [f64; 3], b: [f64; 3]) -> f64 {
    let la = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt();
    let lb = (b[0] * b[0] + b[1] * b[1] + b[2] * b[2]).sqrt();
    if la <= crate::tolerances::SINGULARITY_TOL || lb <= crate::tolerances::SINGULARITY_TOL {
        return 0.0;
    }
    let cos = ((a[0] * b[0] + a[1] * b[1] + a[2] * b[2]) / (la * lb)).clamp(-1.0, 1.0);
    cos.abs().acos().to_degrees()
}

fn norm_curv_diff(norm: &str, ka: f64, kb: f64) -> f64 {
    if ka.abs() <= crate::tolerances::SINGULARITY_TOL
        && kb.abs() <= crate::tolerances::SINGULARITY_TOL
    {
        return 0.0;
    }
    let denom = match norm {
        CURVATURE_NORM_SUM => ka.abs() + kb.abs(),
        CURVATURE_NORM_RELATIVE => ka.abs(),
        _ => ka.abs().max(kb.abs()),
    };
    if denom <= crate::tolerances::SINGULARITY_TOL {
        (ka - kb).abs()
    } else {
        (ka - kb).abs() / denom
    }
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct WorldToUvReq {
    body: String,
    #[serde(default)]
    face_index: usize,
    #[serde(default)]
    point: Option<[f64; 3]>,
    #[serde(default)]
    points: Option<Vec<[f64; 3]>>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WorldToUvPt {
    u: f64,
    v: f64,
    point: [f64; 3],
    distance: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WorldToUvBatch {
    results: Vec<WorldToUvPt>,
}

fn handle_world_to_uv(doc: &PartDocument, json: &str) -> Result<String, DomainError> {
    let args: WorldToUvReq = decode_json(METHOD_SURFACE_WORLD_TO_UV, json)?;
    let patch = resolve_patch(doc, &args.body, args.face_index)?;
    let project = |p: [f64; 3]| -> Result<WorldToUvPt, DomainError> {
        if !p.iter().all(|v| v.is_finite()) {
            return Err(wire_err(
                METHOD_SURFACE_WORLD_TO_UV,
                "non-finite coordinates",
            ));
        }
        let ([u, v], point, distance) = patch.closest_point_uv(p);
        Ok(WorldToUvPt {
            u,
            v,
            point,
            distance,
        })
    };
    match (args.point, args.points) {
        (Some(pt), None) => encode_json(&project(pt)?),
        (None, Some(pts)) => {
            let results: Result<Vec<_>, _> = pts.into_iter().map(project).collect();
            encode_json(&WorldToUvBatch { results: results? })
        }
        _ => Err(wire_err(
            METHOD_SURFACE_WORLD_TO_UV,
            "specify exactly one of `point` or `points`",
        )),
    }
}
