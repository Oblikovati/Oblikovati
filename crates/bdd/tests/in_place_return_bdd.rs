// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Tier-3 port of `#4298` Wave 2 `in_place_return.rs` (#4302):
//! nested assembly (`TopAssembly` -> `SubAssembly` -> `LeafPart`), in-place edit panel
//! activation, occurrence placement, and undo/redo transitions over the live desktop binary.
#![allow(unused_crate_dependencies)]
#![cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]

use oblikovati_api::{
    client::Client,
    json::EmptyObject,
    types::Matrix,
    wire::{
        ActivateDocumentArgs, CreateDocumentArgs, ExecuteCommandArgs, PlaceOccurrenceArgs,
        SaveDocumentAsArgs,
    },
};
use oblikovati_bdd::{AppProcess, LaunchMode, WireCaller};
use std::path::Path;
use tempfile::TempDir;

#[test]
fn black_box_nested_in_place_return_transitions_and_undo_redo() {
    let dir = TempDir::new().expect("tempdir for nested assembly docs");
    let proc = spawn_live_desktop();
    let client = proc.client();
    let (leaf_doc, sub_doc, top_doc) = build_nested_hierarchy(&client, dir.path());

    assert_active_doc(&client, top_doc);
    assert_eq!(occurrence_names(&client), vec!["SubAssembly:1"]);

    execute_command(&client, "Assembly.InPlaceEdit");
    activate_doc(&client, sub_doc);
    assert_eq!(occurrence_names(&client), vec!["LeafPart:1"]);

    activate_doc(&client, leaf_doc);
    assert_active_doc(&client, leaf_doc);

    // Return to parent (SubAssembly), then return to top (TopAssembly).
    activate_doc(&client, sub_doc);
    assert_active_doc(&client, sub_doc);
    activate_doc(&client, top_doc);
    assert_active_doc(&client, top_doc);

    verify_place_undo_redo(&client, leaf_doc);
}

fn spawn_live_desktop() -> AppProcess {
    let proc = AppProcess::spawn_with_env(
        LaunchMode::LiveWindowTcp,
        &[],
        &[
            ("OBLIKOVATI_DISABLE_AUTO_UPDATE", "1"),
            ("WAYLAND_DISPLAY", ""),
            ("WINIT_UNIX_BACKEND", "x11"),
        ],
    )
    .expect("spawn live oblikovati desktop window");
    #[cfg(target_os = "linux")]
    {
        let win = proc
            .wait_for_os_window(150)
            .expect("mapped live X11 window");
        assert!(win.bounds[2] >= 640 && win.bounds[3] >= 400);
    }
    proc
}

fn build_nested_hierarchy(client: &Client<&WireCaller>, dir: &Path) -> (u64, u64, u64) {
    let leaf_doc = create_and_save(client, dir, "part", "LeafPart");
    let sub_doc = create_and_save(client, dir, "assembly", "SubAssembly");
    let top_doc = create_and_save(client, dir, "assembly", "TopAssembly");

    activate_doc(client, sub_doc);
    place_at_origin(client, leaf_doc, "LeafPart:1");
    save_doc(client, sub_doc, dir, "SubAssembly.oad");

    activate_doc(client, top_doc);
    place_at_origin(client, sub_doc, "SubAssembly:1");
    save_doc(client, top_doc, dir, "TopAssembly.oad");
    (leaf_doc, sub_doc, top_doc)
}

fn create_and_save(client: &Client<&WireCaller>, dir: &Path, kind: &str, name: &str) -> u64 {
    let doc = client
        .documents()
        .create(&CreateDocumentArgs {
            type_: kind.into(),
            name: name.into(),
            ..Default::default()
        })
        .expect("documents.create")
        .id;
    let ext = if kind == "assembly" { "oad" } else { "opd" };
    save_doc(client, doc, dir, &format!("{name}.{ext}"));
    doc
}

fn save_doc(client: &Client<&WireCaller>, document: u64, dir: &Path, file: &str) {
    let path = dir.join(file).to_string_lossy().into_owned();
    client
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document,
            new_full_document_name: path,
        })
        .expect("documents.saveAs");
}

fn activate_doc(client: &Client<&WireCaller>, id: u64) {
    client
        .documents()
        .activate(&ActivateDocumentArgs { id })
        .expect("documents.activate");
}

fn assert_active_doc(client: &Client<&WireCaller>, expected: u64) {
    let docs = client
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(
        docs.iter().any(|d| d.id == expected && d.active),
        "expected doc {expected} active in {docs:?}"
    );
}

fn place_at_origin(client: &Client<&WireCaller>, document: u64, name: &str) {
    client
        .assembly()
        .place(&PlaceOccurrenceArgs {
            document,
            name: name.into(),
            transform: Matrix {
                cells: [
                    1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
                ],
            },
        })
        .expect("assembly.place");
}

fn occurrence_names(client: &Client<&WireCaller>) -> Vec<String> {
    client
        .assembly()
        .occurrences(&EmptyObject::default())
        .expect("assembly.occurrences")
        .occurrences
        .unwrap_or_default()
        .into_iter()
        .map(|o| o.name)
        .collect()
}

fn execute_command(client: &Client<&WireCaller>, id: &str) {
    client
        .commands()
        .execute(&ExecuteCommandArgs { id: id.into() })
        .unwrap_or_else(|e| panic!("commands.execute({id}) failed: {e}"));
}

fn verify_place_undo_redo(client: &Client<&WireCaller>, leaf_doc: u64) {
    let before = occurrence_names(client).len();
    place_at_origin(client, leaf_doc, "LeafPart:2");
    assert_eq!(occurrence_names(client).len(), before + 1);
    let _ = client.transactions().undo().expect("transactions.undo");
    assert_eq!(occurrence_names(client).len(), before);
    let _ = client.transactions().redo().expect("transactions.redo");
    assert_eq!(occurrence_names(client).len(), before + 1);
}
