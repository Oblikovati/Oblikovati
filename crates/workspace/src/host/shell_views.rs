// SPDX-License-Identifier: GPL-2.0-only
//! Window frames, document tabs, per-document views, layouts, and named camera views
//! wire handlers for [`crate::WorkspaceHost`].

use super::{
    commands_camera::{apply_camera_view, camera_view_from},
    decode_wire_arguments, encode_wire_reply, ok_reply,
    views_args::resolve_view_doc,
};
use crate::{shell_state::DocumentViewsState, workspace_state::WorkspaceState};
use oblikovati_api::{Error, types::GRAPHICS_VIEW_TYPE, wire::*};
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

fn ensure_doc_views(ws: &mut WorkspaceState, doc_id: DocumentId) -> &mut DocumentViewsState {
    let cam = camera_view_from(ws);
    let mode = ws.display_mode();
    ws.shell
        .stores
        .document_views
        .entry(doc_id)
        .or_insert_with(|| DocumentViewsState::new_with_camera(cam, mode))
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
    let state = ensure_doc_views(ws, doc_id);
    encode_wire_reply(&list_views_result(state))
}

fn views_add(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddViewArgs = decode_wire_arguments(METHOD_VIEWS_ADD, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_ADD)?;
    let cam = camera_view_from(ws);
    let mode = ws.display_mode();
    let state = ensure_doc_views(ws, doc_id);
    let info = build_added_view(state.views.len(), args, cam, mode);
    state.views.push(info.clone());
    encode_wire_reply(&info)
}

fn build_added_view(
    idx: usize,
    args: AddViewArgs,
    cam: CameraView,
    display_mode: oblikovati_api::types::DisplayModeEnum,
) -> ViewInfo {
    let camera = if args.copy_active_camera {
        cam
    } else {
        CameraView::default()
    };
    ViewInfo {
        index: idx as i64,
        name: resolve_added_view_name(idx, args.name),
        active: false,
        view_type: GRAPHICS_VIEW_TYPE,
        camera,
        display_mode,
    }
}

fn resolve_added_view_name(idx: usize, name: String) -> String {
    if name.trim().is_empty() {
        format!("View {}", idx + 1)
    } else {
        name
    }
}

fn views_activate(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ActivateViewArgs = decode_wire_arguments(METHOD_VIEWS_ACTIVATE, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_ACTIVATE)?;
    let state = ensure_doc_views(ws, doc_id);
    let idx = resolve_view_index(state, args.index, METHOD_VIEWS_ACTIVATE)?;
    state.active_index = idx;
    for (i, view) in state.views.iter_mut().enumerate() {
        view.active = i == idx;
    }
    let camera = state.views[idx].camera.clone();
    let reply = list_views_result(state);
    apply_camera_view(ws, &camera);
    encode_wire_reply(&reply)
}

fn views_close(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CloseViewArgs = decode_wire_arguments(METHOD_VIEWS_CLOSE, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_CLOSE)?;
    let state = ensure_doc_views(ws, doc_id);
    let len = state.views.len();
    if len <= 1 {
        let view_name = state.views.first().map_or("View 1", |v| v.name.as_str());
        return Err(Error(format!(
            "views.close: view index {} ({view_name:?}) with view count {len}: expected view count > 1",
            args.index
        )));
    }
    let idx = resolve_view_index(state, args.index, METHOD_VIEWS_CLOSE)?;
    state.views.remove(idx);
    reindex_views(state);
    encode_wire_reply(&list_views_result(state))
}

fn reindex_views(state: &mut DocumentViewsState) {
    if state.active_index >= state.views.len() {
        state.active_index = state.views.len().saturating_sub(1);
    }
    for (i, view) in state.views.iter_mut().enumerate() {
        view.index = i as i64;
        view.active = i == state.active_index;
    }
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
    let state = ensure_doc_views(ws, doc_id);
    let idx = resolve_view_index(state, args.index, METHOD_VIEWS_RENAME)?;
    state.views[idx].name = args.name;
    encode_wire_reply(&state.views[idx])
}

fn views_get_layout(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListViewsArgs = decode_wire_arguments(METHOD_VIEWS_GET_LAYOUT, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_GET_LAYOUT)?;
    let layout = ensure_doc_views(ws, doc_id).layout;
    encode_wire_reply(&LayoutResult {
        document: doc_id.raw(),
        layout,
    })
}

fn views_set_layout(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetLayoutArgs = decode_wire_arguments(METHOD_VIEWS_SET_LAYOUT, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_SET_LAYOUT)?;
    let state = ensure_doc_views(ws, doc_id);
    state.layout = args.layout;
    encode_wire_reply(&LayoutResult {
        document: doc_id.raw(),
        layout: state.layout,
    })
}

fn views_list_named(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListViewsArgs = decode_wire_arguments(METHOD_VIEWS_LIST_NAMED, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_LIST_NAMED)?;
    let views = ensure_doc_views(ws, doc_id)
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
    ensure_doc_views(ws, doc_id)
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
    let camera = ensure_doc_views(ws, doc_id)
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
    ensure_doc_views(ws, doc_id)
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
