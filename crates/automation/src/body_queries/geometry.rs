// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for ADR-0044 B-Rep/NURBS read-back (`body.edgeGeometry`, `body.faceGeometry`,
//! `brep.toDefinition`) and curve differential evaluation (`body.edgeEvaluate`) (G1, G2).

use super::brep_wire::{
    brep_body_to_wire, brep_curve_to_wire, brep_loop_to_wire, brep_surface_to_wire,
};
use crate::reference_bytes::hex_encode;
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

type ActivePartEval<'a> = &'a oblikovati_model::feature::part::PartFeatureEvaluation<
    NamedSolid,
    oblikovati_martensite::EvaluationFailure,
>;

fn pick_part_owner<'a, O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    document: u64,
    part_update: &'a mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &'a mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
) -> Result<&'a mut dyn PartUpdateAccess<O, W, F>, Error> {
    if let Some(owner) = part_update.as_deref_mut() {
        return Ok(owner);
    }
    if let Some(owner) = part_topology.as_deref_mut() {
        return Ok(owner);
    }
    Err(Error(format!(
        "body query document {document}: expected an injected part replay or topology owner"
    )))
}

/// Resolve the active part document and run `f` against its ensured evaluation.
pub(crate) fn with_active_part_evaluation<O, W, F, T, Fn>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    f: Fn,
) -> Result<T, Error>
where
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    Fn: FnOnce(usize, ActivePartEval<'_>, &DocumentEditHistory, DocumentGuid) -> Result<T, Error>,
{
    let document = crate::part_owner::active_part(files)?;
    let owner = pick_part_owner(document, part_update, part_topology)?;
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
    let evaluation = owner.current_part(files, document).map_err(Error)?;
    f(session_addr, evaluation, session.history(), guid)
}

fn find_body_by_key<'a>(
    evaluation: ActivePartEval<'a>,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    target_key: &str,
) -> Result<(usize, &'a NamedSolid), Error> {
    evaluation
        .ordered_bodies()
        .enumerate()
        .find(|(_, body)| {
            body.body_reference_key(history, guid)
                .is_ok_and(|raw| hex_encode(raw).eq_ignore_ascii_case(target_key))
        })
        .ok_or_else(|| {
            Error(format!(
                "body key {target_key:?}: not found in active part document"
            ))
        })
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
    let Some(target_key) = body_key.map(str::trim).filter(|k| !k.is_empty()) else {
        return super::with_active_body(files, part_update, part_topology, body_index, f);
    };
    with_active_part_evaluation(
        files,
        part_update,
        part_topology,
        |addr, eval, history, guid| {
            let (index, body) = find_body_by_key(eval, history, guid, target_key)?;
            f(addr, index, body, history, guid).map_err(Error)
        },
    )
}

/// Shared dispatch context for body geometry wire handlers.
pub(super) struct BodyQueryHost<
    'a,
    'b,
    'c,
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
> {
    pub(super) files: &'a mut FileWorkspace<O, W, F>,
    pub(super) part_update: &'a mut Option<&'b mut dyn PartUpdateAccess<O, W, F>>,
    pub(super) part_topology: &'a mut Option<&'c mut dyn PartTopologyAccess<O, W, F>>,
}

impl<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>
    BodyQueryHost<'_, '_, '_, O, W, F>
{
    pub(super) fn dispatch(&mut self, method: &str, encoded: &[u8]) -> Result<Vec<u8>, Error> {
        match method {
            METHOD_BODY_RANGE_BOX => self.range_box(encoded),
            METHOD_BODY_EDGE_EVALUATE => self.edge_evaluate(encoded),
            METHOD_BODY_EDGE_GEOMETRY => self.edge_geometry(encoded),
            METHOD_BODY_FACE_GEOMETRY => self.face_geometry(encoded),
            _ => Err(Error(format!("unsupported body geometry query {method:?}"))),
        }
    }
    fn with_body<T>(
        &mut self,
        body_index: i64,
        body_key: Option<&str>,
        f: impl FnOnce(
            usize,
            usize,
            &NamedSolid,
            &DocumentEditHistory,
            DocumentGuid,
        ) -> Result<T, String>,
    ) -> Result<T, Error> {
        with_active_body_ref(
            self.files,
            self.part_update,
            self.part_topology,
            body_index,
            body_key,
            f,
        )
    }

    pub(super) fn range_box(&mut self, encoded: &[u8]) -> Result<Vec<u8>, Error> {
        let args: BodyRangeBoxArgs = decode(METHOD_BODY_RANGE_BOX, encoded)?;
        let body_key = (!args.body_key.trim().is_empty()).then_some(args.body_key.as_str());
        let reply = self.with_body(args.body_index, body_key, |addr, idx, body, hist, guid| {
            cached_range_box(addr, idx, body, hist, guid, args.precise, args.oriented)
        })?;
        encode(&reply)
    }

    pub(super) fn edge_geometry(&mut self, encoded: &[u8]) -> Result<Vec<u8>, Error> {
        let args: BodyEdgeGeometryRequest = decode(METHOD_BODY_EDGE_GEOMETRY, encoded)?;
        let reply = self.with_body(
            args.body_index,
            args.body_key.as_deref(),
            |_, _, body, hist, guid| {
                let edge_key =
                    resolve_entity_key(&args.edge_key, args.edge_index, "edge", |idx| {
                        body.edge_wire_key_at(hist, guid, idx)
                    })?;
                body.body_edge_geometry(hist, guid, &edge_key, args.as_nurbs)
            },
        )?;
        encode(&BodyEdgeGeometryResult {
            curve: brep_curve_to_wire(&reply.curve),
            param_range: reply.param_range,
            reversed: reply.reversed,
            form: reply.form.unwrap_or_default(),
        })
    }

    pub(super) fn face_geometry(&mut self, encoded: &[u8]) -> Result<Vec<u8>, Error> {
        let args: BodyFaceGeometryRequest = decode(METHOD_BODY_FACE_GEOMETRY, encoded)?;
        let reply = self.with_body(
            args.body_index,
            args.body_key.as_deref(),
            |_, _, body, hist, guid| {
                let face_key =
                    resolve_entity_key(&args.face_key, args.face_index, "face", |idx| {
                        body.face_wire_key_at(hist, guid, idx)
                    })?;
                body.body_face_geometry(hist, guid, &face_key, args.as_nurbs)
            },
        )?;
        let loops = reply.loops.and_then(|list| {
            (!list.is_empty()).then(|| list.iter().map(brep_loop_to_wire).collect())
        });
        encode(&BodyFaceGeometryResult {
            surface: brep_surface_to_wire(&reply.surface),
            trimmed: reply.trimmed,
            loops,
        })
    }

    pub(super) fn edge_evaluate(&mut self, encoded: &[u8]) -> Result<Vec<u8>, Error> {
        let args: BodyEdgeEvaluateRequest = decode(METHOD_BODY_EDGE_EVALUATE, encoded)?;
        let mode = args
            .mode
            .as_deref()
            .map(str::trim)
            .filter(|m| !m.is_empty())
            .unwrap_or(EDGE_EVAL_POINT);
        let inputs = resolve_edge_inputs(args.inputs, args.params, args.points);
        let reply = self.with_body(
            args.body_index,
            args.body_key.as_deref(),
            |_, _, body, hist, guid| {
                let edge_key =
                    resolve_entity_key(&args.edge_key, args.edge_index, "edge", |idx| {
                        body.edge_wire_key_at(hist, guid, idx)
                    })?;
                body.body_edge_evaluate(hist, guid, &edge_key, mode, &inputs)
            },
        )?;
        encode(&edge_evaluate_wire(reply))
    }

    pub(super) fn brep_to_definition(&mut self, encoded: &[u8]) -> Result<Vec<u8>, Error> {
        let args: BrepToDefinitionRequest = decode(METHOD_BREP_TO_DEFINITION, encoded)?;
        let model = self.with_body(
            args.body_index,
            args.body_key.as_deref(),
            |_, _, body, history, guid| body.body_to_definition(history, guid, args.as_nurbs),
        )?;
        encode(&BrepToDefinitionResult {
            definition: brep_body_to_wire(&model),
        })
    }
}

fn edge_evaluate_wire(
    reply: oblikovati_martensite::BodyEdgeEvaluateOutput,
) -> BodyEdgeEvaluateResult {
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

fn cached_range_box(
    session_addr: usize,
    index: usize,
    body: &NamedSolid,
    history: &DocumentEditHistory,
    guid: DocumentGuid,
    precise: bool,
    oriented: bool,
) -> Result<oblikovati_api::wire::BodyRangeBoxResult, String> {
    let key = super::cache_key(session_addr, guid, history, index);
    if let Some(hit) = super::lock_cache().get_range_box(key, precise, oriented) {
        return Ok(hit);
    }
    let computed = body.body_range_box(history, guid, precise, oriented)?;
    super::lock_cache().insert_range_box(key, precise, oriented, computed.clone());
    Ok(computed)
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
    BodyQueryHost {
        files,
        part_update,
        part_topology,
    }
    .brep_to_definition(encoded)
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

fn resolve_entity_key(
    key: &str,
    index: Option<usize>,
    kind: &str,
    lookup: impl FnOnce(usize) -> Result<String, String>,
) -> Result<String, String> {
    if !key.trim().is_empty() {
        return Ok(key.trim().to_string());
    }
    if let Some(idx) = index {
        return lookup(idx);
    }
    Err(format!("expected non-empty {kind}Key or {kind}Index"))
}
