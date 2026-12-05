// SPDX-License-Identifier: GPL-2.0-only
//! Surfacing geometric queries: `surface.continuity` (Gap 19, #4254) and
//! `surface.worldToUv` (Gap 17, #4256).

use crate::{PartTopologyAccess, PartUpdateAccess, encode};
use oblikovati_api::Error;
use oblikovati_model::{
    feature::{
        surfacing_feature::{SurfacingGeometryRef, resolve_surface_ref},
        work_geometry::WorkGeometryDefinition,
    },
    history::DocumentSnapshot,
    surfacing::{
        ClassAContinuityTolerances, SurfaceBoundaryEdge,
        align_rebuild::measure_surface_edge_continuity, primary_surfaces::NurbsSurfacePatch,
    },
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::{Deserialize, Serialize};

mod continuity;
mod continuity_eval;
pub use continuity::METHOD_ANALYSIS_CONTINUITY;

/// Automation method name for surface-to-surface edge continuity measurement.
pub const METHOD_SURFACE_CONTINUITY: &str = "surface.continuity";
/// Automation method name for world-space 3D point to parametric `(u, v)` projection.
pub const METHOD_SURFACE_WORLD_TO_UV: &str = "surface.worldToUv";

/// Surface query routes owned by `FileHost`.
pub const SURFACE_QUERY_METHODS: [&str; 3] = [
    METHOD_ANALYSIS_CONTINUITY,
    METHOD_SURFACE_CONTINUITY,
    METHOD_SURFACE_WORLD_TO_UV,
];

const DEFAULT_CONTINUITY_SAMPLES: usize = 17;

fn default_continuity_samples() -> usize {
    DEFAULT_CONTINUITY_SAMPLES
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SurfaceContinuityArgs {
    #[serde(default)]
    document: Option<u64>,
    body_a: String,
    edge_a: SurfaceBoundaryEdge,
    body_b: String,
    edge_b: SurfaceBoundaryEdge,
    #[serde(default = "default_continuity_samples")]
    samples: usize,
    #[serde(default)]
    face_index_a: usize,
    #[serde(default)]
    face_index_b: usize,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct SurfaceContinuityResult {
    max_gap: f64,
    max_angle_deg: f64,
    max_curvature_diff: f64,
    g0: bool,
    g1: bool,
    g2: bool,
    samples: usize,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct SurfaceWorldToUvArgs {
    #[serde(default)]
    document: Option<u64>,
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
struct WorldToUvPointResult {
    u: f64,
    v: f64,
    point: [f64; 3],
    distance: f64,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct WorldToUvBatchResult {
    results: Vec<WorldToUvPointResult>,
}

pub(crate) fn query<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    method: &str,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    match method {
        METHOD_ANALYSIS_CONTINUITY => {
            continuity::handle_analysis_continuity(files, part_update, part_topology, encoded)
        }
        METHOD_SURFACE_CONTINUITY => {
            if let Ok(val) = serde_json::from_slice::<serde_json::Value>(encoded)
                && val.get("a").is_some()
                && val.get("b").is_some()
            {
                return continuity::handle_analysis_continuity(
                    files,
                    part_update,
                    part_topology,
                    encoded,
                );
            }
            let args: SurfaceContinuityArgs = serde_json::from_slice(encoded)
                .map_err(|cause| Error(format!("{method}: {cause}")))?;
            let document = resolve_document(files, args.document)?;
            let patch_a = resolve_patch_by_name(
                files,
                part_update,
                part_topology,
                document,
                &args.body_a,
                args.face_index_a,
            )?;
            let patch_b = resolve_patch_by_name(
                files,
                part_update,
                part_topology,
                document,
                &args.body_b,
                args.face_index_b,
            )?;
            let report = measure_surface_edge_continuity(
                &patch_a,
                args.edge_a,
                &patch_b,
                args.edge_b,
                args.samples,
            )
            .map_err(Error)?;
            let tol = ClassAContinuityTolerances::default();
            // Align `maxGap` with `alignReport.gapBefore`/`gapAfter` and `surface.worldToUv`
            // (raw patch units; `measure_surface_edge_continuity` applies an internal cm->mm 10x).
            let max_gap = report.max_position_gap_mm * 0.1;
            let g0 = tol.passes_g0(max_gap);
            let g1 = g0 && tol.passes_g1(report.max_tangent_angle_deg);
            let g2 = g1
                && report.max_curvature_rel_err.is_finite()
                && report.max_curvature_rel_err <= tol.curvature_ratio;
            encode(&SurfaceContinuityResult {
                max_gap,
                max_angle_deg: report.max_tangent_angle_deg,
                max_curvature_diff: report.max_curvature_rel_err,
                g0,
                g1,
                g2,
                samples: report.samples,
            })
        }
        METHOD_SURFACE_WORLD_TO_UV => {
            let args: SurfaceWorldToUvArgs = serde_json::from_slice(encoded)
                .map_err(|cause| Error(format!("{method}: {cause}")))?;
            let document = resolve_document(files, args.document)?;
            let patch = resolve_patch_by_name(
                files,
                part_update,
                part_topology,
                document,
                &args.body,
                args.face_index,
            )?;
            match (args.point, args.points) {
                (Some(pt), None) => {
                    require_finite(pt, "point")?;
                    encode(&project_single(&patch, pt))
                }
                (None, Some(pts)) => {
                    let mut results = Vec::with_capacity(pts.len());
                    for (idx, pt) in pts.into_iter().enumerate() {
                        require_finite(pt, &format!("points[{idx}]"))?;
                        results.push(project_single(&patch, pt));
                    }
                    encode(&WorldToUvBatchResult { results })
                }
                (Some(_), Some(_)) => Err(Error(
                    "surface.worldToUv: specify either `point` or `points`, not both".into(),
                )),
                (None, None) => Err(Error(
                    "surface.worldToUv: missing `point` or `points`".into(),
                )),
            }
        }
        _ => Err(Error(format!(
            "surface query {method:?}: expected {SURFACE_QUERY_METHODS:?}"
        ))),
    }
}

fn project_single(patch: &NurbsSurfacePatch, target: [f64; 3]) -> WorldToUvPointResult {
    let ([u, v], point, distance) = patch.closest_point_uv(target);
    WorldToUvPointResult {
        u,
        v,
        point,
        distance,
    }
}

fn require_finite(pt: [f64; 3], label: &str) -> Result<(), Error> {
    if pt.iter().all(|v| v.is_finite()) {
        Ok(())
    } else {
        Err(Error(format!(
            "{label}: expected 3 finite coordinates [x, y, z]"
        )))
    }
}

fn resolve_document<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    explicit: Option<u64>,
) -> Result<u64, Error> {
    match explicit {
        Some(doc) => {
            let _ = files
                .workspace()
                .session(doc)
                .map_err(|cause| Error(cause.to_string()))?;
            Ok(doc)
        }
        None => crate::part_owner::active_part(files),
    }
}

fn resolve_patch_by_name<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    document: u64,
    name: &str,
    face_index: usize,
) -> Result<NurbsSurfacePatch, Error> {
    let trimmed = name.trim();
    if trimmed.is_empty() {
        return Err(Error("surface reference name must not be empty".into()));
    }
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot()
        .clone();

    let direct_ref = SurfacingGeometryRef::surface_body(trimmed, face_index);
    if let Ok(patch) = resolve_surface_ref(&snapshot, &direct_ref) {
        return Ok(patch);
    }

    if let Some(feature_name) = resolve_body_name_to_feature(
        files,
        part_update,
        part_topology,
        document,
        &snapshot,
        trimmed,
    ) {
        let body_ref = SurfacingGeometryRef::surface_body(feature_name, face_index);
        return resolve_surface_ref(&snapshot, &body_ref).map_err(Error);
    }

    if let Some(feature_name) = resolve_srf_index_to_feature(&snapshot, trimmed) {
        let body_ref = SurfacingGeometryRef::surface_body(feature_name, face_index);
        return resolve_surface_ref(&snapshot, &body_ref).map_err(Error);
    }

    Err(Error(format!(
        "surface body or feature {trimmed:?} not found in document {document}"
    )))
}

fn resolve_body_name_to_feature<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    document: u64,
    snapshot: &DocumentSnapshot,
    body_name: &str,
) -> Option<String> {
    let owner: &mut dyn PartUpdateAccess<O, W, F> = match part_update.as_deref_mut() {
        Some(owner) => owner,
        None => part_topology.as_deref_mut()?,
    };
    owner.ensure_part(files, document).ok()?;
    let workspace = files.workspace();
    let session = workspace.session(document).ok()?;
    let guid = workspace.identity(document).ok()?.internal_name;
    let evaluation = owner.current_part(files, document).ok()?;

    let mut solid_idx = 0usize;
    let mut surface_idx = 0usize;
    for (feature_id, body) in evaluation.ordered_body_outputs() {
        let default_name = if body.is_surface() {
            surface_idx += 1;
            format!("Srf{surface_idx}")
        } else {
            solid_idx += 1;
            format!("Solid{solid_idx}")
        };
        let custom_name = body
            .body_reference_key(session.history(), guid)
            .ok()
            .and_then(|bytes| {
                let key = hex_encode(bytes);
                files.body_display_metadata(document, &key).ok()
            })
            .and_then(|(custom, _)| custom);
        let effective_name = custom_name.unwrap_or(default_name.as_str());
        if effective_name == body_name {
            return snapshot
                .work_geometry
                .features()
                .iter()
                .find(|f| f.id() == feature_id)
                .map(|f| f.name().to_owned());
        }
    }
    None
}

fn resolve_srf_index_to_feature(snapshot: &DocumentSnapshot, name: &str) -> Option<String> {
    let suffix = name.strip_prefix("Srf")?;
    let one_based: usize = suffix.parse().ok()?;
    if one_based == 0 {
        return None;
    }
    let mut count = 0usize;
    for feat in snapshot.work_geometry.features() {
        if let WorkGeometryDefinition::Surfacing(def) = feat.definition()
            && def.in_place_target_feature_name().is_none()
            && def.operation().build_patch().is_ok()
        {
            count += 1;
            if count == one_based {
                return Some(feat.name().to_owned());
            }
        }
    }
    None
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}
