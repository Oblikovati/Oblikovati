// SPDX-License-Identifier: GPL-2.0-only
//! `pointClouds.*`: attach a scan file to the active part, and change or measure the scans.

use super::{decode_wire_arguments, encode_wire_reply, part_body::active_part_id};
use crate::{types::WorkspaceError, workspace::Workspace, workspace_state::WorkspaceState};
use oblikovati_api::{Error, types::Point, wire::*};
use oblikovati_foundation::DomainError;
use oblikovati_part::{PartDocument, PartFeatureDefinition};
use oblikovati_sketch::SketchPlane;
use oblikovati_storage::DocumentFiles;
use std::path::Path;

pub(super) const METHODS: &[&str] = &[
    METHOD_POINT_CLOUDS_ADD_CROP,
    METHOD_POINT_CLOUDS_ATTACH,
    METHOD_POINT_CLOUDS_DELETE,
    METHOD_POINT_CLOUDS_DELETE_CROP,
    METHOD_POINT_CLOUDS_FIT_PLANE,
    METHOD_POINT_CLOUDS_FROM_MODEL_SPACE,
    METHOD_POINT_CLOUDS_GET,
    METHOD_POINT_CLOUDS_LIST,
    METHOD_POINT_CLOUDS_LIST_CROPS,
    METHOD_POINT_CLOUDS_NEAREST_POINT,
    METHOD_POINT_CLOUDS_SET_CROP_ACTIVE,
    METHOD_POINT_CLOUDS_SET_DENSITY,
    METHOD_POINT_CLOUDS_SET_DISPLAY_MODE,
    METHOD_POINT_CLOUDS_SET_SCALE,
    METHOD_POINT_CLOUDS_SET_TRANSFORM,
    METHOD_POINT_CLOUDS_SET_VISIBLE,
    METHOD_POINT_CLOUDS_TO_MODEL_SPACE,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    match method {
        METHOD_POINT_CLOUDS_FIT_PLANE => Some(fit_plane(ws, request)),
        _ if METHODS.contains(&method) => Some(query_or_edit(ws, method, request)),
        _ => None,
    }
}

pub(super) fn attach(
    ws: &mut WorkspaceState,
    args: &AttachPointCloudArgs,
    bytes: Vec<u8>,
) -> Result<Vec<u8>, Error> {
    let id = active_part_id(ws)?;
    let source = args.full_file_name.trim();
    let attached = ws.edit_part(id, "Attach Point Cloud", |part| {
        part.attach_point_cloud(&args.name, source, bytes)
    });
    let (info, _) = attached.map_err(|cause| Error(cause.to_string()))?;
    encode_wire_reply(&info)
}

impl<F: DocumentFiles> Workspace<F> {
    /// Attach the sampled points of a scan file to the active part as one undo step. The limits
    /// are a part in percent and the largest number of points.
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::{DocumentKind, SystemGuidSource};
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.create_document(DocumentKind::Part, "Hood", "0.171.0", &mut SystemGuidSource).unwrap();
    /// ws.files_mut().insert("/a.xyz", b"0 0 0\n1 0 0\n".to_vec()).unwrap();
    /// let made = ws.import_point_cloud("/a.xyz", [50.0, 1e6]).unwrap();
    /// assert_eq!(made.total_point_count, 1);
    /// ```
    pub fn import_point_cloud(
        &mut self,
        file: &str,
        limits: [f64; 2],
    ) -> Result<PointCloudInfo, WorkspaceError> {
        let id = active_part_id(&self.state);
        let id = id.map_err(|cause| WorkspaceError::Invalid(cause.0))?;
        let (_, bytes) = self.read_canonical(Path::new(file))?;
        let attached = self.state.edit_part(id, "Import Cloud", |part| {
            part.attach_thinned_cloud(file, &bytes, limits)
        });
        attached.map(|(info, _)| info)
    }
}

fn query_or_edit(ws: &mut WorkspaceState, method: &str, request: &[u8]) -> Result<Vec<u8>, Error> {
    let id = active_part_id(ws)?;
    let json = match request {
        [] => "{}",
        _ => std::str::from_utf8(request)
            .map_err(|cause| Error(format!("{method}: expected UTF-8 JSON: {cause}")))?,
    };
    let part = ws.require_part(id).map_err(|e| Error(e.to_string()))?;
    let reply = match part.document().query_point_clouds(method, json) {
        Some(reply) => reply.map_err(|e| Error(e.to_string()))?,
        None => {
            let edited = ws.edit_part(id, undo_label(method), |part| {
                let reply = part.edit_point_clouds(method, json);
                reply.unwrap_or_else(|| Err(unknown(method)))
            });
            edited.map_err(|e| Error(e.to_string()))?.0
        }
    };
    Ok(reply.into_bytes())
}

fn undo_label(method: &str) -> &'static str {
    match method {
        METHOD_POINT_CLOUDS_DELETE => "Delete Point Cloud",
        METHOD_POINT_CLOUDS_SET_VISIBLE => "Point Cloud Visibility",
        METHOD_POINT_CLOUDS_SET_TRANSFORM => "Move Point Cloud",
        METHOD_POINT_CLOUDS_SET_SCALE => "Scale Point Cloud",
        METHOD_POINT_CLOUDS_SET_DENSITY => "Point Cloud Density",
        METHOD_POINT_CLOUDS_SET_DISPLAY_MODE => "Point Cloud Display Mode",
        _ => "Crop Point Cloud",
    }
}

fn unknown(method: &str) -> DomainError {
    DomainError::Validation {
        subject: method.to_owned(),
        expected: format!("one of {METHODS:?}"),
    }
}

fn fit_plane(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: FitPointCloudPlaneArgs =
        decode_wire_arguments(METHOD_POINT_CLOUDS_FIT_PLANE, request)?;
    let id = active_part_id(ws)?;
    let part = ws.require_part(id).map_err(|e| Error(e.to_string()))?;
    let plane = part.document().point_cloud_plane(&args.cloud);
    let (origin, normal) = plane.map_err(|e| Error(e.to_string()))?;
    let [origin, normal] = [origin, normal].map(|[x, y, z]| Point { x, y, z });
    let plane = plane_from(&origin, &normal)?;
    let (work_plane, _) = ws
        .edit_part(id, "Fit Plane to Point Cloud", |doc| add_plane(doc, plane))
        .map_err(|e| Error(e.to_string()))?;
    encode_wire_reply(&FitPointCloudPlaneResult {
        work_plane,
        origin,
        normal,
    })
}

fn add_plane(doc: &mut PartDocument, plane: SketchPlane) -> Result<String, DomainError> {
    let name = doc.next_work_plane_name();
    doc.append_feature(&name, PartFeatureDefinition::work_plane_fixed(plane))?;
    Ok(name)
}

/// Build a right-handed frame. The X axis starts from the world axis that is most
/// perpendicular to the normal, so the frame is stable for every direction.
fn plane_from(origin: &Point, normal: &Point) -> Result<SketchPlane, Error> {
    let n = [normal.x, normal.y, normal.z];
    let least = (0..3)
        .min_by(|&a, &b| n[a].abs().total_cmp(&n[b].abs()))
        .unwrap_or(0);
    let mut seed = [0.0; 3];
    seed[least] = 1.0;
    let y_axis = cross(n, seed);
    let x_axis = cross(y_axis, n);
    SketchPlane::from_directions(
        [origin.x, origin.y, origin.z],
        x_axis,
        y_axis,
        Default::default(),
    )
    .map_err(|cause| Error(format!("pointClouds.fitPlane normal {n:?}: {cause}")))
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}
