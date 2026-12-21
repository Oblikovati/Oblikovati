// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch (`sketch3d.*`) wire routing for [`crate::WorkspaceHost`].

use super::sketch::{active_part, active_part_id};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_part::{EvaluatedPart, NamedFaceMesh, PartDocument};
use oblikovati_sketch::Sketch3D;

type HostSilFaceEntry = (Vec<u8>, [f64; 3], Vec<[[f64; 3]; 2]>);
type HostBodyEntry = (String, Vec<HostSilFaceEntry>);
type HostPlaneEntry = (Vec<String>, usize, [[f64; 3]; 4]);
type HostPointEntry = (Vec<String>, [f64; 3]);
type HostSegmentEntry = (Vec<String>, [[f64; 3]; 2]);

#[derive(Default)]
struct BuiltHostContext {
    bodies: Vec<HostBodyEntry>,
    planes: Vec<HostPlaneEntry>,
    points: Vec<HostPointEntry>,
    segments: Vec<HostSegmentEntry>,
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
    let ctx = build_host_context(ws, id, method);
    let label = command_label(method);
    let (reply, _) = ws
        .edit_part(id, label, |doc| {
            apply_sketch3d_command(doc, &ctx, method, request)
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok(reply)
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
    let ctx = if needs_host_context {
        build_host_context(ws, doc_id, METHOD_SKETCH3_D_ADD_SURFACE_CURVE)
    } else {
        BuiltHostContext::default()
    };
    let (replies, _) = ws.edit_part(doc_id, label, |doc| {
        let sid = ensure_active_spatial_sketch_in_doc(doc, &ctx)?;
        let commands = build_commands(sid).map_err(|e| DomainError::Validation {
            subject: label.to_owned(),
            expected: e.to_string(),
        })?;
        run_sketch3d_batch_in_doc(doc, &ctx, &commands)
    })?;
    Ok(replies)
}

fn ensure_active_spatial_sketch_in_doc(
    doc: &mut PartDocument,
    ctx: &BuiltHostContext,
) -> Result<i64, DomainError> {
    let existing = doc.sketches().spatial_sketches();
    if let Some((idx, _)) = existing.iter().enumerate().find(|(_, s)| s.editing()) {
        return sketch_index_i64(idx);
    }
    if let Some(last_idx) = existing.len().checked_sub(1) {
        let sid = sketch_index_i64(last_idx)?;
        let req = encode_sketch3d_req(METHOD_SKETCH3_D_EDIT, &Sketch3DArgs { sketch_index: sid })?;
        let _ = apply_sketch3d_command(doc, ctx, METHOD_SKETCH3_D_EDIT, &req)?;
        return Ok(sid);
    }
    create_and_edit_spatial_sketch_in_doc(doc, ctx)
}

fn create_and_edit_spatial_sketch_in_doc(
    doc: &mut PartDocument,
    ctx: &BuiltHostContext,
) -> Result<i64, DomainError> {
    let create_req = encode_sketch3d_req(
        METHOD_SKETCH3_D_CREATE,
        &CreateSketch3DArgs {
            name: String::new(),
        },
    )?;
    let raw = apply_sketch3d_command(doc, ctx, METHOD_SKETCH3_D_CREATE, &create_req)?;
    let created: CreateSketch3DResult =
        serde_json::from_slice(&raw).map_err(|e| DomainError::Validation {
            subject: METHOD_SKETCH3_D_CREATE.into(),
            expected: format!("CreateSketch3DResult JSON ({e})"),
        })?;
    let edit_req = encode_sketch3d_req(
        METHOD_SKETCH3_D_EDIT,
        &Sketch3DArgs {
            sketch_index: created.sketch_index,
        },
    )?;
    let _ = apply_sketch3d_command(doc, ctx, METHOD_SKETCH3_D_EDIT, &edit_req)?;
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
    ctx: &BuiltHostContext,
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
    ctx: &BuiltHostContext,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, DomainError> {
    doc.edit_spatial_sketches(|sketches, params, ids| {
        Sketch3D::dispatch_wire_command_with_host(
            sketches,
            params,
            ids,
            (&ctx.bodies, &ctx.planes, &ctx.points, &ctx.segments),
            method,
            request,
        )
        .map_err(|e| DomainError::Validation {
            subject: method.to_owned(),
            expected: e.0,
        })
    })
}

fn build_host_context(ws: &mut WorkspaceState, id: DocumentId, method: &str) -> BuiltHostContext {
    if !matches!(
        method,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE
            | METHOD_SKETCH3_D_ADD_CONSTRAINT
            | METHOD_SKETCH3_D_INCLUDE
    ) {
        return BuiltHostContext::default();
    }
    let Ok(evaluated) = ws.evaluate_part(id) else {
        return BuiltHostContext::default();
    };
    let Ok(doc) = active_part(ws) else {
        return BuiltHostContext::default();
    };
    let mut ctx = BuiltHostContext::default();
    collect_work_datums(doc, &evaluated, &mut ctx);
    collect_body_faces(doc, &evaluated, &mut ctx);
    ctx
}

fn collect_work_datums(doc: &PartDocument, evaluated: &EvaluatedPart, ctx: &mut BuiltHostContext) {
    for feature in doc.features().features() {
        match feature.definition().kind() {
            "work-plane" => push_work_plane(feature, evaluated, &mut ctx.planes),
            "work-axis" => push_work_axis(feature, evaluated, &mut ctx.segments),
            "work-point" => push_work_point(feature, evaluated, &mut ctx.points),
            _ => {}
        }
    }
}

type PartFeatureNode = oblikovati_part::AuthoredFeature<oblikovati_part::PartFeatureDefinition>;

fn push_work_plane(
    feature: &PartFeatureNode,
    evaluated: &EvaluatedPart,
    planes: &mut Vec<HostPlaneEntry>,
) {
    let Ok(plane) = evaluated.datum_plane(feature.id()) else {
        return;
    };
    let r = plane.recipe();
    let aliases = vec![
        feature.name().to_owned(),
        format!("plane/{}", feature.id().0),
    ];
    planes.push((aliases, 0, [r.origin, r.x_axis, r.y_axis, plane.normal()]));
}

fn push_work_axis(
    feature: &PartFeatureNode,
    evaluated: &EvaluatedPart,
    segments: &mut Vec<HostSegmentEntry>,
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
    segments.push((aliases, [o, b]));
}

fn push_work_point(
    feature: &PartFeatureNode,
    evaluated: &EvaluatedPart,
    points: &mut Vec<HostPointEntry>,
) {
    let Ok(pt) = evaluated.datum_point(feature.id()) else {
        return;
    };
    let aliases = vec![
        feature.name().to_owned(),
        format!("point/{}", feature.id().0),
        format!("point:{}", feature.id().0),
    ];
    points.push((aliases, pt));
}

fn collect_body_faces(doc: &PartDocument, evaluated: &EvaluatedPart, ctx: &mut BuiltHostContext) {
    let mut face_ordinal = 0usize;
    for (body_idx, (feature_id, _slot)) in evaluated.live_body_slots().into_iter().enumerate() {
        let Ok(meshes) = evaluated.tessellate_body(feature_id, oblikovati_drawing::DISPLAY_MESH)
        else {
            continue;
        };
        let body_name = resolve_body_name(doc, evaluated, feature_id, body_idx);
        let mut sil_faces = Vec::new();
        for mesh in &meshes {
            append_mesh_to_context(mesh, face_ordinal, &mut sil_faces, ctx);
            face_ordinal += 1;
        }
        if !sil_faces.is_empty() {
            ctx.bodies.push((body_name, sil_faces));
        }
    }
}

fn append_mesh_to_context(
    mesh: &NamedFaceMesh,
    face_ordinal: usize,
    sil_faces: &mut Vec<HostSilFaceEntry>,
    ctx: &mut BuiltHostContext,
) {
    append_mesh_boundary_includes(mesh, ctx);
    if let Some([origin, u, v, normal]) = mesh_plane_frame(mesh) {
        let aliases = face_aliases(&mesh.key, face_ordinal);
        ctx.planes
            .push((aliases, face_ordinal, [origin, u, v, normal]));
        sil_faces.push((mesh.key.clone(), normal, mesh.boundary_segments()));
        return;
    }
    append_curved_mesh_triangles(mesh, sil_faces);
}

fn append_mesh_boundary_includes(mesh: &NamedFaceMesh, ctx: &mut BuiltHostContext) {
    for seg in mesh.boundary_segments() {
        let e_idx = ctx.segments.len();
        ctx.segments
            .push((vec![format!("edge:{e_idx}"), format!("edge/{e_idx}")], seg));
        for pt in seg {
            let v_idx = ctx.points.len();
            ctx.points.push((
                vec![format!("vertex:{v_idx}"), format!("vertex/{v_idx}")],
                pt,
            ));
        }
    }
}

fn append_curved_mesh_triangles(mesh: &NamedFaceMesh, sil_faces: &mut Vec<HostSilFaceEntry>) {
    for tri in &mesh.triangles {
        let Some(normal) = triangle_normal(tri) else {
            continue;
        };
        let segs = vec![[tri[0], tri[1]], [tri[1], tri[2]], [tri[2], tri[0]]];
        sil_faces.push((mesh.key.clone(), normal, segs));
    }
}

fn triangle_normal(tri: &[[f64; 3]; 3]) -> Option<[f64; 3]> {
    let u = [
        tri[1][0] - tri[0][0],
        tri[1][1] - tri[0][1],
        tri[1][2] - tri[0][2],
    ];
    let v = [
        tri[2][0] - tri[0][0],
        tri[2][1] - tri[0][1],
        tri[2][2] - tri[0][2],
    ];
    let c = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let len = (c[0] * c[0] + c[1] * c[1] + c[2] * c[2]).sqrt();
    (len > Sketch3D::DIRECTION_TOL).then(|| [c[0] / len, c[1] / len, c[2] / len])
}

fn resolve_body_name(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    feature_id: oblikovati_foundation::DatumFeatureId,
    body_idx: usize,
) -> String {
    if let Ok(key) = evaluated.body_reference_key(feature_id) {
        let hex = hex_key(&key);
        if let Some(name) = doc.body_names().get(&hex) {
            return name.clone();
        }
    }
    format!("Solid{}", body_idx + 1)
}

fn face_aliases(key: &[u8], face_ordinal: usize) -> Vec<String> {
    let mut aliases = vec![format!("face:{face_ordinal}"), hex_key(key)];
    if let Ok(utf8) = std::str::from_utf8(key)
        && !utf8.is_empty()
    {
        aliases.push(utf8.to_owned());
    }
    aliases
}

fn hex_key(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        use std::fmt::Write as _;
        let _ = write!(&mut out, "{b:02x}");
    }
    out
}

fn mesh_plane_frame(mesh: &NamedFaceMesh) -> Option<[[f64; 3]; 4]> {
    let origin = mesh.triangles.first()?[0];
    let normal = averaged_mesh_normal(&mesh.normals)?;
    if !mesh_normals_coplanar(&mesh.normals, normal) {
        return None;
    }
    let (u, v) = orthonormal_basis(normal);
    Some([origin, u, v, normal])
}

fn averaged_mesh_normal(normals: &[[[f64; 3]; 3]]) -> Option<[f64; 3]> {
    let mut n = [0.0_f64; 3];
    for v in normals.iter().flatten() {
        n = [n[0] + v[0], n[1] + v[1], n[2] + v[2]];
    }
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    (len > Sketch3D::DIRECTION_TOL).then(|| [n[0] / len, n[1] / len, n[2] / len])
}

fn mesh_normals_coplanar(normals: &[[[f64; 3]; 3]], unit_normal: [f64; 3]) -> bool {
    normals.iter().flatten().all(|v| {
        let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
        if len <= Sketch3D::DIRECTION_TOL {
            return true;
        }
        let dot = (v[0] * unit_normal[0] + v[1] * unit_normal[1] + v[2] * unit_normal[2]) / len;
        dot >= 0.999
    })
}

fn orthonormal_basis(n: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let ref_v = if n[0].abs() < 0.9 {
        [1.0, 0.0, 0.0]
    } else {
        [0.0, 1.0, 0.0]
    };
    let u_raw = [
        ref_v[1] * n[2] - ref_v[2] * n[1],
        ref_v[2] * n[0] - ref_v[0] * n[2],
        ref_v[0] * n[1] - ref_v[1] * n[0],
    ];
    let ul = (u_raw[0] * u_raw[0] + u_raw[1] * u_raw[1] + u_raw[2] * u_raw[2]).sqrt();
    let u = [u_raw[0] / ul, u_raw[1] / ul, u_raw[2] / ul];
    let v = [
        n[1] * u[2] - n[2] * u[1],
        n[2] * u[0] - n[0] * u[2],
        n[0] * u[1] - n[1] * u[0],
    ];
    (u, v)
}

fn command_label(method: &str) -> &'static str {
    match method {
        METHOD_SKETCH3_D_CREATE => "Create 3D Sketch",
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
