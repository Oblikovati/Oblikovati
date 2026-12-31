// SPDX-License-Identifier: GPL-2.0-only
//! The work planes that belong to an assembly itself (#4428, #4433).

use crate::{
    host_caller::{call, call_err},
    mass_rollup_host::{IDENTITY, at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_command_core::{OriginItem, SelectorKind};
use oblikovati_foundation::{DocumentId, GuidSource};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};
use std::path::Path;

type Files = MemoryDocumentFiles;

fn hosted<T>(ws: &mut Workspace<Files>, work: impl FnOnce(&dyn Caller) -> T) -> T {
    let mut guids = SeqGuids::default();
    work(&WorkspaceHost::new(ws, &mut guids, "test"))
}

/// A plane at `offset` from YZ, in an assembly with blocks of 2 cm at x = 0 and x = 7.
fn with_plane(offset: &str) -> (Workspace<Files>, String) {
    let mut ws = Workspace::new(Files::default());
    let args = json!({"kind": "plane-offset", "refs": ["origin/plane/yz"], "offset": offset});
    let made = hosted(&mut ws, |host| {
        let part = create_block_part(host, "Block", None);
        create_document(host, "assembly", "Top");
        place(host, part, "Block:1", IDENTITY);
        place(host, part, "Block:2", at_x(7.0));
        call(host, METHOD_WORK_PLANES_CREATE, args)
    });
    let plane = made["ref"].as_str().expect("a reference").to_owned();
    (ws, plane)
}

fn planes(ws: &mut Workspace<Files>) -> Vec<Value> {
    let listed = hosted(ws, |host| call(host, METHOD_WORK_PLANES_LIST, json!({})));
    let planes = listed["planes"].as_array().expect("planes").clone();
    let is_own = |plane: &Value| plane["isOrigin"] == json!(false);
    planes.into_iter().filter(is_own).collect()
}

/// The X position of the second block, which a relationship can move.
fn block_x(ws: &mut Workspace<Files>) -> f64 {
    let listed = hosted(ws, |host| {
        call(host, METHOD_ASSEMBLY_OCCURRENCES, json!({}))
    });
    let cells = &listed["occurrences"][1]["transform"];
    let cells = cells.get("cells").unwrap_or(cells);
    cells[3].as_f64().expect("a position")
}

/// The YZ plane of the second block in the work plane.
fn hold_block(ws: &mut Workspace<Files>, plane: &str) -> Value {
    let args = json!({
        "a": {"occurrence": 0, "entity": plane},
        "b": {"occurrence": 2, "entity": "YZ Plane"}, "offset": 0,
    });
    hosted(ws, |host| {
        call(host, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, args)
    })
}

#[test]
fn a_component_is_held_on_a_work_plane_and_follows_it() {
    let (mut ws, plane) = with_plane("45 mm");
    hold_block(&mut ws, &plane);
    assert!((block_x(&mut ws) - 4.5).abs() < 1e-9);
    let index = planes(&mut ws)[0]["index"].clone();
    let moved = json!({"index": index, "scalars": [{"index": 0, "value": "55 mm"}]});
    hosted(&mut ws, |host| {
        call(host, METHOD_WORK_PLANES_REDEFINE, moved)
    });
    assert!((block_x(&mut ws) - 5.5).abs() < 1e-9);
    hosted(&mut ws, |host| {
        call(host, METHOD_TRANSACTION_UNDO, json!({}))
    });
    assert!(
        (block_x(&mut ws) - 4.5).abs() < 1e-9,
        "one undo step takes the plane and the component back"
    );
}

#[test]
fn a_relationship_without_its_plane_tells_the_reason() {
    let (mut ws, plane) = with_plane("45 mm");
    hold_block(&mut ws, &plane);
    hosted(&mut ws, |host| {
        call(host, METHOD_WORK_FEATURES_DELETE, json!({"ref": plane}))
    });
    assert!(planes(&mut ws).is_empty());
    let listed = hosted(&mut ws, |host| {
        call(host, METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}))
    });
    let health = listed["constraints"][0]["health"].as_str().unwrap_or("");
    assert!(!matches!(health, "" | "ok" | "healthy"), "{listed}");
}

/// Save the assembly, close it, and open the file. The documents have `used` identities.
fn reopen(ws: &mut Workspace<Files>, used: u8) {
    let path = format!("/work/top{used}.oad");
    let id = ws.active_document_id().unwrap().raw();
    let id = DocumentId::new(id).unwrap();
    let mut fresh = SeqGuids::default();
    for _ in 0..used {
        fresh.generate().expect("an identity that a document has");
    }
    ws.save_document_as(id, Path::new(&path), "test", &mut fresh)
        .expect("saved");
    ws.close_document(id, true).expect("closed");
    let open = json!({"fullDocumentName": path});
    hosted(ws, |host| call(host, METHOD_DOCUMENTS_OPEN, open));
}

/// The origin items of the assembly in front that keep a constant size.
fn fixed_items(ws: &Workspace<Files>) -> Vec<OriginItem> {
    let own = ws.active_document().and_then(|it| it.as_assembly());
    let own = own.expect("an assembly").document();
    own.origin_fixed_sizes().iter().copied().collect()
}

/// Only the window had the setting of an assembly before, thus a file and Undo did not (#4432).
#[test]
fn a_file_and_undo_keep_the_size_of_the_origin_items() {
    let (mut ws, _) = with_plane("45 mm");
    reopen(&mut ws, 8);
    assert!(fixed_items(&ws).is_empty(), "a file without the setting");
    let items = [OriginItem::XyPlane, OriginItem::XAxis];
    for item in items {
        ws.set_origin_auto_resize(item, false)
            .expect("a constant size");
    }
    let id = ws.active_document_id().unwrap();
    ws.undo(id).expect("undo");
    assert_eq!(fixed_items(&ws), items[..1]);
    ws.redo(id).expect("redo");
    assert_eq!(fixed_items(&ws), items);
    reopen(&mut ws, 16);
    assert_eq!(fixed_items(&ws), items);
    assert_eq!(planes(&mut ws).len(), 1, "the work plane stays");
}

#[test]
fn a_file_keeps_the_work_planes() {
    let (mut ws, plane) = with_plane("45 mm");
    hold_block(&mut ws, &plane);
    reopen(&mut ws, 8);
    let rows = planes(&mut ws);
    assert_eq!(rows[0]["ref"], json!(plane));
    assert_eq!(rows[0]["origin"], json!([4.5, 0.0, 0.0]));
}

#[test]
fn a_work_plane_takes_a_sketch_and_is_drawn() {
    let (mut ws, plane) = with_plane("45 mm");
    let [origin, normal] = ws.item_plane(&plane).expect("a plane");
    assert_eq!((origin[0], normal), (4.5, [1.0, 0.0, 0.0]));
    let shown = ws.shown_datums().expect("work features");
    assert_eq!(shown.len(), 1);
    assert_eq!((shown[0].0.as_str(), shown[0].1.len()), (plane.as_str(), 4));
    let row = plane.replace("plane/", "feature:");
    let item = ws.row_item(SelectorKind::WorkPlane, &row);
    assert_eq!(item.expect("the plane of the row"), plane);
    let made = hosted(&mut ws, |host| {
        call(host, METHOD_SKETCH_CREATE, json!({"plane": plane}))
    });
    assert_eq!(made["sketchIndex"], json!(0));
}

#[test]
fn the_origin_of_an_assembly_has_no_visibility() {
    let (mut ws, _) = with_plane("45 mm");
    let args = json!({"ref": "origin/plane/xy", "visible": true});
    let refused = hosted(&mut ws, |host| {
        call_err(host, METHOD_WORK_FEATURES_SET_VISIBLE, args)
    });
    assert!(refused.to_string().contains("origin/plane/xy"), "{refused}");
}

#[test]
fn a_selected_origin_plane_of_an_assembly_has_a_border() {
    let (mut ws, _) = with_plane("45 mm");
    let border = ws.item_outline("origin/plane/yz").expect("a border");
    assert_eq!(border.len(), 4);
    assert!(border.iter().flatten().all(|at| at[0] == 0.0), "{border:?}");
}
