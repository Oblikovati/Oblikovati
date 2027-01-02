// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch (`sketch3d.*`) wire routing for [`crate::WorkspaceHost`].

use super::{
    sketch::{active_part, active_part_id},
    sketch_extra::same_document_state,
    sketch3d_face_curves::{FaceCurveSolver, ModelFace},
    sketch3d_refs::{NamedItem, named_items},
};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_part::{EvaluatedPart, PartDocument, PartFeatureSlice};
use oblikovati_sketch::{Sketch3D, SpatialHostGeometry};
use std::sync::Arc;

/// The request, the number of the curved face, and the curves on it.
type SolvedFaceCurves = (AddSketch3DSurfaceCurveArgs, usize, Vec<Vec<[f64; 3]>>);

#[derive(Default)]
struct BuiltHostContext {
    geometry: SpatialHostGeometry,
    faces: Vec<ModelFace>,
    evaluated: Option<Arc<EvaluatedPart>>,
}

impl BuiltHostContext {
    /// Add the edges, vertices, and sketch lines that the request names by a click reference.
    fn add_named_items(&mut self, doc: &PartDocument, request: &[u8]) -> Result<(), DomainError> {
        let Some(evaluated) = self.evaluated.clone() else {
            return Ok(());
        };
        for item in named_items(&evaluated, doc, request)? {
            match item {
                NamedItem::Point(name, at) => self.geometry.add_point(vec![name], at),
                NamedItem::Line(name, ends) => self.geometry.add_segment(vec![name], ends),
                NamedItem::Curve(name, round, path) => {
                    self.geometry.add_curve(vec![name], round, path);
                }
            }
        }
        Ok(())
    }

    /// The curves of a request on a curved face; `None` when the sketch does the request itself.
    fn face_curves(
        &self,
        part: &PartDocument,
        method: &str,
        request: &[u8],
    ) -> Result<Option<SolvedFaceCurves>, DomainError> {
        let (METHOD_SKETCH3_D_ADD_SURFACE_CURVE, Some(evaluated)) = (method, &self.evaluated)
        else {
            return Ok(None);
        };
        let Ok(request) = serde_json::from_slice(request) else {
            return Ok(None);
        };
        let solver = self.face_curve_solver(evaluated, part);
        Ok(solver
            .solve(&request)?
            .map(|(face, paths)| (request, face, paths)))
    }

    fn face_curve_solver<'a>(
        &'a self,
        evaluated: &'a EvaluatedPart,
        part: &'a PartDocument,
    ) -> FaceCurveSolver<'a> {
        FaceCurveSolver {
            evaluated,
            part,
            faces: &self.faces,
            planes: &self.geometry,
        }
    }
}

pub(super) const METHODS: &[&str] = &Sketch3D::WIRE_METHODS;

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if Sketch3D::WIRE_QUERY_METHODS.contains(&method) {
        return Some(dispatch_query(ws, method, request));
    }
    if Sketch3D::WIRE_COMMAND_METHODS.contains(&method) {
        return Some(dispatch_command(ws, method, request));
    }
    None
}

fn dispatch_query(ws: &WorkspaceState, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
    let doc = active_part(ws)?;
    let guid = doc.guid().to_string();
    Sketch3D::dispatch_wire_query(doc.sketches(), &guid, method, request)
}

fn dispatch_command(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let id = active_part_id(ws)?;
    let mut ctx = build_host_context(ws, id, method);
    let mut staged = active_part(ws)?.clone();
    let reply = apply_sketch3d_command(&mut staged, &mut ctx, method, request)
        .map_err(|e| Error(e.to_string()))?;
    if !same_sketch3d_state(active_part(ws)?, &staged) {
        ws.edit_part(id, command_label(method), |doc| {
            *doc = staged;
            Ok(())
        })
        .map_err(|e| Error(e.to_string()))?;
    }
    Ok(reply)
}

fn same_sketch3d_state(before: &PartDocument, after: &PartDocument) -> bool {
    same_document_state(before, after)
        && before
            .sketches()
            .spatial_sketches()
            .iter()
            .zip(after.sketches().spatial_sketches())
            .all(|(a, b)| a.editing() == b.editing())
}

pub(crate) fn commit_sketch3d_batch<F>(
    ws: &mut WorkspaceState,
    doc_id: DocumentId,
    label: &str,
    needs_host_context: bool,
    build_commands: F,
) -> Result<Vec<Vec<u8>>, crate::types::WorkspaceError>
where
    F: FnOnce(i64) -> Result<Vec<(String, Vec<u8>)>, crate::types::WorkspaceError>,
{
    let mut ctx = batch_host_context(ws, doc_id, needs_host_context);
    let (replies, _) = ws.edit_part(doc_id, label, |doc| {
        let sid = ensure_active_spatial_sketch_in_doc(doc, &mut ctx)?;
        let commands = build_commands(sid).map_err(|e| batch_validation_err(label, e))?;
        run_sketch3d_batch_in_doc(doc, &mut ctx, &commands)
    })?;
    Ok(replies)
}

fn batch_host_context(
    ws: &mut WorkspaceState,
    doc_id: DocumentId,
    needs_host_context: bool,
) -> BuiltHostContext {
    if needs_host_context {
        build_host_context(ws, doc_id, METHOD_SKETCH3_D_ADD_SURFACE_CURVE)
    } else {
        BuiltHostContext::default()
    }
}

fn batch_validation_err(label: &str, err: crate::types::WorkspaceError) -> DomainError {
    DomainError::Validation {
        subject: label.to_owned(),
        expected: err.to_string(),
    }
}

fn ensure_active_spatial_sketch_in_doc(
    doc: &mut PartDocument,
    ctx: &mut BuiltHostContext,
) -> Result<i64, DomainError> {
    let existing = doc.sketches().spatial_sketches();
    if let Some((idx, _)) = existing.iter().enumerate().find(|(_, s)| s.editing()) {
        return sketch_index_i64(idx);
    }
    create_and_edit_spatial_sketch_in_doc(doc, ctx)
}

fn create_and_edit_spatial_sketch_in_doc(
    doc: &mut PartDocument,
    ctx: &mut BuiltHostContext,
) -> Result<i64, DomainError> {
    let create_req = encode_sketch3d_req(
        METHOD_SKETCH3_D_CREATE,
        &CreateSketch3DArgs {
            name: String::new(),
        },
    )?;
    let raw = apply_sketch3d_command(doc, ctx, METHOD_SKETCH3_D_CREATE, &create_req)?;
    let sketch_index = decode_created_sketch_index(&raw)?;
    let edit_req = encode_sketch3d_req(METHOD_SKETCH3_D_EDIT, &Sketch3DArgs { sketch_index })?;
    let _ = apply_sketch3d_command(doc, ctx, METHOD_SKETCH3_D_EDIT, &edit_req)?;
    Ok(sketch_index)
}

fn decode_created_sketch_index(raw: &[u8]) -> Result<i64, DomainError> {
    let created: CreateSketch3DResult =
        serde_json::from_slice(raw).map_err(|e| DomainError::Validation {
            subject: METHOD_SKETCH3_D_CREATE.into(),
            expected: format!("CreateSketch3DResult JSON ({e})"),
        })?;
    Ok(created.sketch_index)
}

fn sketch_index_i64(idx: usize) -> Result<i64, DomainError> {
    i64::try_from(idx).map_err(|_| DomainError::Validation {
        subject: "sketchIndex".into(),
        expected: format!("i64-compatible spatial sketch index, got {idx}"),
    })
}

fn encode_sketch3d_req<T: serde::Serialize>(
    method: &str,
    args: &T,
) -> Result<Vec<u8>, DomainError> {
    serde_json::to_vec(args).map_err(|e| DomainError::Validation {
        subject: method.to_owned(),
        expected: format!("serializable request JSON ({e})"),
    })
}

fn run_sketch3d_batch_in_doc(
    doc: &mut PartDocument,
    ctx: &mut BuiltHostContext,
    commands: &[(String, Vec<u8>)],
) -> Result<Vec<Vec<u8>>, DomainError> {
    let mut replies = Vec::with_capacity(commands.len());
    for (method, payload) in commands {
        let reply = apply_sketch3d_command(doc, ctx, method, payload)?;
        replies.push(reply);
    }
    Ok(replies)
}

/// Run one mutating `sketch3d.*` command on the part's spatial sketches inside its edit.
fn apply_sketch3d_command(
    doc: &mut PartDocument,
    ctx: &mut BuiltHostContext,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, DomainError> {
    ctx.add_named_items(doc, request)?;
    let solved = ctx.face_curves(doc, method, request)?;
    let geom = &ctx.geometry;
    doc.edit_spatial_sketches(|sketches, params, ids| {
        dispatch_spatial_sketch(sketches, params, ids, geom, solved, (method, request))
    })
}

fn dispatch_spatial_sketch(
    sketches: &mut oblikovati_sketch::DocumentSketches,
    params: &oblikovati_parameters::ParameterSheet,
    ids: &mut oblikovati_foundation::RecipeIdAllocator,
    geom: &SpatialHostGeometry,
    solved: Option<SolvedFaceCurves>,
    (method, request): (&str, &[u8]),
) -> Result<Vec<u8>, DomainError> {
    let reply = match solved {
        Some((req, face, paths)) => Sketch3D::add_face_curves(sketches, ids, &req, face, paths),
        None => {
            Sketch3D::dispatch_wire_command_with_host(sketches, params, ids, geom, method, request)
        }
    };
    reply.map_err(|e| DomainError::Validation {
        subject: method.to_owned(),
        expected: e.0,
    })
}

/// The bodies and the planes that a projection of the part `id` can go onto.
pub(crate) fn projection_geometry(ws: &mut WorkspaceState, id: DocumentId) -> SpatialHostGeometry {
    build_host_context(ws, id, METHOD_SKETCH3_D_ADD_SURFACE_CURVE).geometry
}

fn needs_host_context(method: &str) -> bool {
    matches!(
        method,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE
            | METHOD_SKETCH3_D_ADD_CONSTRAINT
            | METHOD_SKETCH3_D_INCLUDE
    )
}

fn build_host_context(ws: &mut WorkspaceState, id: DocumentId, method: &str) -> BuiltHostContext {
    if !needs_host_context(method) {
        return BuiltHostContext::default();
    }
    let (Ok(evaluated), Ok(doc)) = (ws.evaluate_part(id), active_part(ws)) else {
        return BuiltHostContext::default();
    };
    let mut ctx = BuiltHostContext {
        evaluated: Some(evaluated.clone()),
        ..BuiltHostContext::default()
    };
    collect_work_datums(doc, &evaluated, &mut ctx);
    collect_body_faces(doc, &evaluated, &mut ctx);
    ctx
}

fn collect_work_datums(doc: &PartDocument, evaluated: &EvaluatedPart, ctx: &mut BuiltHostContext) {
    for feature in doc.features().features() {
        match feature.definition().kind() {
            "work-plane" => push_work_plane(feature, evaluated, &mut ctx.geometry),
            "work-axis" => push_work_axis(feature, evaluated, &mut ctx.geometry),
            "work-point" => push_work_point(feature, evaluated, &mut ctx.geometry),
            _ => {}
        }
    }
}

type PartFeatureNode = oblikovati_part::AuthoredFeature<oblikovati_part::PartFeatureDefinition>;

fn push_work_plane(
    feature: &PartFeatureNode,
    evaluated: &EvaluatedPart,
    geometry: &mut SpatialHostGeometry,
) {
    let Ok(plane) = evaluated.datum_plane(feature.id()) else {
        return;
    };
    let r = plane.recipe();
    let aliases = vec![
        feature.name().to_owned(),
        format!("plane/{}", feature.id().0),
    ];
    let frame = [r.origin, r.x_axis, r.y_axis, plane.normal()];
    geometry.add_plane(aliases, 0, frame);
}

fn push_work_axis(
    feature: &PartFeatureNode,
    evaluated: &EvaluatedPart,
    geometry: &mut SpatialHostGeometry,
) {
    let Ok(axis) = evaluated.datum_axis(feature.id()) else {
        return;
    };
    let (o, d) = (axis.origin(), axis.direction());
    let b = [o[0] + d[0], o[1] + d[1], o[2] + d[2]];
    let aliases = vec![
        feature.name().to_owned(),
        format!("axis/{}", feature.id().0),
        format!("axis:{}", feature.id().0),
    ];
    geometry.add_segment(aliases, [o, b]);
}

fn push_work_point(
    feature: &PartFeatureNode,
    evaluated: &EvaluatedPart,
    geometry: &mut SpatialHostGeometry,
) {
    let Ok(pt) = evaluated.datum_point(feature.id()) else {
        return;
    };
    let aliases = vec![
        feature.name().to_owned(),
        format!("point/{}", feature.id().0),
        format!("point:{}", feature.id().0),
    ];
    geometry.add_point(aliases, pt);
}

fn collect_body_faces(
    doc: &PartDocument,
    evaluated: &Arc<EvaluatedPart>,
    ctx: &mut BuiltHostContext,
) {
    let mut face_ordinal = 0usize;
    let rows = PartFeatureSlice::body_rows(doc, evaluated).unwrap_or_default();
    for (body_idx, body) in evaluated.live_body_slots().into_iter().enumerate() {
        let name = rows
            .get(body_idx)
            .map(|row| row.name.clone())
            .unwrap_or_else(|| format!("Solid{}", body_idx + 1));
        append_body_faces(evaluated, body, name, &mut face_ordinal, ctx);
    }
}

fn append_body_faces(
    evaluated: &Arc<EvaluatedPart>,
    body: (oblikovati_foundation::DatumFeatureId, u32),
    name: String,
    face_ordinal: &mut usize,
    ctx: &mut BuiltHostContext,
) {
    let Ok(keys) = evaluated.body_face_keys(body) else {
        return;
    };
    for key in &keys {
        append_face(evaluated, key, *face_ordinal, ctx);
        *face_ordinal += 1;
    }
    let source = Arc::clone(evaluated);
    let outline = move |dir| source.body_outline(body, dir).map_err(|c| c.to_string());
    ctx.geometry.add_body(name, keys, outline);
}

fn append_face(evaluated: &EvaluatedPart, key: &[u8], ordinal: usize, ctx: &mut BuiltHostContext) {
    let aliases = face_aliases(key, ordinal);
    let frame = evaluated.planar_face_frame(key);
    ctx.faces.push(ModelFace {
        aliases: aliases.clone(),
        ordinal,
        key: key.to_vec(),
        is_flat: frame.is_some(),
    });
    if let Some(frame) = frame {
        ctx.geometry.add_plane(aliases, ordinal, frame);
    }
}

fn face_aliases(key: &[u8], face_ordinal: usize) -> Vec<String> {
    let hex = hex_key(key);
    let mut aliases = vec![format!("face:{face_ordinal}"), format!("face:{hex}"), hex];
    if let Ok(utf8) = std::str::from_utf8(key)
        && !utf8.is_empty()
    {
        aliases.push(utf8.to_owned());
    }
    aliases
}

pub(crate) fn hex_key(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn command_label(method: &str) -> &'static str {
    match method {
        METHOD_SKETCH3_D_CREATE => "Create 3D Sketch",
        METHOD_SKETCH3_D_EDIT => "Edit 3D Sketch",
        METHOD_SKETCH3_D_EXIT_EDIT => "Finish 3D Sketch",
        METHOD_SKETCH3_D_DELETE => "Delete 3D Sketch",
        METHOD_SKETCH3_D_SET_PROPERTY => "Edit 3D Sketch Property",
        METHOD_SKETCH3_D_ADD_ENTITY => "Add 3D Sketch Geometry",
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE => "Add 3D Surface Curve",
        METHOD_SKETCH3_D_EDIT_HELIX => "Edit 3D Helix",
        METHOD_SKETCH3_D_INCLUDE => "Include 3D Geometry",
        METHOD_SKETCH3_D_INCLUDE_SKETCH => "Include 2D Sketch Geometry",
        METHOD_SKETCH3_D_ADD_CONSTRAINT => "Add 3D Sketch Constraint",
        METHOD_SKETCH3_D_DELETE_CONSTRAINT => "Delete 3D Sketch Constraint",
        METHOD_SKETCH3_D_ADD_DIMENSION => "Add 3D Sketch Dimension",
        METHOD_SKETCH3_D_DRIVE_DIMENSION => "Drive 3D Sketch Dimension",
        METHOD_SKETCH3_D_TRANSFORM => "Transform 3D Sketch Geometry",
        _ => "3D Sketch Command",
    }
}
