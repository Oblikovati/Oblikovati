// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests of `live_clipping`.
use super::*;
use crate::{MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn call(
    ws: &mut Workspace<MemoryDocumentFiles>,
    method: &str,
    args: &Value,
) -> Result<Value, String> {
    let request = args.to_string();
    let reply = try_dispatch(&mut ws.state, method, request.as_bytes()).unwrap();
    reply
        .map(|bytes| serde_json::from_slice(&bytes).unwrap())
        .map_err(|e| e.to_string())
}

#[test]
fn planes_round_trip_and_an_empty_list_clears_them() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let args = json!({
        "planes": [{"origin": [0, 0, 1], "normal": [0, 0, 2], "flipped": true}],
        "capVisible": true,
    });
    let set = call(&mut ws, METHOD_VIEW_SET_CLIPPING_PLANES, &args).unwrap();
    let get = call(&mut ws, METHOD_VIEW_GET_CLIPPING_PLANES, &json!({})).unwrap();
    assert_eq!(set, get);
    assert_eq!(get["planes"][0]["flipped"], true);
    assert_eq!(get["capVisible"], true);
    call(&mut ws, METHOD_VIEW_SET_CLIPPING_PLANES, &json!({})).unwrap();
    let (view, revision) = ws.live_clipping();
    assert_eq!((view.planes.is_none(), revision), (true, 2));
}

#[test]
fn invalid_requests_are_refused_and_keep_the_active_planes() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let good = json!({"origin": [0, 0, 0], "normal": [1, 0, 0]});
    let flat = json!({"origin": [0, 0, 0], "normal": [0, 0, 0]});
    call(
        &mut ws,
        METHOD_VIEW_SET_CLIPPING_PLANES,
        &json!({"planes": [good]}),
    )
    .unwrap();
    let seven = json!({"planes": vec![good.clone(); 7]});
    let error = call(&mut ws, METHOD_VIEW_SET_CLIPPING_PLANES, &seven).unwrap_err();
    assert!(error.contains("count 7"), "{error}");
    let error = call(
        &mut ws,
        METHOD_VIEW_SET_CLIPPING_PLANES,
        &json!({"planes": [good, flat]}),
    );
    assert!(error.unwrap_err().contains("planes[1]"));
    assert_eq!(ws.live_clipping().1, 1);
}

#[test]
fn host_lists_both_methods() {
    let methods = WorkspaceHost::<MemoryDocumentFiles>::supported_methods();
    assert!(
        METHODS
            .iter()
            .all(|m| methods.iter().any(|known| known == m))
    );
}
