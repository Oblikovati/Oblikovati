// SPDX-License-Identifier: GPL-2.0-only
//! 3D Sketch (`sketch3d.*`) wire routing for [`crate::WorkspaceHost`].

use super::sketch::{active_part, active_part_id};
use crate::workspace_state::WorkspaceState;
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::{DocumentId, DomainError};
use oblikovati_part::{EvaluatedPart, NamedFaceMesh, PartDocument};
use oblikovati_sketch::Sketch3D;

type HostBodyEntry = (String, Vec<(Vec<u8>, [f64; 3], Vec<[[f64; 3]; 2]>)>);
type HostPlaneEntry = (Vec<String>, usize, [[f64; 3]; 4]);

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
    let (bodies, planes) = build_host_context(ws, id, method);
    let label = command_label(method);
    let (reply, _) = ws
        .edit_part(id, label, |doc| {
            doc.edit_spatial_sketches(|sketches, params, ids| {
                Sketch3D::dispatch_wire_command_with_context(
                    sketches, params, ids, &bodies, &planes, method, request,
                )
                .map_err(|e| DomainError::Validation {
                    subject: method.to_owned(),
                    expected: e.0,
                })
            })
        })
        .map_err(|e| Error(e.to_string()))?;
    Ok(reply)
}

fn build_host_context(
    ws: &mut WorkspaceState,
    id: DocumentId,
    method: &str,
) -> (Vec<HostBodyEntry>, Vec<HostPlaneEntry>) {
    if !matches!(
        method,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE | METHOD_SKETCH3_D_ADD_CONSTRAINT
    ) {
        return (Vec::new(), Vec::new());
    }
    let Ok(evaluated) = ws.evaluate_part(id) else {
        return (Vec::new(), Vec::new());
    };
    let Ok(doc) = active_part(ws) else {
        return (Vec::new(), Vec::new());
    };
    let mut bodies = Vec::new();
    let mut planes = Vec::new();
    collect_work_planes(doc, &evaluated, &mut planes);
    collect_body_faces(doc, &evaluated, &mut bodies, &mut planes);
    (bodies, planes)
}

fn collect_work_planes(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    planes: &mut Vec<HostPlaneEntry>,
) {
    for feature in doc.features().features() {
        if feature.definition().kind() != "work-plane" {
            continue;
        }
        if let Ok(plane) = evaluated.datum_plane(feature.id()) {
            let recipe = plane.recipe();
            let aliases = vec![
                feature.name().to_owned(),
                format!("plane/{}", feature.id().0),
            ];
            planes.push((
                aliases,
                0,
                [recipe.origin, recipe.x_axis, recipe.y_axis, plane.normal()],
            ));
        }
    }
}

fn collect_body_faces(
    doc: &PartDocument,
    evaluated: &EvaluatedPart,
    bodies: &mut Vec<HostBodyEntry>,
    planes: &mut Vec<HostPlaneEntry>,
) {
    let mut face_ordinal = 0usize;
    for (body_idx, (feature_id, _slot)) in evaluated.live_body_slots().into_iter().enumerate() {
        let Ok(meshes) = evaluated.tessellate_body(feature_id, oblikovati_drawing::DISPLAY_MESH)
        else {
            continue;
        };
        let body_name = resolve_body_name(doc, evaluated, feature_id, body_idx);
        let mut sil_faces = Vec::with_capacity(meshes.len());
        for mesh in &meshes {
            if let Some([origin, u, v, normal]) = mesh_plane_frame(mesh) {
                let aliases = face_aliases(&mesh.key, face_ordinal);
                planes.push((aliases, face_ordinal, [origin, u, v, normal]));
                sil_faces.push((mesh.key.clone(), normal, mesh.boundary_segments()));
            }
            face_ordinal += 1;
        }
        if !sil_faces.is_empty() {
            bodies.push((body_name, sil_faces));
        }
    }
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
    let mut n = [0.0_f64; 3];
    for tri in &mesh.normals {
        for v in tri {
            n[0] += v[0];
            n[1] += v[1];
            n[2] += v[2];
        }
    }
    let len = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if len <= 1.0e-12 {
        return None;
    }
    let normal = [n[0] / len, n[1] / len, n[2] / len];
    let (u, v) = orthonormal_basis(normal);
    Some([origin, u, v, normal])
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
