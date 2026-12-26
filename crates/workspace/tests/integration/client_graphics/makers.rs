// SPDX-License-Identifier: GPL-2.0-only
//! What goes away with the client that made it.

use super::*;
use oblikovati_workspace::GraphicsOwners;

/// The delete methods reach only the active document; a client that is gone left more (#4389).
#[test]
fn the_graphics_of_a_gone_client_leave_all_documents() {
    let mut ws = part();
    let mut owners = GraphicsOwners::default();
    let mut show = |ws: &mut Files, owner: &'static str, method: &str, args: Value| {
        owners.note(owner, method, &args);
        send(ws, method, args);
    };
    let legend = json!({"legend": {"id": "s", "title": "S", "mapperName": COLORMAP_VIRIDIS,
        "min": 0, "max": 1}});
    let band = json!({"lane": "overlay", "nodes": [{"id": "b", "primitives": [triangle()]}]});
    let mut open = Vec::new();
    for name in ["First", "Second"] {
        let part = json!({"type": "part", "name": name});
        send(&mut ws, METHOD_DOCUMENTS_CREATE, part);
        open.push(ws.active_document_id().unwrap().raw());
        show(
            &mut ws,
            "gone",
            METHOD_CLIENT_GRAPHICS_SET,
            group(&triangle()),
        );
        show(
            &mut ws,
            "gone",
            METHOD_CLIENT_GRAPHICS_SET_LEGEND,
            legend.clone(),
        );
        show(
            &mut ws,
            "gone",
            METHOD_INTERACTION_GRAPHICS_UPDATE,
            band.clone(),
        );
        let other = json!({"clientId": "cam", "nodes": [{"primitives": [triangle()]}]});
        show(&mut ws, "gone", METHOD_CLIENT_GRAPHICS_SET, other.clone());
        show(&mut ws, "kept", METHOD_CLIENT_GRAPHICS_SET, other);
        assert_eq!(drawn(&mut ws).len(), 3);
    }
    let before = ws.client_graphics_revision();
    ws.forget_client_graphics(&owners.take(&["gone"]));
    assert!(ws.client_graphics_revision() > before);
    for id in open {
        send(&mut ws, METHOD_DOCUMENTS_ACTIVATE, json!({"id": id}));
        let left: Vec<String> = drawn(&mut ws).into_iter().map(|one| one.client).collect();
        assert_eq!(left, ["cam"], "{id}: a newer maker keeps its group");
        assert!(ws.shown_viewport_legends(&TestTheme).is_empty(), "{id}");
    }
}
