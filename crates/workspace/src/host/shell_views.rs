// SPDX-License-Identifier: GPL-2.0-only
//! Window frames, document tabs, per-document views, layouts, and named camera views
//! wire handlers for [`crate::WorkspaceHost`].

use super::{
    commands_camera::camera_view_from, decode_wire_arguments, encode_wire_reply, ok_reply,
    views_args::resolve_view_doc,
};
use crate::{
    shell_state::DocumentViewsState, workspace_state::WorkspaceState,
    workspace_windows::apply_camera_view,
};
use oblikovati_api::{Error, types::LAYOUT_SINGLE, wire::*};
use oblikovati_foundation::DocumentId;

pub(super) const METHODS: &[&str] = &[
    METHOD_WINDOWS_LIST_FRAMES,
    METHOD_WINDOWS_LIST_TABS,
    METHOD_WINDOWS_ACTIVATE_TAB,
    METHOD_WINDOWS_CLOSE_TAB,
    METHOD_VIEWS_LIST,
    METHOD_VIEWS_ADD,
    METHOD_VIEWS_ACTIVATE,
    METHOD_VIEWS_CLOSE,
    METHOD_VIEWS_RENAME,
    METHOD_VIEWS_GET_LAYOUT,
    METHOD_VIEWS_SET_LAYOUT,
    METHOD_VIEWS_LIST_NAMED,
    METHOD_VIEWS_CAPTURE_NAMED,
    METHOD_VIEWS_RESTORE_NAMED,
    METHOD_VIEWS_DELETE_NAMED,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    if method.starts_with("windows.") {
        return try_windows(ws, method, request);
    }
    if method.starts_with("views.") {
        return try_views(ws, method, request);
    }
    None
}

fn try_windows(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_WINDOWS_LIST_FRAMES => list_frames(ws),
        METHOD_WINDOWS_LIST_TABS => list_tabs(ws),
        METHOD_WINDOWS_ACTIVATE_TAB => activate_tab(ws, request),
        METHOD_WINDOWS_CLOSE_TAB => close_tab(ws, request),
        _ => return None,
    })
}

fn list_frames(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let active_name = ws.active_document().map(|doc| doc.display_name());
    let frame = ws.shell.live_window_frame(active_name);
    encode_wire_reply(&ListViewFramesResult {
        frames: Some(vec![frame]),
    })
}

fn list_tabs(ws: &WorkspaceState) -> Result<Vec<u8>, Error> {
    let active = ws.active_document_id();
    let tabs = ws
        .documents
        .iter()
        .map(|(&id, doc)| ViewTabInfo {
            document: id.raw(),
            title: doc.display_name().to_owned(),
            active: active == Some(id),
            dirty: doc.is_dirty(),
        })
        .collect();
    encode_wire_reply(&ListViewTabsResult { tabs: Some(tabs) })
}

fn activate_tab(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ActivateViewTabArgs = decode_wire_arguments(METHOD_WINDOWS_ACTIVATE_TAB, request)?;
    let id = DocumentId::new(args.document).map_err(|e| Error(e.to_string()))?;
    ws.set_active_document(id)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn close_tab(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CloseViewTabArgs = decode_wire_arguments(METHOD_WINDOWS_CLOSE_TAB, request)?;
    let id = DocumentId::new(args.document).map_err(|e| Error(e.to_string()))?;
    ws.close_document(id, args.force)
        .map_err(|e| Error(e.to_string()))?;
    ok_reply()
}

fn try_views(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    Some(match method {
        METHOD_VIEWS_LIST => views_list(ws, request),
        METHOD_VIEWS_ADD => views_add(ws, request),
        METHOD_VIEWS_ACTIVATE => views_activate(ws, request),
        METHOD_VIEWS_CLOSE => views_close(ws, request),
        METHOD_VIEWS_RENAME => views_rename(ws, request),
        METHOD_VIEWS_GET_LAYOUT => views_get_layout(ws, request),
        METHOD_VIEWS_SET_LAYOUT => views_set_layout(ws, request),
        METHOD_VIEWS_LIST_NAMED => views_list_named(ws, request),
        METHOD_VIEWS_CAPTURE_NAMED => views_capture_named(ws, request),
        METHOD_VIEWS_RESTORE_NAMED => views_restore_named(ws, request),
        METHOD_VIEWS_DELETE_NAMED => views_delete_named(ws, request),
        _ => return None,
    })
}

fn resolve_view_index(
    state: &DocumentViewsState,
    index: i64,
    method: &str,
) -> Result<usize, Error> {
    let len = state.views.len();
    usize::try_from(index)
        .ok()
        .filter(|&i| i < len)
        .ok_or_else(|| {
            Error(format!(
                "{method} index {index}: expected a view index in 0..{len} (open view count {len})"
            ))
        })
}

fn list_views_result(state: &DocumentViewsState) -> ListViewsResult {
    ListViewsResult {
        views: Some(state.views.clone()),
        active_index: state.active_index as i64,
        layout: state.layout,
    }
}

fn views_list(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListViewsArgs = decode_wire_arguments(METHOD_VIEWS_LIST, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_LIST)?;
    let camera = ws.document_camera_view(doc_id);
    let state = ws.document_views(doc_id);
    // The view in front moves with the viewport, so its saved camera can be old.
    state.views[state.active_index].camera = camera;
    encode_wire_reply(&list_views_result(state))
}

fn views_add(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddViewArgs = decode_wire_arguments(METHOD_VIEWS_ADD, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_ADD)?;
    encode_wire_reply(&ws.add_view(doc_id, args.name, args.copy_active_camera))
}

fn views_activate(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ActivateViewArgs = decode_wire_arguments(METHOD_VIEWS_ACTIVATE, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_ACTIVATE)?;
    let views = ws.document_views(doc_id);
    let index = resolve_view_index(views, args.index, METHOD_VIEWS_ACTIVATE)?;
    ws.activate_view(doc_id, index);
    encode_wire_reply(&list_views_result(ws.document_views(doc_id)))
}

fn views_close(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CloseViewArgs = decode_wire_arguments(METHOD_VIEWS_CLOSE, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_CLOSE)?;
    let views = ws.document_views(doc_id);
    let index = resolve_view_index(views, args.index, METHOD_VIEWS_CLOSE)?;
    ws.close_view(doc_id, index)
        .map_err(|cause| Error(cause.to_string()))?;
    encode_wire_reply(&list_views_result(ws.document_views(doc_id)))
}

fn views_rename(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RenameViewArgs = decode_wire_arguments(METHOD_VIEWS_RENAME, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_RENAME)?;
    if args.name.trim().is_empty() {
        return Err(Error(format!(
            "views.rename: name {:?}: expected non-empty view name",
            args.name
        )));
    }
    let state = ws.document_views(doc_id);
    let idx = resolve_view_index(state, args.index, METHOD_VIEWS_RENAME)?;
    state.views[idx].name = args.name;
    encode_wire_reply(&state.views[idx])
}

fn views_get_layout(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListViewsArgs = decode_wire_arguments(METHOD_VIEWS_GET_LAYOUT, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_GET_LAYOUT)?;
    let layout = ws.document_views(doc_id).layout;
    encode_wire_reply(&LayoutResult {
        document: doc_id.raw(),
        layout,
    })
}

fn views_set_layout(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetLayoutArgs = decode_wire_arguments(METHOD_VIEWS_SET_LAYOUT, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_SET_LAYOUT)?;
    if args.layout != LAYOUT_SINGLE {
        return Err(Error(format!(
            "views.setLayout: layout {:?}: expected the single view; the window does not divide \
             into more views yet",
            args.layout
        )));
    }
    let state = ws.document_views(doc_id);
    state.layout = args.layout;
    encode_wire_reply(&LayoutResult {
        document: doc_id.raw(),
        layout: state.layout,
    })
}

fn views_list_named(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListViewsArgs = decode_wire_arguments(METHOD_VIEWS_LIST_NAMED, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_LIST_NAMED)?;
    let views = ws
        .document_views(doc_id)
        .named
        .iter()
        .map(|(name, camera)| NamedViewInfo {
            name: name.clone(),
            camera: camera.clone(),
        })
        .collect();
    encode_wire_reply(&NamedViewsResult { views: Some(views) })
}

fn views_capture_named(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CaptureNamedViewArgs = decode_wire_arguments(METHOD_VIEWS_CAPTURE_NAMED, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_CAPTURE_NAMED)?;
    if args.name.trim().is_empty() {
        return Err(Error(format!(
            "views.captureNamed: name {:?}: expected non-empty view name",
            args.name
        )));
    }
    let camera = camera_view_from(ws);
    ws.document_views(doc_id)
        .named
        .insert(args.name.clone(), camera.clone());
    encode_wire_reply(&NamedViewInfo {
        name: args.name,
        camera,
    })
}

fn views_restore_named(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: NamedViewRefArgs = decode_wire_arguments(METHOD_VIEWS_RESTORE_NAMED, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_RESTORE_NAMED)?;
    let camera = ws
        .document_views(doc_id)
        .named
        .get(&args.name)
        .cloned()
        .ok_or_else(|| {
            Error(format!(
                "views.restoreNamed: view {:?}: expected a captured named view",
                args.name
            ))
        })?;
    apply_camera_view(ws, &camera);
    encode_wire_reply(&camera)
}

fn views_delete_named(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: NamedViewRefArgs = decode_wire_arguments(METHOD_VIEWS_DELETE_NAMED, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_DELETE_NAMED)?;
    ws.document_views(doc_id)
        .named
        .remove(&args.name)
        .ok_or_else(|| {
            Error(format!(
                "views.deleteNamed: view {:?}: expected a captured named view",
                args.name
            ))
        })?;
    ok_reply()
}
