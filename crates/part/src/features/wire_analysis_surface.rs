// SPDX-License-Identifier: GPL-2.0-only
//! Wave 8D-7 Part analysis (`measure`, `modelHealth`, `continuity`) and surface
//! (`surface.continuity`, `surface.worldToUv`) wire handlers.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::surfacing_feature::{SurfacingGeometryRef, resolve_surface_ref},
    features::{
        wire_ext::{decode_json, encode_json},
        wire_helpers::wire_err,
        wire_surfacing_refs::live_sources,
    },
    surfacing::{
        ClassAContinuityTolerances, SurfaceBoundaryEdge,
        align_rebuild::measure_surface_edge_continuity, primary_surfaces::NurbsSurfacePatch,
    },
};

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
        METHOD_SURFACE_WORLD_TO_UV => handle_world_to_uv(doc, eval, json),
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
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    name: &str,
    face_index: usize,
) -> Result<NurbsSurfacePatch, DomainError> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(wire_err("surface body", "name must not be empty"));
    }
    let snap = live_sources(doc, eval, [])?;
    let direct = SurfacingGeometryRef::surface_body(trimmed, face_index);
    if let Ok(patch) = resolve_surface_ref(&snap, &direct) {
        return Ok(patch);
    }
    if let Some(patch) = resolve_numbered_srf_patch(doc, &snap, trimmed, face_index) {
        return patch;
    }
    Err(wire_err("surface body", format!("{trimmed:?} not found")))
}

fn resolve_numbered_srf_patch(
    doc: &PartDocument,
    snap: &crate::history::DocumentSnapshot,
    trimmed: &str,
    face_index: usize,
) -> Option<Result<NurbsSurfacePatch, DomainError>> {
    let num = trimmed.strip_prefix("Srf")?.parse::<usize>().ok()?;
    let feat = doc
        .features()
        .features()
        .iter()
        .filter(|f| is_surface_body_def(f.definition()))
        .nth(num.checked_sub(1)?)?;
    let rf = SurfacingGeometryRef::surface_body(feat.name(), face_index);
    Some(resolve_surface_ref(snap, &rf).map_err(|e| wire_err("surface", e)))
}

fn is_surface_body_def(def: &crate::feature::part::PartFeatureDefinition) -> bool {
    matches!(
        def,
        crate::feature::part::PartFeatureDefinition::Surfacing(def)
            if def.in_place_target_feature_name().is_none() && def.operation().build_patch().is_ok()
    )
}

fn has_ab_continuity_args(json: &str) -> bool {
    serde_json::from_str::<serde_json::Value>(json)
        .is_ok_and(|val| val.get("a").is_some() && val.get("b").is_some())
}

fn handle_surface_continuity(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    if has_ab_continuity_args(json) {
        return crate::features::wire_continuity::handle_continuity(doc, eval, json);
    }
    let args: SurfaceContReq = decode_json(METHOD_SURFACE_CONTINUITY, json)?;
    let pa = resolve_patch(doc, eval, &args.body_a, args.face_index_a)?;
    let pb = resolve_patch(doc, eval, &args.body_b, args.face_index_b)?;
    encode_json(&measure_surface_cont_res(&pa, &pb, &args)?)
}

fn measure_surface_cont_res(
    pa: &NurbsSurfacePatch,
    pb: &NurbsSurfacePatch,
    args: &SurfaceContReq,
) -> Result<SurfaceContRes, DomainError> {
    let rep = measure_surface_edge_continuity(pa, args.edge_a, pb, args.edge_b, args.samples)
        .map_err(|e| wire_err(METHOD_SURFACE_CONTINUITY, e))?;
    Ok(surface_cont_response((
        rep.max_position_gap_mm,
        rep.max_tangent_angle_deg,
        rep.max_curvature_rel_err,
        rep.samples,
    )))
}

fn surface_cont_response(
    (max_position_gap_mm, max_angle_deg, max_curvature_diff, samples): (f64, f64, f64, usize),
) -> SurfaceContRes {
    let tol = ClassAContinuityTolerances::default();
    let max_gap = max_position_gap_mm * 0.1;
    let g0 = tol.passes_g0(max_gap);
    let g1 = g0 && tol.passes_g1(max_angle_deg);
    let g2 = g1 && max_curvature_diff.is_finite() && max_curvature_diff <= tol.curvature_ratio;
    SurfaceContRes {
        max_gap,
        max_angle_deg,
        max_curvature_diff,
        g0,
        g1,
        g2,
        samples,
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

fn project_world_to_uv(patch: &NurbsSurfacePatch, p: [f64; 3]) -> Result<WorldToUvPt, DomainError> {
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
}

fn handle_world_to_uv(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    json: &str,
) -> Result<String, DomainError> {
    let args: WorldToUvReq = decode_json(METHOD_SURFACE_WORLD_TO_UV, json)?;
    let patch = resolve_patch(doc, eval, &args.body, args.face_index)?;
    match (args.point, args.points) {
        (Some(pt), None) => encode_json(&project_world_to_uv(&patch, pt)?),
        (None, Some(pts)) => {
            let results = pts.into_iter().map(|p| project_world_to_uv(&patch, p));
            let results = results.collect::<Result<Vec<_>, _>>()?;
            encode_json(&WorldToUvBatch { results })
        }
        _ => Err(wire_err(
            METHOD_SURFACE_WORLD_TO_UV,
            "specify exactly one of `point` or `points`",
        )),
    }
}
