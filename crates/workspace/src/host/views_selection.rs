// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `model.{select,selection,clearSelection,deselect}`, `views.*`,
//! `lighting.addLight`, and `environment.set` served by [`crate::WorkspaceHost`] (#4304).

use super::{decode_wire_arguments, encode_wire_reply, ok_reply};
use crate::{
    selection::{SelectionItem, SelectionKind},
    types::CameraState,
    workspace_state::WorkspaceState,
};
use oblikovati_api::{
    Error,
    types::{GRAPHICS_VIEW_TYPE, Point, Vector, ViewLayout},
    wire::*,
};
use oblikovati_foundation::DocumentId;
use std::collections::BTreeMap;

/// Persisted workspace view tabs, named views, studio lights, and lighting environment.
#[derive(Clone, Debug, Default)]
pub(crate) struct WorkspaceViewStudioState {
    pub(crate) view_names: BTreeMap<DocumentId, Vec<String>>,
    pub(crate) active_view_index: BTreeMap<DocumentId, usize>,
    pub(crate) view_layouts: BTreeMap<DocumentId, ViewLayout>,
    pub(crate) named_views: BTreeMap<DocumentId, BTreeMap<String, CameraState>>,
    pub(crate) lights: Vec<LightInfo>,
    pub(crate) environment: EnvironmentView,
}

pub(super) const METHODS: &[&str] = &[
    METHOD_MODEL_SELECT,
    METHOD_MODEL_SELECTION,
    METHOD_MODEL_CLEAR_SELECTION,
    METHOD_MODEL_DESELECT,
    METHOD_VIEWS_LIST,
    METHOD_VIEWS_ADD,
    METHOD_VIEWS_ACTIVATE,
    METHOD_VIEWS_CLOSE,
    METHOD_VIEWS_RENAME,
    METHOD_VIEWS_GET_LAYOUT,
    METHOD_VIEWS_SET_LAYOUT,
    METHOD_VIEWS_CAPTURE_NAMED,
    METHOD_VIEWS_LIST_NAMED,
    METHOD_VIEWS_RESTORE_NAMED,
    METHOD_VIEWS_DELETE_NAMED,
    METHOD_LIGHTING_ADD_LIGHT,
    METHOD_ENVIRONMENT_SET,
];

pub(super) fn try_dispatch(
    ws: &mut WorkspaceState,
    method: &str,
    request: &[u8],
) -> Option<Result<Vec<u8>, Error>> {
    match method {
        METHOD_MODEL_SELECT => Some(model_select(ws, request)),
        METHOD_MODEL_SELECTION => Some(encode_wire_reply(&selection_snapshot(ws))),
        METHOD_MODEL_CLEAR_SELECTION => Some(model_clear_selection(ws)),
        METHOD_MODEL_DESELECT => Some(model_deselect(ws, request)),
        METHOD_LIGHTING_ADD_LIGHT => Some(lighting_add_light(ws, request)),
        METHOD_ENVIRONMENT_SET => Some(environment_set(ws, request)),
        _ => try_dispatch_views(ws, method, request),
    }
}

fn try_dispatch_views(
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
        METHOD_VIEWS_CAPTURE_NAMED => views_capture_named(ws, request),
        METHOD_VIEWS_LIST_NAMED => views_list_named(ws, request),
        METHOD_VIEWS_RESTORE_NAMED => views_restore_named(ws, request),
        METHOD_VIEWS_DELETE_NAMED => views_delete_named(ws, request),
        _ => return None,
    })
}

fn lighting_add_light(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddLightArgs = decode_wire_arguments(METHOD_LIGHTING_ADD_LIGHT, request)?;
    let light = LightInfo {
        index: ws.view_studio.lights.len() as i64,
        light_definition_type: args.definition_type,
        on: true,
        intensity: 1.0,
        ..LightInfo::default()
    };
    ws.view_studio.lights.push(light.clone());
    encode_wire_reply(&light)
}

fn environment_set(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetEnvironmentArgs = decode_wire_arguments(METHOD_ENVIRONMENT_SET, request)?;
    let preset = if args.preset.trim().is_empty() {
        "studio".to_owned()
    } else {
        args.preset.trim().to_owned()
    };
    ws.view_studio.environment = EnvironmentView {
        preset,
        file_path: String::new(),
        rotation: args.rotation,
        intensity: args.intensity,
        show_image: args.show_image,
    };
    encode_wire_reply(&ws.view_studio.environment)
}

fn model_select(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SelectArgs = decode_wire_arguments(METHOD_MODEL_SELECT, request)?;
    let doc_id = ws
        .active_document_id()
        .ok_or_else(|| Error("model.select: no active document".into()))?;
    let is_add = args.mode.eq_ignore_ascii_case("add");
    let is_toggle = args.mode.eq_ignore_ascii_case("toggle");
    if !is_add && !is_toggle {
        ws.selection.clear();
    }
    for r in args.refs.unwrap_or_default() {
        apply_select_ref(ws, doc_id, r, is_toggle);
    }
    encode_wire_reply(&selection_snapshot(ws))
}

fn apply_select_ref(ws: &mut WorkspaceState, doc_id: DocumentId, r: String, is_toggle: bool) {
    let item = selection_item_from_ref(doc_id, r);
    if is_toggle {
        let _ = ws.selection.toggle(item);
    } else {
        let _ = ws.selection.add(item);
    }
}

fn model_clear_selection(ws: &mut WorkspaceState) -> Result<Vec<u8>, Error> {
    ws.selection.clear();
    encode_wire_reply(&selection_snapshot(ws))
}

fn model_deselect(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: DeselectArgs = decode_wire_arguments(METHOD_MODEL_DESELECT, request)?;
    let to_remove = args.refs.unwrap_or_default();
    let kept: Vec<SelectionItem> = ws
        .selection
        .items()
        .iter()
        .filter(|it| !to_remove.contains(&it.reference_key))
        .cloned()
        .collect();
    ws.selection.clear();
    for item in kept {
        let _ = ws.selection.add(item);
    }
    encode_wire_reply(&selection_snapshot(ws))
}

fn selection_item_from_ref(doc_id: DocumentId, reference_key: String) -> SelectionItem {
    let kind = if reference_key.starts_with("face/") {
        SelectionKind::Face
    } else if reference_key.starts_with("edge/") {
        SelectionKind::Edge
    } else if reference_key.starts_with("vertex/") {
        SelectionKind::Vertex
    } else if reference_key.starts_with("body/") {
        SelectionKind::Body
    } else {
        SelectionKind::Any
    };
    SelectionItem {
        document: doc_id,
        kind,
        label: reference_key.clone(),
        reference_key,
    }
}

fn selection_snapshot(ws: &WorkspaceState) -> SelectionResult {
    let items = ws.selection.items();
    let kinds: Vec<i64> = items.iter().map(|i| selection_kind_code(i.kind)).collect();
    let refs: Vec<String> = items.iter().map(|i| i.reference_key.clone()).collect();
    SelectionResult {
        count: items.len() as i64,
        kinds: Some(kinds),
        refs: Some(refs),
    }
}

fn selection_kind_code(kind: SelectionKind) -> i64 {
    match kind {
        SelectionKind::Face => 1,
        SelectionKind::Edge => 2,
        SelectionKind::Vertex => 3,
        SelectionKind::Body => 4,
        _ => 0,
    }
}

fn views_list(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListViewsArgs = decode_wire_arguments(METHOD_VIEWS_LIST, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_LIST)?;
    ensure_default_view(ws, doc_id);
    encode_wire_reply(&build_views_list(ws, doc_id))
}

fn views_add(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddViewArgs = decode_wire_arguments(METHOD_VIEWS_ADD, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_ADD)?;
    ensure_default_view(ws, doc_id);
    let names = ws.view_studio.view_names.entry(doc_id).or_default();
    let name = if args.name.trim().is_empty() {
        format!("View {}", names.len() + 1)
    } else {
        args.name.trim().to_owned()
    };
    let idx = names.len();
    names.push(name.clone());
    ws.view_studio.active_view_index.insert(doc_id, idx);
    encode_wire_reply(&view_info(ws, idx, name, true))
}

fn views_activate(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ActivateViewArgs = decode_wire_arguments(METHOD_VIEWS_ACTIVATE, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_ACTIVATE)?;
    ensure_default_view(ws, doc_id);
    let idx = checked_view_index(ws, doc_id, args.index, METHOD_VIEWS_ACTIVATE)?;
    ws.view_studio.active_view_index.insert(doc_id, idx);
    encode_wire_reply(&build_views_list(ws, doc_id))
}

fn views_close(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CloseViewArgs = decode_wire_arguments(METHOD_VIEWS_CLOSE, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_CLOSE)?;
    ensure_default_view(ws, doc_id);
    let idx = checked_view_index(ws, doc_id, args.index, METHOD_VIEWS_CLOSE)?;
    remove_open_view(ws, doc_id, idx, args.index)?;
    encode_wire_reply(&build_views_list(ws, doc_id))
}

fn remove_open_view(
    ws: &mut WorkspaceState,
    doc_id: DocumentId,
    idx: usize,
    raw: i64,
) -> Result<(), Error> {
    let names = ws.view_studio.view_names.entry(doc_id).or_default();
    if names.len() <= 1 {
        let only = names.first().map_or("", String::as_str);
        return Err(Error(format!(
            "views.close index {raw} ({only:?}): cannot close the last view (expected > 1 open views)"
        )));
    }
    names.remove(idx);
    let max_idx = names.len().saturating_sub(1);
    let active = ws
        .view_studio
        .active_view_index
        .get(&doc_id)
        .copied()
        .unwrap_or(0)
        .min(max_idx);
    ws.view_studio.active_view_index.insert(doc_id, active);
    Ok(())
}

fn views_rename(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: RenameViewArgs = decode_wire_arguments(METHOD_VIEWS_RENAME, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_RENAME)?;
    ensure_default_view(ws, doc_id);
    let idx = checked_view_index(ws, doc_id, args.index, METHOD_VIEWS_RENAME)?;
    let name = require_non_empty_name(&args.name, "views.rename")?;
    set_view_name_slot(ws, doc_id, idx, &name);
    let active = ws
        .view_studio
        .active_view_index
        .get(&doc_id)
        .copied()
        .unwrap_or(0)
        == idx;
    encode_wire_reply(&view_info(ws, idx, name, active))
}

fn set_view_name_slot(ws: &mut WorkspaceState, doc_id: DocumentId, idx: usize, name: &str) {
    if let Some(slot) = ws
        .view_studio
        .view_names
        .get_mut(&doc_id)
        .and_then(|v| v.get_mut(idx))
    {
        *slot = name.to_owned();
    }
}

fn require_non_empty_name(raw: &str, method: &str) -> Result<String, Error> {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return Err(Error(format!(
            "{method} name {raw:?}: expected a non-empty view name"
        )));
    }
    Ok(trimmed.to_owned())
}

fn views_get_layout(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListViewsArgs = decode_wire_arguments(METHOD_VIEWS_GET_LAYOUT, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_GET_LAYOUT)?;
    let layout = ws
        .view_studio
        .view_layouts
        .get(&doc_id)
        .copied()
        .unwrap_or(ViewLayout(0));
    encode_wire_reply(&LayoutResult {
        document: doc_id.raw(),
        layout,
    })
}

fn views_set_layout(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetLayoutArgs = decode_wire_arguments(METHOD_VIEWS_SET_LAYOUT, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_SET_LAYOUT)?;
    ws.view_studio.view_layouts.insert(doc_id, args.layout);
    encode_wire_reply(&LayoutResult {
        document: doc_id.raw(),
        layout: args.layout,
    })
}

fn views_capture_named(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: CaptureNamedViewArgs = decode_wire_arguments(METHOD_VIEWS_CAPTURE_NAMED, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_CAPTURE_NAMED)?;
    let name = require_non_empty_name(&args.name, "views.captureNamed")?;
    let cam = ws.camera().clone();
    ws.view_studio
        .named_views
        .entry(doc_id)
        .or_default()
        .insert(name.clone(), cam.clone());
    encode_wire_reply(&NamedViewInfo {
        name,
        camera: camera_view_from(ws, &cam),
    })
}

fn views_list_named(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: ListViewsArgs = decode_wire_arguments(METHOD_VIEWS_LIST_NAMED, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_LIST_NAMED)?;
    let views: Vec<NamedViewInfo> = ws
        .view_studio
        .named_views
        .get(&doc_id)
        .into_iter()
        .flat_map(|map| map.iter())
        .map(|(name, cam)| NamedViewInfo {
            name: name.clone(),
            camera: camera_view_from(ws, cam),
        })
        .collect();
    encode_wire_reply(&NamedViewsResult { views: Some(views) })
}

fn views_restore_named(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: NamedViewRefArgs = decode_wire_arguments(METHOD_VIEWS_RESTORE_NAMED, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_RESTORE_NAMED)?;
    let cam = ws
        .view_studio
        .named_views
        .get(&doc_id)
        .and_then(|map| map.get(&args.name))
        .cloned()
        .ok_or_else(|| {
            Error(format!(
                "views.restoreNamed: expected existing named view, got {:?}",
                args.name
            ))
        })?;
    *ws.camera_mut() = cam.clone();
    encode_wire_reply(&camera_view_from(ws, &cam))
}

fn views_delete_named(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: NamedViewRefArgs = decode_wire_arguments(METHOD_VIEWS_DELETE_NAMED, request)?;
    let doc_id = resolve_view_doc(ws, args.document, METHOD_VIEWS_DELETE_NAMED)?;
    let removed = ws
        .view_studio
        .named_views
        .get_mut(&doc_id)
        .and_then(|m| m.remove(&args.name));
    if removed.is_none() {
        return Err(Error(format!(
            "views.deleteNamed: expected existing named view, got {:?}",
            args.name
        )));
    }
    ok_reply()
}

fn resolve_view_doc(ws: &WorkspaceState, raw: u64, method: &str) -> Result<DocumentId, Error> {
    if raw == 0 {
        return ws
            .active_document_id()
            .ok_or_else(|| Error(format!("{method}: no active document")));
    }
    let id = DocumentId::new(raw).map_err(|e| Error(format!("{method}: {e}")))?;
    ws.document(id)
        .ok_or_else(|| Error(format!("{method}: document {raw} is not open")))?;
    Ok(id)
}

fn ensure_default_view(ws: &mut WorkspaceState, doc_id: DocumentId) {
    let entry = ws.view_studio.view_names.entry(doc_id).or_default();
    if entry.is_empty() {
        entry.push("View 1".to_owned());
        ws.view_studio.active_view_index.insert(doc_id, 0);
    }
}

fn checked_view_index(
    ws: &WorkspaceState,
    doc_id: DocumentId,
    index: i64,
    method: &str,
) -> Result<usize, Error> {
    let count = ws.view_studio.view_names.get(&doc_id).map_or(0, Vec::len);
    let idx = usize::try_from(index)
        .map_err(|_| Error(format!("{method}: view index {index} out of range")))?;
    if idx >= count {
        return Err(Error(format!(
            "{method}: view index {index} out of range (count {count})"
        )));
    }
    Ok(idx)
}

fn build_views_list(ws: &WorkspaceState, doc_id: DocumentId) -> ListViewsResult {
    let active = ws
        .view_studio
        .active_view_index
        .get(&doc_id)
        .copied()
        .unwrap_or(0);
    let views = collect_doc_views(ws, doc_id, active);
    let layout = ws
        .view_studio
        .view_layouts
        .get(&doc_id)
        .copied()
        .unwrap_or(ViewLayout(0));
    ListViewsResult {
        views: Some(views),
        active_index: active as i64,
        layout,
    }
}

fn collect_doc_views(ws: &WorkspaceState, doc_id: DocumentId, active: usize) -> Vec<ViewInfo> {
    ws.view_studio
        .view_names
        .get(&doc_id)
        .into_iter()
        .flat_map(|v| v.iter().enumerate())
        .map(|(i, name)| view_info(ws, i, name.clone(), i == active))
        .collect()
}

fn view_info(ws: &WorkspaceState, index: usize, name: String, active: bool) -> ViewInfo {
    ViewInfo {
        index: index as i64,
        name,
        active,
        view_type: GRAPHICS_VIEW_TYPE,
        camera: camera_view_from(ws, ws.camera()),
        display_mode: ws.display_mode(),
    }
}

fn camera_view_from(ws: &WorkspaceState, cam: &CameraState) -> CameraView {
    CameraView {
        eye: point_xyz(cam.eye),
        target: point_xyz(cam.target),
        up: vector_xyz(cam.up),
        fov: cam.fov_degrees.to_radians(),
        projection: ws.camera_projection(),
    }
}

fn point_xyz([x, y, z]: [f64; 3]) -> Point {
    Point { x, y, z }
}

fn vector_xyz([x, y, z]: [f64; 3]) -> Vector {
    Vector { x, y, z }
}
