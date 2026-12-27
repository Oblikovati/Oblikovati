// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers of `clientGraphics.*`, `graphicsNode.*`, and `interactionGraphics.*` (#4389).

use super::{decode_wire_arguments as decode, encode_wire_reply, ok_reply};
use crate::{client_graphics::GraphicsGroup, workspace_state::WorkspaceState};
use oblikovati_api::{Error, wire::*};
use oblikovati_foundation::DocumentId;

pub(super) const METHODS: &[&str] = &[
    METHOD_CLIENT_GRAPHICS_SET,
    METHOD_CLIENT_GRAPHICS_LIST,
    METHOD_CLIENT_GRAPHICS_DELETE,
    METHOD_CLIENT_GRAPHICS_SET_VISIBLE,
    METHOD_CLIENT_GRAPHICS_UPDATE_SCALARS,
    METHOD_CLIENT_GRAPHICS_REGISTER_MAPPER,
    METHOD_CLIENT_GRAPHICS_LIST_MAPPERS,
    METHOD_CLIENT_GRAPHICS_SET_LEGEND,
    METHOD_CLIENT_GRAPHICS_DELETE_LEGEND,
    METHOD_CLIENT_GRAPHICS_LIST_LEGENDS,
    METHOD_GRAPHICS_NODE_SET_TRANSFORM,
    METHOD_GRAPHICS_NODE_SET_VISIBLE,
    METHOD_GRAPHICS_NODE_SET_SELECTABLE,
    METHOD_INTERACTION_GRAPHICS_UPDATE,
    METHOD_INTERACTION_GRAPHICS_CLEAR,
];

type Reply = Result<Vec<u8>, Error>;

pub(super) fn try_dispatch(ws: &mut WorkspaceState, method: &str, request: &[u8]) -> Option<Reply> {
    if !METHODS.contains(&method) {
        return None;
    }
    Some(match method {
        METHOD_CLIENT_GRAPHICS_REGISTER_MAPPER => register_mapper(ws, request),
        METHOD_CLIENT_GRAPHICS_LIST_MAPPERS => list_mappers(ws),
        _ => active_view(ws, method).and_then(|id| in_document(ws, id, method, request)),
    })
}

/// The graphics are in the 3D view of a document, thus a document must be open.
fn active_view(ws: &WorkspaceState, method: &str) -> Result<DocumentId, Error> {
    let id = ws.active_document_id();
    id.ok_or_else(|| {
        Error(format!(
            "{method}: no document is active: expected an open document"
        ))
    })
}

fn in_document(ws: &mut WorkspaceState, id: DocumentId, method: &str, request: &[u8]) -> Reply {
    let store = &ws.client_graphics;
    match method {
        METHOD_CLIENT_GRAPHICS_SET => set_group(ws, id, request),
        METHOD_CLIENT_GRAPHICS_LIST => encode_wire_reply(&ListClientGraphicsResult {
            groups: Some(store.group_list(id)),
        }),
        METHOD_CLIENT_GRAPHICS_LIST_LEGENDS => encode_wire_reply(&ListViewportLegendsResult {
            legends: Some(store.legend_list(id)),
        }),
        _ => {
            let done = change_graphics(ws, id, method, request)?;
            done.map_err(|cause| Error(format!("{method}: {cause}")))?;
            ok_reply()
        }
    }
}

/// The outer error is a request that has the wrong shape, and the inner one a refused change.
fn change_graphics(
    ws: &mut WorkspaceState,
    id: DocumentId,
    method: &str,
    request: &[u8],
) -> Result<Result<(), String>, Error> {
    match method {
        METHOD_INTERACTION_GRAPHICS_UPDATE => update_interaction(ws, id, request),
        METHOD_INTERACTION_GRAPHICS_CLEAR => clear_interaction(ws, id),
        METHOD_CLIENT_GRAPHICS_DELETE => delete_group(ws, id, request),
        METHOD_CLIENT_GRAPHICS_SET_LEGEND | METHOD_CLIENT_GRAPHICS_DELETE_LEGEND => {
            change_legend(ws, id, method, request)
        }
        METHOD_CLIENT_GRAPHICS_SET_VISIBLE | METHOD_CLIENT_GRAPHICS_UPDATE_SCALARS => {
            change_group(ws, id, method, request)
        }
        _ => change_node(ws, id, method, request),
    }
}

fn clear_interaction(ws: &mut WorkspaceState, id: DocumentId) -> Result<Result<(), String>, Error> {
    ws.client_graphics.clear_interaction(id);
    Ok(Ok(()))
}

fn delete_group(
    ws: &mut WorkspaceState,
    id: DocumentId,
    request: &[u8],
) -> Result<Result<(), String>, Error> {
    let args: DeleteClientGraphicsArgs = decode(METHOD_CLIENT_GRAPHICS_DELETE, request)?;
    ws.client_graphics.delete_group(id, &args.client_id);
    Ok(Ok(()))
}

fn change_legend(
    ws: &mut WorkspaceState,
    id: DocumentId,
    method: &str,
    request: &[u8],
) -> Result<Result<(), String>, Error> {
    let store = &mut ws.client_graphics;
    if method == METHOD_CLIENT_GRAPHICS_SET_LEGEND {
        let args: SetViewportLegendArgs = decode(method, request)?;
        return Ok(store.set_legend(id, args.legend));
    }
    let args: DeleteViewportLegendArgs = decode(method, request)?;
    Ok(store.delete_legend(id, &args.id))
}

fn set_group(ws: &mut WorkspaceState, id: DocumentId, request: &[u8]) -> Reply {
    let method = METHOD_CLIENT_GRAPHICS_SET;
    let named = |cause: String| Error(format!("{method}: {cause}"));
    let args: SetClientGraphicsArgs = decode(method, request)?;
    let group = GraphicsGroup {
        lane: args.lane,
        visible: args.visible.as_deref().copied().unwrap_or(true),
        nodes: args.nodes.unwrap_or_default(),
    };
    ws.check_graphics(id, &group.nodes).map_err(named)?;
    let (node_count, primitive_count) = (group.node_count(), group.primitive_count());
    let stored = ws.client_graphics.set_group(id, &args.client_id, group);
    stored.map_err(named)?;
    encode_wire_reply(&SetClientGraphicsResult {
        client_id: args.client_id,
        node_count,
        primitive_count,
    })
}

fn update_interaction(
    ws: &mut WorkspaceState,
    id: DocumentId,
    request: &[u8],
) -> Result<Result<(), String>, Error> {
    let args: UpdateInteractionGraphicsArgs = decode(METHOD_INTERACTION_GRAPHICS_UPDATE, request)?;
    let nodes = args.nodes.unwrap_or_default();
    let known = ws.check_graphics(id, &nodes);
    Ok(known.and_then(|()| ws.client_graphics.set_interaction(id, &args.lane, nodes)))
}

fn change_group(
    ws: &mut WorkspaceState,
    id: DocumentId,
    method: &str,
    request: &[u8],
) -> Result<Result<(), String>, Error> {
    if method == METHOD_CLIENT_GRAPHICS_UPDATE_SCALARS {
        let args: UpdateClientGraphicsScalarsArgs = decode(method, request)?;
        return Ok(ws.client_graphics.update_scalars(id, args));
    }
    let args: SetClientGraphicsVisibleArgs = decode(method, request)?;
    Ok(ws
        .client_graphics
        .change_group(id, &args.client_id, |group| {
            group.visible = args.visible;
            Ok(())
        }))
}

fn change_node(
    ws: &mut WorkspaceState,
    id: DocumentId,
    method: &str,
    request: &[u8],
) -> Result<Result<(), String>, Error> {
    let store = &mut ws.client_graphics;
    if method == METHOD_GRAPHICS_NODE_SET_TRANSFORM {
        let args: SetNodeTransformArgs = decode(method, request)?;
        return Ok(store.move_node(
            id,
            [&args.client_id, &args.node_id],
            args.transform.unwrap_or_default(),
        ));
    }
    change_node_flag(store, id, method, request)
}

fn change_node_flag(
    store: &mut crate::client_graphics::ClientGraphicsStore,
    id: DocumentId,
    method: &str,
    request: &[u8],
) -> Result<Result<(), String>, Error> {
    if method == METHOD_GRAPHICS_NODE_SET_VISIBLE {
        let a: SetNodeVisibleArgs = decode(method, request)?;
        return Ok(store.change_node(id, [&a.client_id, &a.node_id], |n| {
            n.visible = Some(Box::new(a.visible));
            Ok(())
        }));
    }
    set_node_selectable(store, id, method, request)
}

fn set_node_selectable(
    store: &mut crate::client_graphics::ClientGraphicsStore,
    id: DocumentId,
    method: &str,
    request: &[u8],
) -> Result<Result<(), String>, Error> {
    let a: SetNodeSelectableArgs = decode(method, request)?;
    Ok(store.change_node(id, [&a.client_id, &a.node_id], |n| {
        n.selectable = a.selectable;
        Ok(())
    }))
}

fn register_mapper(ws: &mut WorkspaceState, request: &[u8]) -> Reply {
    let method = METHOD_CLIENT_GRAPHICS_REGISTER_MAPPER;
    let args: RegisterColorMapperArgs = decode(method, request)?;
    ws.client_graphics
        .set_mapper(&args.name, args.mapper)
        .map_err(|cause| Error(format!("{method}: {cause}")))?;
    ok_reply()
}

fn list_mappers(ws: &WorkspaceState) -> Reply {
    let mappers = ws.client_graphics.mappers().iter();
    let mappers = mappers.map(|(name, mapper)| ColorMapperInfo {
        name: name.clone(),
        stop_count: i64::try_from(mapper.values.as_ref().map_or(0, Vec::len)).unwrap_or(i64::MAX),
    });
    encode_wire_reply(&ColorMappersResult {
        mappers: Some(mappers.collect()),
    })
}
