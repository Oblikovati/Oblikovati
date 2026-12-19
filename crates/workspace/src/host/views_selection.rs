// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `model.{select,selection,clearSelection,deselect}`,
//! `lighting.addLight`, and `environment.set` served by [`crate::WorkspaceHost`] (#4304).

use super::{decode_wire_arguments, encode_wire_reply};
use crate::{
    selection::{SelectionItem, SelectionKind},
    workspace_state::WorkspaceState,
};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::DocumentId;

/// Persisted workspace studio lights and lighting environment.
#[derive(Clone, Debug, Default)]
pub(crate) struct WorkspaceViewStudioState {
    pub(crate) lights: Vec<LightInfo>,
    pub(crate) environment: EnvironmentView,
}

pub(super) const METHODS: &[&str] = &[
    METHOD_MODEL_SELECT,
    METHOD_MODEL_SELECTION,
    METHOD_MODEL_CLEAR_SELECTION,
    METHOD_MODEL_DESELECT,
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
        _ => None,
    }
}

fn lighting_add_light(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: AddLightArgs = decode_wire_arguments(METHOD_LIGHTING_ADD_LIGHT, request)?;
    let light = LightInfo {
        index: ws.session_scalars.view_studio.lights.len() as i64,
        light_definition_type: args.definition_type,
        on: true,
        intensity: 1.0,
        ..LightInfo::default()
    };
    ws.session_scalars.view_studio.lights.push(light.clone());
    encode_wire_reply(&light)
}

fn environment_set(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SetEnvironmentArgs = decode_wire_arguments(METHOD_ENVIRONMENT_SET, request)?;
    let preset = if args.preset.trim().is_empty() {
        "studio".to_owned()
    } else {
        args.preset.trim().to_owned()
    };
    ws.session_scalars.view_studio.environment = EnvironmentView {
        preset,
        file_path: String::new(),
        rotation: args.rotation,
        intensity: args.intensity,
        show_image: args.show_image,
    };
    encode_wire_reply(&ws.session_scalars.view_studio.environment)
}

fn model_select(ws: &mut WorkspaceState, request: &[u8]) -> Result<Vec<u8>, Error> {
    let args: SelectArgs = decode_wire_arguments(METHOD_MODEL_SELECT, request)?;
    let doc_id = ws.active_document_id().ok_or_else(|| {
        Error(format!(
            "model.select refs {:?}: expected an active open document to select in, got none",
            args.refs.as_deref().unwrap_or_default()
        ))
    })?;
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
