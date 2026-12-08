// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for ADR-0044 B-Rep/NURBS read-back (`body.edgeGeometry`, `body.faceGeometry`,
//! `brep.toDefinition`) and curve differential evaluation (`body.edgeEvaluate`) (G1, G2).

use super::brep_wire::{
    brep_body_to_wire, brep_curve_to_wire, brep_loop_to_wire, brep_surface_to_wire,
};
use crate::{PartTopologyAccess, PartUpdateAccess, decode, encode};
pub use oblikovati_api::wire::{
    METHOD_BODY_EDGE_EVALUATE, METHOD_BODY_EDGE_GEOMETRY, METHOD_BODY_FACE_GEOMETRY,
    METHOD_BREP_TO_DEFINITION,
};
use oblikovati_api::{
    Error,
    wire::{
        BodyEdgeEvaluateResult, BodyEdgeGeometryResult, BodyFaceGeometryResult, BodyRangeBoxArgs,
        BrepToDefinitionResult, EDGE_EVAL_POINT, METHOD_BODY_RANGE_BOX,
    },
};
use oblikovati_martensite::NamedSolid;
use oblikovati_model::{history::DocumentEditHistory, identity::DocumentGuid};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use serde::Deserialize;

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BodyEdgeGeometryRequest {
    #[serde(default)]
    body_index: i64,
    #[serde(default)]
    body_key: Option<String>,
    #[serde(default)]
    edge_key: String,
    #[serde(default)]
    edge_index: Option<usize>,
    #[serde(default)]
    as_nurbs: bool,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BodyFaceGeometryRequest {
    #[serde(default)]
    body_index: i64,
    #[serde(default)]
    body_key: Option<String>,
    #[serde(default)]
    face_key: String,
    #[serde(default)]
    face_index: Option<usize>,
    #[serde(default)]
    as_nurbs: bool,
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub(crate) struct BrepToDefinitionRequest {
    #[serde(default)]
    pub(crate) body_index: i64,
    #[serde(default)]
    pub(crate) body_key: Option<String>,
    #[serde(default)]
    pub(crate) as_nurbs: bool,
}

#[derive(Deserialize)]
#[serde(untagged)]
enum PointInputs {
    Flat(Vec<f64>),
    Nested(Vec<[f64; 3]>),
}

impl PointInputs {
    fn into_flat(self) -> Vec<f64> {
        match self {
            Self::Flat(v) => v,
            Self::Nested(pts) => pts.into_iter().flatten().collect(),
        }
    }
}

#[derive(Default, Deserialize)]
#[serde(rename_all = "camelCase")]
struct BodyEdgeEvaluateRequest {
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
    points: Option<PointInputs>,
}

/// Resolve an active part body by `body_key` (preferred when non-empty) or `body_index`.
pub(crate) fn with_active_body_ref<O, W, F, T, Fn>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    body_index: i64,
    body_key: Option<&str>,
    f: Fn,
) -> Result<T, Error>
where
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    Fn: FnOnce(usize, usize, &NamedSolid, &DocumentEditHistory, DocumentGuid) -> Result<T, String>,
{
    let trimmed_key = body_key.map(str::trim).filter(|k| !k.is_empty());
    let Some(target_key) = trimmed_key else {
        return super::with_active_body(files, part_update, part_topology, body_index, f);
    };
    let document = crate::part_owner::active_part(files)?;
    let owner: &mut dyn PartUpdateAccess<O, W, F> = match part_update.as_deref_mut() {
        Some(owner) => owner,
        None => part_topology.as_deref_mut().ok_or_else(|| {
            Error(format!(
                "body query document {document}: expected an injected part replay or topology owner"
            ))
        })?,
    };
    owner.ensure_part(files, document).map_err(Error)?;
    let workspace = files.workspace();
    let session = workspace
        .session(document)
        .map_err(|cause| Error(cause.to_string()))?;
    let session_addr = std::ptr::from_ref(session) as usize;
    let guid = workspace
        .identity(document)
        .map_err(|cause| Error(cause.to_string()))?
        .internal_name;
    let history = session.history();
    let evaluation = owner.current_part(files, document).map_err(Error)?;
    for (index, body) in evaluation.ordered_bodies().enumerate() {
        if let Ok(raw_key) = body.body_reference_key(history, guid)
            && hex_encode(raw_key).eq_ignore_ascii_case(target_key)
        {
            return f(session_addr, index, body, history, guid).map_err(Error);
        }
    }
    Err(Error(format!(
        "body key {target_key:?}: not found in active part document {document}"
    )))
}

pub(super) fn handle_range_box<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: BodyRangeBoxArgs = decode(METHOD_BODY_RANGE_BOX, encoded)?;
    let body_key = (!args.body_key.trim().is_empty()).then_some(args.body_key.as_str());
    let reply = with_active_body_ref(
        files,
        part_update,
        part_topology,
        args.body_index,
        body_key,
        |session_addr, index, body, history, guid| {
            let key = super::cache_key(session_addr, guid, history, index);
            if let Some(hit) = super::lock_cache().get_range_box(key, args.precise, args.oriented) {
                return Ok(hit);
            }
            let computed = body.body_range_box(history, guid, args.precise, args.oriented)?;
            super::lock_cache().insert_range_box(
                key,
                args.precise,
                args.oriented,
                computed.clone(),
            );
            Ok(computed)
        },
    )?;
    encode(&reply)
}

pub(super) fn handle_edge_geometry<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: BodyEdgeGeometryRequest = decode(METHOD_BODY_EDGE_GEOMETRY, encoded)?;
    let reply = with_active_body_ref(
        files,
        part_update,
        part_topology,
        args.body_index,
        args.body_key.as_deref(),
        |_, _, body, history, guid| {
            let edge_key = resolve_edge_key(body, history, guid, &args.edge_key, args.edge_index)?;
            body.body_edge_geometry(history, guid, &edge_key, args.as_nurbs)
        },
    )?;
    encode(&BodyEdgeGeometryResult {
        curve: brep_curve_to_wire(&reply.curve),
        param_range: reply.param_range,
        reversed: reply.reversed,
        form: reply.form.unwrap_or_default(),
    })
}

pub(super) fn handle_face_geometry<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: BodyFaceGeometryRequest = decode(METHOD_BODY_FACE_GEOMETRY, encoded)?;
    let reply = with_active_body_ref(
        files,
        part_update,
        part_topology,
        args.body_index,
        args.body_key.as_deref(),
        |_, _, body, history, guid| {
            let face_key = resolve_face_key(body, history, guid, &args.face_key, args.face_index)?;
            body.body_face_geometry(history, guid, &face_key, args.as_nurbs)
        },
    )?;
    let surface = brep_surface_to_wire(&reply.surface);
    let loops = reply
        .loops
        .and_then(|list| (!list.is_empty()).then(|| list.iter().map(brep_loop_to_wire).collect()));
    encode(&BodyFaceGeometryResult {
        surface,
        trimmed: reply.trimmed,
        loops,
    })
}

pub(super) fn handle_edge_evaluate<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: BodyEdgeEvaluateRequest = decode(METHOD_BODY_EDGE_EVALUATE, encoded)?;
    let mode = args
        .mode
        .as_deref()
        .map(str::trim)
        .filter(|m| !m.is_empty())
        .unwrap_or(EDGE_EVAL_POINT)
        .to_string();
    let inputs = resolve_edge_inputs(args.inputs, args.params, args.points);
    let reply = with_active_body_ref(
        files,
        part_update,
        part_topology,
        args.body_index,
        args.body_key.as_deref(),
        |_, _, body, history, guid| {
            let edge_key = resolve_edge_key(body, history, guid, &args.edge_key, args.edge_index)?;
            body.body_edge_evaluate(history, guid, &edge_key, &mode, &inputs)
        },
    )?;
    encode(&BodyEdgeEvaluateResult {
        points: reply.points,
        tangents: reply.tangents,
        second_derivatives: reply.second_derivatives,
        curvatures: reply.curvatures,
        curvature_normals: reply.curvature_normals,
        params: reply.params,
        param_range: reply.param_range,
    })
}

pub(crate) fn handle_brep_to_definition<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    encoded: &[u8],
) -> Result<Vec<u8>, Error> {
    let args: BrepToDefinitionRequest = decode(METHOD_BREP_TO_DEFINITION, encoded)?;
    let model = with_active_body_ref(
        files,
        part_update,
        part_topology,
        args.body_index,
        args.body_key.as_deref(),
        |_, _, body, history, guid| body.body_to_definition(history, guid, args.as_nurbs),
    )?;
    encode(&BrepToDefinitionResult {
        definition: brep_body_to_wire(&model),
    })
}

fn resolve_edge_inputs(
    inputs: Option<Vec<f64>>,
    params: Option<Vec<f64>>,
    points: Option<PointInputs>,
) -> Vec<f64> {
    if let Some(v) = inputs
        && !v.is_empty()
    {
        return v;
    }
    if let Some(p) = params
        && !p.is_empty()
    {
        return p;
    }
    if let Some(pts) = points {
        return pts.into_flat();
    }
    Vec::new()
}

fn resolve_edge_key(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    edge_key: &str,
    edge_index: Option<usize>,
) -> Result<String, String> {
    if !edge_key.trim().is_empty() {
        return Ok(edge_key.trim().to_string());
    }
    if let Some(idx) = edge_index {
        return body.edge_wire_key_at(history, guid, idx);
    }
    Err("expected non-empty edgeKey or edgeIndex".into())
}

fn resolve_face_key(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    face_key: &str,
    face_index: Option<usize>,
) -> Result<String, String> {
    if !face_key.trim().is_empty() {
        return Ok(face_key.trim().to_string());
    }
    if let Some(idx) = face_index {
        return body.face_wire_key_at(history, guid, idx);
    }
    Err("expected non-empty faceKey or faceIndex".into())
}

fn hex_encode(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for byte in bytes {
        let _ = write!(&mut out, "{byte:02x}");
    }
    out
}
