// SPDX-License-Identifier: GPL-2.0-only
//! A saved assembly opens with its components, and they get no window of their own (#4433).

use crate::{
    host_caller::call,
    mass_rollup_host::{IDENTITY, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_assembly::identity_transform;
use oblikovati_foundation::DocumentId;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

struct Bench {
    ws: Workspace<MemoryDocumentFiles>,
    guids: SeqGuids,
}

impl Bench {
    /// Top has Sub, and Sub has Block. All three are saved and closed.
    fn closed() -> Self {
        let mut bench = Self {
            ws: Workspace::new(MemoryDocumentFiles::default()),
            guids: SeqGuids::default(),
        };
        let host = WorkspaceHost::new(&mut bench.ws, &mut bench.guids, "test");
        let part = create_block_part(&host, "Block", None);
        save(&host, part, "/work/Block.opd");
        let sub = create_document(&host, "assembly", "Sub");
        let _ = place(&host, part, "Block:1", IDENTITY);
        save(&host, sub, "/work/Sub.oad");
        let top = create_document(&host, "assembly", "Top");
        let _ = place(&host, sub, "Sub:1", IDENTITY);
        save(&host, top, "/work/Top.oad");
        call(&host, METHOD_DOCUMENTS_CLOSE_ALL, json!({"force": true}));
        bench
    }

    fn call(&mut self, method: &str, arguments: Value) -> Value {
        let host = WorkspaceHost::new(&mut self.ws, &mut self.guids, "test");
        call(&host, method, arguments)
    }

    fn open(&mut self, path: &str) -> u64 {
        let opened = self.call(METHOD_DOCUMENTS_OPEN, json!({"fullDocumentName": path}));
        opened["id"].as_u64().unwrap()
    }

    /// The name and the window of each document in memory, in the order of the names.
    fn documents(&mut self) -> Vec<(String, bool)> {
        let listed = self.call(METHOD_DOCUMENTS_LIST, json!({}));
        let rows = listed["documents"].as_array().unwrap().iter();
        let row = |it: &Value| {
            let name = it["name"].as_str().unwrap().to_owned();
            (name, it["visible"].as_bool().unwrap())
        };
        let mut rows: Vec<_> = rows.map(row).collect();
        rows.sort();
        rows
    }
}

fn save(host: &WorkspaceHost<'_, MemoryDocumentFiles>, document: u64, path: &str) {
    let args = json!({"document": document, "newFullDocumentName": path});
    call(host, METHOD_DOCUMENTS_SAVE_AS, args);
}

fn rows(expected: [(&str, bool); 3]) -> Vec<(String, bool)> {
    expected
        .map(|(name, shown)| (name.to_owned(), shown))
        .to_vec()
}

#[test]
fn a_saved_assembly_opens_with_the_geometry_of_all_levels() {
    let mut bench = Bench::closed();
    let top = bench.open("/work/Top.oad");
    let expected = rows([("Block", false), ("Sub", false), ("Top", true)]);
    assert_eq!(bench.documents(), expected);
    assert_eq!(bench.ws.active_document_id().unwrap().raw(), top);
    let evaluated = bench.ws.evaluate_assembly(DocumentId::new(top).unwrap());
    let evaluated = evaluated.unwrap();
    assert_eq!(evaluated.occurrences().len(), 1);
    assert_eq!(evaluated.occurrences()[0].bodies.len(), 1);
}

#[test]
fn the_components_close_with_the_last_assembly_that_uses_them() {
    let mut bench = Bench::closed();
    let top = bench.open("/work/Top.oad");
    bench.call(METHOD_DOCUMENTS_CLOSE, json!({"id": top}));
    assert!(bench.documents().is_empty(), "{:?}", bench.documents());
}

#[test]
fn a_component_that_the_user_opens_gets_its_window_and_stays_open() {
    let mut bench = Bench::closed();
    let top = bench.open("/work/Top.oad");
    let block = bench.open("/work/Block.opd");
    let expected = rows([("Block", true), ("Sub", false), ("Top", true)]);
    assert_eq!(
        bench.documents(),
        expected,
        "the file was read a second time"
    );
    bench.call(METHOD_DOCUMENTS_CLOSE, json!({"id": top}));
    assert_eq!(bench.documents(), [("Block".to_owned(), true)]);
    assert_eq!(bench.ws.active_document_id().unwrap().raw(), block);
}

#[test]
fn a_changed_component_gets_a_window_before_its_changes_are_lost() {
    let mut bench = Bench::closed();
    let top = bench.open("/work/Sub.oad");
    let listed = bench.call(METHOD_DOCUMENTS_LIST, json!({}));
    let listed = listed["documents"].as_array().unwrap().iter();
    let block = listed.map(|it| &it["id"]).find(|id| **id != json!(top));
    let block = DocumentId::new(block.unwrap().as_u64().unwrap()).unwrap();
    let front = DocumentId::new(top).unwrap();
    let changed = bench.ws.edit_part(block, "Rename", |part| {
        part.set_body_name("body", "Changed");
        Ok(())
    });
    changed.unwrap();
    assert_eq!(bench.ws.active_document_id(), Some(front));
    bench.call(METHOD_DOCUMENTS_CLOSE, json!({"id": top, "force": true}));
    assert_eq!(bench.ws.active_document_id(), Some(block));
    assert!(!bench.ws.is_background_document(block));
}

/// The missing file stopped the evaluation of the whole assembly before (#4428).
#[test]
fn a_missing_file_leaves_the_other_components_in_the_picture() {
    let mut bench = Bench::closed();
    let part = bench.open("/work/Block.opd");
    bench.open("/work/Top.oad");
    let host = WorkspaceHost::new(&mut bench.ws, &mut bench.guids, "test");
    let _ = place(&host, part, "Block:1", IDENTITY);
    let top = bench.ws.active_document_id().unwrap();
    let placed = bench.ws.edit_assembly(top, "Lose", |doc| {
        doc.place_occurrence("Gone:1", "/work/Gone.opd", identity_transform())
            .map(drop)
    });
    placed.unwrap();
    let evaluated = bench.ws.evaluate_assembly(top).unwrap();
    assert_eq!(evaluated.occurrences().len(), 2);
    let expected = ["", "", "Unresolved: Gone:1 (/work/Gone.opd)"];
    assert_eq!(bench.ws.component_problems(), expected);
}
