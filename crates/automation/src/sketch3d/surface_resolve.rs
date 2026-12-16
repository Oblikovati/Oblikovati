// SPDX-License-Identifier: GPL-2.0-only
//! Document face & work-plane resolver for `sketch3d.addSurfaceCurve`.

use super::surface_eval::{ResolvedSurface, normalize3, ortho_basis};
use crate::{PartTopologyAccess, PartUpdateAccess};
use oblikovati_api::{
    Error,
    wire::{FACE_EVAL_NORMAL_AT_PARAM, FACE_EVAL_TANGENTS},
};
use oblikovati_martensite::NamedSolid;
use oblikovati_model::{
    feature::{
        FeatureId,
        surfacing_feature::{SurfacingGeometryRef, resolve_surface_ref, resolve_work_plane_ref},
    },
    history::{DocumentEditHistory, DocumentSnapshot},
    identity::DocumentGuid,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};

/// Resolve a face reference (hex face key, `"featureName"`, `"featureName:faceIndex"`, or
/// `"bodyIndex:faceIndex"`) against evaluated B-Rep bodies or document surfacing features.
pub(super) fn resolve_face_target<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    document: u64,
    raw_ref: &str,
) -> Result<ResolvedSurface, Error> {
    let trimmed = raw_ref.trim();
    if trimmed.is_empty() {
        return Err(Error(
            "sketch3d.addSurfaceCurve: empty face reference".into(),
        ));
    }
    if let Some(surface) =
        try_resolve_brep_face(files, part_update, part_topology, document, trimmed)?
    {
        return Ok(surface);
    }
    let snapshot = files
        .workspace()
        .session(document)
        .map_err(|e| Error(e.to_string()))?
        .snapshot()
        .clone();
    let (base, face_index) = split_name_and_index(trimmed);
    let geo_ref = SurfacingGeometryRef::surface_body(base, face_index);
    if let Ok(patch) = resolve_surface_ref(&snapshot, &geo_ref) {
        return Ok(ResolvedSurface::Patch {
            body_name: base.to_string(),
            face_index,
            patch,
        });
    }
    if let Ok(plane) = resolve_plane_target(&snapshot, trimmed) {
        return Ok(plane);
    }
    Err(Error(format!(
        "sketch3d.addSurfaceCurve: face reference {trimmed:?} not found in document {document}"
    )))
}

/// Resolve a work-plane reference (`"XY Plane"`, `"YZ Plane"`, `"XZ Plane"`, or user work plane).
pub(super) fn resolve_plane_target(
    snapshot: &DocumentSnapshot,
    raw_ref: &str,
) -> Result<ResolvedSurface, Error> {
    let trimmed = raw_ref.trim();
    if let Some((origin, x_axis, y_axis, normal)) = origin_plane(trimmed) {
        return Ok(ResolvedSurface::Plane {
            body_name: trimmed.to_string(),
            face_index: 0,
            origin,
            x_axis,
            y_axis,
            normal,
        });
    }
    let geo_ref = SurfacingGeometryRef::work_plane(trimmed);
    let (origin, normal) = resolve_work_plane_ref(snapshot, &geo_ref).map_err(Error)?;
    let n = normalize3(normal);
    let (x_axis, y_axis) = ortho_basis(n);
    Ok(ResolvedSurface::Plane {
        body_name: trimmed.to_string(),
        face_index: 0,
        origin,
        x_axis,
        y_axis,
        normal: n,
    })
}

fn try_resolve_brep_face<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    document: u64,
    trimmed: &str,
) -> Result<Option<ResolvedSurface>, Error> {
    let owner: &mut dyn PartUpdateAccess<O, W, F> = match part_update.as_deref_mut() {
        Some(o) => o,
        None => match part_topology.as_deref_mut() {
            Some(o) => o,
            None => return Ok(None),
        },
    };
    if owner.ensure_part(files, document).is_err() {
        return Ok(None);
    }
    let workspace = files.workspace();
    let Ok(session) = workspace.session(document) else {
        return Ok(None);
    };
    let Ok(guid) = workspace.identity(document).map(|id| id.internal_name) else {
        return Ok(None);
    };
    let history = session.history();
    let snapshot = session.snapshot();
    let Ok(evaluation) = owner.current_part(files, document) else {
        return Ok(None);
    };

    for (body_idx, (fid, body)) in evaluation.ordered_body_outputs().enumerate() {
        let Ok(face_keys) = body.face_reference_keys(history, guid) else {
            continue;
        };
        for (fi, raw_key) in face_keys.iter().enumerate() {
            let hex = hex_encode(raw_key);
            if hex.eq_ignore_ascii_case(trimmed) {
                let name = feature_name_or_default(snapshot, fid, body_idx, body.is_surface());
                return sample_brep_face(body, history, guid, &hex, name, fi).map(Some);
            }
        }
    }

    let (base, fi) = split_name_and_index(trimmed);
    for (body_idx, (fid, body)) in evaluation.ordered_body_outputs().enumerate() {
        let fname = snapshot
            .work_geometry
            .get(fid)
            .map(|f| f.name())
            .unwrap_or("");
        let matches_idx = base.parse::<usize>().ok() == Some(body_idx);
        if ((!fname.is_empty() && fname == base) || matches_idx)
            && let Ok(face_key) = body.face_wire_key_at(history, guid, fi)
        {
            let name = feature_name_or_default(snapshot, fid, body_idx, body.is_surface());
            return sample_brep_face(body, history, guid, &face_key, name, fi).map(Some);
        }
    }
    Ok(None)
}

fn sample_brep_face(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    face_key: &str,
    body_name: String,
    face_index: usize,
) -> Result<ResolvedSurface, Error> {
    let probe = body
        .body_face_evaluate(history, guid, face_key, FACE_EVAL_TANGENTS, &[])
        .map_err(Error)?;
    let pr = probe
        .param_range
        .as_deref()
        .unwrap_or(&[0.0, 0.0, 1.0, 1.0]);
    let (u0, v0, u1, v1) = if pr.len() == 4 {
        (pr[0], pr[1], pr[2], pr[3])
    } else {
        (0.0, 0.0, 1.0, 1.0)
    };
    let grid_nu = 24_usize;
    let grid_nv = 24_usize;
    let mut uvs = Vec::with_capacity((grid_nu + 1) * (grid_nv + 1) * 2);
    for iu in 0..=grid_nu {
        let u = u0 + (u1 - u0) * (iu as f64 / grid_nu as f64);
        for iv in 0..=grid_nv {
            let v = v0 + (v1 - v0) * (iv as f64 / grid_nv as f64);
            uvs.push(u);
            uvs.push(v);
        }
    }
    let eval = body
        .body_face_evaluate(history, guid, face_key, FACE_EVAL_NORMAL_AT_PARAM, &uvs)
        .map_err(Error)?;
    let pts_flat = eval.points.unwrap_or_default();
    let nms_flat = eval.normals.unwrap_or_default();
    Ok(ResolvedSurface::SampledBrep {
        body_name,
        face_index,
        u_range: [u0, u1],
        v_range: [v0, v1],
        grid_nu,
        grid_nv,
        points: pts_flat.as_chunks::<3>().0.to_vec(),
        normals: nms_flat.as_chunks::<3>().0.to_vec(),
    })
}

fn feature_name_or_default(
    snapshot: &DocumentSnapshot,
    fid: FeatureId,
    body_idx: usize,
    is_surface: bool,
) -> String {
    if let Ok(f) = snapshot.work_geometry.get(fid) {
        return f.name().to_string();
    }
    if is_surface {
        format!("Srf{}", body_idx + 1)
    } else {
        format!("Solid{}", body_idx + 1)
    }
}

fn origin_plane(name: &str) -> Option<super::surface_eval::PlaneFrame> {
    match name.to_ascii_lowercase().as_str() {
        "xy" | "xy plane" => Some((
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
        )),
        "yz" | "yz plane" => Some((
            [0.0, 0.0, 0.0],
            [0.0, 1.0, 0.0],
            [0.0, 0.0, 1.0],
            [1.0, 0.0, 0.0],
        )),
        "xz" | "xz plane" => Some((
            [0.0, 0.0, 0.0],
            [1.0, 0.0, 0.0],
            [0.0, 0.0, 1.0],
            [0.0, 1.0, 0.0],
        )),
        _ => None,
    }
}

fn split_name_and_index(raw: &str) -> (&str, usize) {
    if let Some((base, idx_str)) = raw.rsplit_once(':')
        && let Ok(idx) = idx_str.parse::<usize>()
    {
        return (base, idx);
    }
    (raw, 0)
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}

pub(super) fn collect_brep_edge_segments<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    document: u64,
) -> Vec<([f64; 3], [f64; 3])> {
    let owner: &mut dyn PartUpdateAccess<O, W, F> = match part_update.as_deref_mut() {
        Some(o) => o,
        None => match part_topology.as_deref_mut() {
            Some(o) => o,
            None => return Vec::new(),
        },
    };
    if owner.ensure_part(files, document).is_err() {
        return Vec::new();
    }
    sample_document_body_edges(files, owner, document)
}

fn sample_document_body_edges<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    owner: &dyn PartUpdateAccess<O, W, F>,
    document: u64,
) -> Vec<([f64; 3], [f64; 3])> {
    let ws = files.workspace();
    let (Ok(session), Ok(guid), Ok(eval)) = (
        ws.session(document),
        ws.identity(document).map(|id| id.internal_name),
        owner.current_part(files, document),
    ) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for (_, body) in eval.ordered_body_outputs() {
        append_solid_edges(body, session.history(), guid, &mut out);
    }
    out
}

fn append_solid_edges(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    out: &mut Vec<([f64; 3], [f64; 3])>,
) {
    let Ok(keys) = body.edge_reference_keys(history, guid) else {
        return;
    };
    for raw in keys {
        if let Some(seg) = eval_edge_endpoints(body, history, guid, &hex_encode(&raw)) {
            out.push(seg);
        }
    }
}

fn eval_edge_endpoints(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    hex: &str,
) -> Option<([f64; 3], [f64; 3])> {
    let mode = oblikovati_api::wire::EDGE_EVAL_POINT;
    let meta = body
        .body_edge_evaluate(history, guid, hex, mode, &[])
        .ok()?;
    let ev = body
        .body_edge_evaluate(history, guid, hex, mode, &meta.param_range)
        .ok()?;
    let pts = ev.points.as_deref()?;
    (pts.len() >= 6).then(|| ([pts[0], pts[1], pts[2]], [pts[3], pts[4], pts[5]]))
}
