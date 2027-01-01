// SPDX-License-Identifier: GPL-2.0-only
//! The cameras that a document keeps under a name: `views.*Named` (#4304, #4405).
//!
//! They are metadata of the document, thus each change is one undo step and the file has them.

use super::{
    decode_wire_arguments, documents_metadata::edit_meta, encode_wire_reply, ok_reply,
    views_args::resolve_view_doc,
};
use crate::{workspace_state::WorkspaceState, workspace_windows::apply_camera_view};
use oblikovati_api::{
    Error,
    types::{Point, Vector},
    wire::*,
};
use oblikovati_foundation::{DocumentId, NamedViewCamera, NamedViews};

pub(super) const METHODS: &[&str] = &[
    METHOD_VIEWS_LIST_NAMED,
    METHOD_VIEWS_CAPTURE_NAMED,
    METHOD_VIEWS_RESTORE_NAMED,
    METHOD_VIEWS_DELETE_NAMED,
];
/// The names of the undo steps.
const NEW_CAMERA: &str = "New Camera";
const DELETE_CAMERA: &str = "Delete Camera";

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_VIEWS_LIST_NAMED => list(ws, request),
        METHOD_VIEWS_CAPTURE_NAMED => capture(ws, request),
        METHOD_VIEWS_RESTORE_NAMED => restore(ws, request),
        METHOD_VIEWS_DELETE_NAMED => delete(ws, request),
        _ => return None,
    })
}

fn kept_camera(view: &CameraView) -> NamedViewCamera {
    let (eye, target, up) = (&view.eye, &view.target, &view.up);
    NamedViewCamera {
        eye: [eye.x, eye.y, eye.z],
        target: [target.x, target.y, target.z],
        up: [up.x, up.y, up.z],
        fov: view.fov,
        projection: view.projection,
    }
}

fn view_of(camera: NamedViewCamera) -> CameraView {
    let point = |[x, y, z]: [f64; 3]| Point { x, y, z };
    let [x, y, z] = camera.up;
    CameraView {
        eye: point(camera.eye),
        target: point(camera.target),
        up: Vector { x, y, z },
        fov: camera.fov,
        projection: camera.projection,
    }
}

fn cameras_of(ws: &WorkspaceState, id: DocumentId) -> Option<&NamedViews> {
    ws.document(id)
        .map(|document| &document.metadata().named_views)
}

fn no_camera(method: &str, name: &str) -> Error {
    Error(format!(
        "{method}: view {name:?}: expected a captured named view"
    ))
}

fn list(ws: &WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListViewsArgs = decode_wire_arguments(METHOD_VIEWS_LIST_NAMED, request)?;
    let id = resolve_view_doc(ws, args.document, METHOD_VIEWS_LIST_NAMED)?;
    let cameras = cameras_of(ws, id).into_iter().flat_map(NamedViews::entries);
    let views = cameras.map(|(name, camera)| NamedViewInfo {
        name: name.to_owned(),
        camera: view_of(camera),
    });
    encode_wire_reply(&NamedViewsResult {
        views: Some(views.collect()),
    })
}

fn capture(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CaptureNamedViewArgs = decode_wire_arguments(METHOD_VIEWS_CAPTURE_NAMED, request)?;
    let id = resolve_view_doc(ws, args.document, METHOD_VIEWS_CAPTURE_NAMED)?;
    let camera = ws.document_camera_view(id);
    edit_meta(ws, id.raw(), NEW_CAMERA, |meta| {
        let kept = meta.named_views.capture(&args.name, kept_camera(&camera));
        kept.map_err(|cause| Error(format!("{METHOD_VIEWS_CAPTURE_NAMED}: {cause}")))
    })?;
    encode_wire_reply(&NamedViewInfo {
        name: args.name,
        camera,
    })
}

fn restore(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: NamedViewRefArgs = decode_wire_arguments(METHOD_VIEWS_RESTORE_NAMED, request)?;
    let id = resolve_view_doc(ws, args.document, METHOD_VIEWS_RESTORE_NAMED)?;
    let found = cameras_of(ws, id).and_then(|cameras| cameras.get(&args.name));
    let found = found.ok_or_else(|| no_camera(METHOD_VIEWS_RESTORE_NAMED, &args.name))?;
    let camera = view_of(found);
    apply_camera_view(ws, &camera);
    encode_wire_reply(&camera)
}

fn delete(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: NamedViewRefArgs = decode_wire_arguments(METHOD_VIEWS_DELETE_NAMED, request)?;
    let id = resolve_view_doc(ws, args.document, METHOD_VIEWS_DELETE_NAMED)?;
    edit_meta(ws, id.raw(), DELETE_CAMERA, |meta| {
        let is_deleted = meta.named_views.remove(&args.name);
        is_deleted
            .then_some(())
            .ok_or_else(|| no_camera(METHOD_VIEWS_DELETE_NAMED, &args.name))
    })?;
    ok_reply()
}

#[cfg(test)]
#[path = "named_cameras_tests.rs"]
mod tests;
