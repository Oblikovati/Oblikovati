// SPDX-License-Identifier: GPL-2.0-only
//! Copy Components and Mirror Components write new component files and place them (#4433).

use crate::{
    host_caller::{call, kept_path},
    mass_rollup_host::{at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_foundation::DocumentId;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;
use std::path::{Path, PathBuf};

struct Bench {
    ws: Workspace<MemoryDocumentFiles>,
    guids: SeqGuids,
    top: DocumentId,
    block: u64,
}

impl Bench {
    /// Top has a saved block at x = 5.
    fn new() -> Self {
        let mut ws = Workspace::new(MemoryDocumentFiles::default());
        let mut guids = SeqGuids::default();
        let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
        let part = create_block_part(&host, "Block", None);
        let path = json!({"document": part, "newFullDocumentName": "/parts/Block.opd"});
        let _ = call(&host, METHOD_DOCUMENTS_SAVE_AS, path);
        let top = create_document(&host, "assembly", "Top");
        let block = place(&host, part, "Block:1", at_x(5.0));
        let top = DocumentId::new(top).unwrap();
        Self {
            ws,
            guids,
            top,
            block,
        }
    }

    fn rows(&mut self) -> Vec<OccurrenceInfo> {
        let host = WorkspaceHost::new(&mut self.ws, &mut self.guids, "test");
        let listed = call(&host, METHOD_ASSEMBLY_OCCURRENCES, json!({}));
        let listed: OccurrencesResult = serde_json::from_value(listed).unwrap();
        listed.occurrences.unwrap()
    }

    fn copy_file(&mut self, name: &str) -> Result<PathBuf, String> {
        let path = PathBuf::from(format!("/parts/{name}.opd"));
        let source = self.ws.document_of_component(self.block).unwrap().unwrap();
        let made = self
            .ws
            .copy_document_file(source, (&path, name), "test", &mut self.guids);
        made.map(|()| path).map_err(|cause| cause.to_string())
    }
}

#[test]
fn a_copy_uses_its_own_file_at_the_new_place() {
    let mut bench = Bench::new();
    let file = bench.copy_file("Block_CPY").unwrap();
    let copies = [(bench.block, Some(file), "Block_CPY".to_owned())];
    let options = (true, false);
    let placed = bench
        .ws
        .place_component_copies(bench.top, &copies, [0.0, 2.0, 0.0], options);
    let placed = placed.unwrap();
    let rows = bench.rows();
    assert_eq!(
        (rows[1].id, rows[1].name.as_str()),
        (placed[0], "Block_CPY:1")
    );
    assert_eq!(
        [rows[1].transform.cells[3], rows[1].transform.cells[7]],
        [5.0, 2.0]
    );
    assert!(
        rows[0].grounded && !rows[1].grounded,
        "the first component is grounded"
    );
    let document = |id| bench.ws.document_of_component(id).unwrap().unwrap();
    let path = bench.ws.document(document(placed[0])).unwrap().path();
    assert_eq!(path, Some(Path::new(&kept_path("/parts/Block_CPY.opd"))));
    assert_ne!(document(placed[0]), document(bench.block));
    assert_eq!(bench.ws.active_document_id(), Some(bench.top));
}

#[test]
fn a_copy_never_replaces_a_file() {
    let mut bench = Bench::new();
    let refused = bench.copy_file("Block").unwrap_err();
    assert!(
        refused.contains("/parts/Block.opd: expected a new file name"),
        "{refused}"
    );
}

#[test]
fn a_mirror_uses_a_new_part_with_the_opposite_hand() {
    let mut bench = Bench::new();
    let file = PathBuf::from("/parts/Block_MIR.opd");
    let from = (bench.top, bench.block);
    let target = (file.as_path(), "Block_MIR");
    let made = bench
        .ws
        .mirror_component_file(from, target, "test", &mut bench.guids);
    made.unwrap();
    assert_eq!(bench.ws.active_document_id(), Some(bench.top));
    let copies = [
        (bench.block, Some(file), "Block_MIR".to_owned()),
        (bench.block, None, "Block".to_owned()),
    ];
    let plane = [[0.0; 3], [1.0, 0.0, 0.0]];
    let placed = bench
        .ws
        .place_component_mirrors(bench.top, &copies, plane, (true, false));
    assert_eq!(placed.unwrap().len(), 2);
    let rows = bench.rows();
    let names: Vec<&str> = rows.iter().map(|row| row.name.as_str()).collect();
    assert_eq!(names, ["Block:1", "Block_MIR:1", "Block:2"]);
    assert!(rows[1..].iter().all(|row| row.transform.cells[3] == -5.0));
}

#[test]
fn a_mirror_cannot_take_the_relationships_with_it() {
    let mut bench = Bench::new();
    let same = [(bench.block, None, "Block".to_owned())];
    let options = (false, true);
    let other = bench
        .ws
        .place_component_copies(bench.top, &same, [3.0, 0.0, 0.0], options);
    let other = other.unwrap()[0];
    let side = |occurrence: u64| json!({"occurrence": occurrence, "entity": "XY Plane"});
    let host = WorkspaceHost::new(&mut bench.ws, &mut bench.guids, "test");
    let flush = json!({"a": side(bench.block), "b": side(other), "offset": 0});
    let _ = call(&host, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, flush);
    let both = [bench.block, other].map(|id| (id, None, "Block".to_owned()));
    let plane = [[0.0; 3], [1.0, 0.0, 0.0]];
    let between = bench
        .ws
        .relationships_between(bench.top, &[bench.block, other]);
    assert_eq!(between.unwrap(), ["Flush:1"]);
    let refused = bench
        .ws
        .place_component_mirrors(bench.top, &both, plane, (true, false));
    let refused = refused.unwrap_err().to_string();
    assert!(
        refused.contains("Flush:1") && refused.contains("clear Mirror"),
        "{refused}"
    );
    let done = bench
        .ws
        .place_component_mirrors(bench.top, &both, plane, (false, false));
    assert_eq!(done.unwrap().len(), 2);
}

#[test]
fn a_new_assembly_keeps_only_the_copies() {
    let mut bench = Bench::new();
    let same = [(bench.block, None, "Block".to_owned())];
    let copies = bench
        .ws
        .place_component_copies(bench.top, &same, [0.0; 3], (true, false));
    bench
        .ws
        .keep_only_components(bench.top, &copies.unwrap())
        .unwrap();
    let names: Vec<String> = bench.rows().into_iter().map(|row| row.name).collect();
    assert_eq!(names, ["Block:2"]);
}
