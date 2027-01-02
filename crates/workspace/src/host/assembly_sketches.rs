// SPDX-License-Identifier: GPL-2.0-only
//! The requests for the sketches and the work features of an assembly (#4428). They run on the part
//! that borrows them. A new sketch can also use a planar face of a component.

use super::{
    decode_wire_arguments, encode_wire_reply, part_body, sketch, sketch_extra, sketch_regions,
    sketch3d,
};
use crate::{
    types::WorkspaceError, workspace_component_pick::component_face_axes,
    workspace_state::WorkspaceState,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};

type Reply = Result<Vec<u8>, Error>;

const WORK_METHODS: [&str; 11] = [
    METHOD_WORK_PLANES_CREATE,
    METHOD_WORK_PLANES_REDEFINE,
    METHOD_WORK_PLANES_FLIP_NORMAL,
    METHOD_WORK_PLANES_LIST,
    METHOD_WORK_AXES_CREATE,
    METHOD_WORK_AXES_LIST,
    METHOD_WORK_POINTS_CREATE,
    METHOD_WORK_POINTS_LIST,
    METHOD_WORK_FEATURES_DELETE,
    METHOD_WORK_FEATURES_EDIT,
    METHOD_WORK_FEATURES_SET_VISIBLE,
];
/// The assembly has no place for the visibility of its origin items.
const ORIGIN: &str = "origin/";

/// `None` when the document in front is not an assembly, or when the method is not for a
/// sketch or a work feature.
pub(super) fn try_dispatch(ws: &mut WorkspaceState, method: &str, request: &[u8]) -> Option<Reply> {
    let front = ws.active_document_id()?;
    ws.document(front)?.as_assembly()?;
    if !is_sketch_method(method) && !WORK_METHODS.contains(&method) {
        return None;
    }
    if let Err(cause) = refuse_origin(method, request) {
        return Some(Err(cause));
    }
    if method == METHOD_SKETCH_CREATE
        && let Some(reply) = sketch_on_component(ws, front, request)
    {
        return Some(reply);
    }
    let done = ws.on_sketch_owner(front, |ws| dispatch(ws, method, request));
    Some(done.unwrap_or_else(|cause| Err(Error(cause.to_string()))))
}

fn is_sketch_method(method: &str) -> bool {
    [sketch::METHODS, sketch_regions::METHODS, sketch3d::METHODS]
        .iter()
        .any(|methods| methods.contains(&method))
        || oblikovati_sketch::SketchToolSlice::EXTRA_WIRE_METHODS.contains(&method)
}

fn refuse_origin(method: &str, request: &[u8]) -> Result<(), Error> {
    if method != METHOD_WORK_FEATURES_SET_VISIBLE {
        return Ok(());
    }
    let args: SetWorkFeatureVisibleArgs = decode_wire_arguments(method, request)?;
    if !args.ref_.starts_with(ORIGIN) {
        return Ok(());
    }
    let expected = "expected a work feature of the assembly; an assembly does not draw its origin";
    Err(Error(format!("{method} {:?}: {expected}", args.ref_)))
}

/// `None` when the plane of the request is not on a component.
fn sketch_on_component(ws: &mut WorkspaceState, id: DocumentId, request: &[u8]) -> Option<Reply> {
    let args: CreateSketchArgs = match decode_wire_arguments(METHOD_SKETCH_CREATE, request) {
        Ok(args) => args,
        Err(cause) => return Some(Err(cause)),
    };
    let face = args.plane.trim();
    if !face.starts_with("occurrence/") {
        return None;
    }
    let made = add_on_face(ws, id, face).map_err(|cause| Error(cause.to_string()));
    Some(made.and_then(|sketch_index| {
        encode_wire_reply(&CreateSketchResult {
            sketch_index,
            plane: "face".into(),
        })
    }))
}

/// The sketch takes the present place of the face. The assembly has no reference to geometry of
/// a component in a sketch, thus the sketch stays there when the component moves.
fn add_on_face(ws: &mut WorkspaceState, id: DocumentId, face: &str) -> Result<i64, WorkspaceError> {
    let [origin, x, y] = component_face_axes(&*ws.evaluate_assembly(id)?, face)?;
    let refused = |cause: String| WorkspaceError::Invalid(format!("sketch on {face:?}: {cause}"));
    let plane = SketchPlane::from_axis_directions(origin, x, y, SketchPlaneOptions::default());
    let plane = plane.map_err(|cause| refused(cause.to_string()))?;
    ws.edit_sketch_owner(id, "Create Sketch", |part| {
        let name = format!("Sketch{}", part.sketches().sketches().len() + 1);
        let sketch = part.add_sketch(&name, plane, Sketch2D::default())?;
        let index = part.sketches().wire_index(sketch);
        index.map_err(sketch::sketch_err)
    })
}

fn dispatch(ws: &mut WorkspaceState, method: &str, request: &[u8]) -> Reply {
    sketch::try_dispatch(ws, method, request)
        .or_else(|| sketch_regions::try_dispatch(ws, method, request))
        .or_else(|| sketch_extra::try_dispatch(ws, method, request))
        .or_else(|| sketch3d::try_dispatch(ws, method, request))
        .or_else(|| part_body::try_dispatch(ws, method, request))
        .unwrap_or_else(|| {
            Err(Error(format!(
                "{method}: expected a sketch or a work feature"
            )))
        })
}
