// SPDX-License-Identifier: GPL-2.0-only
//! The bill of materials reads the properties and the levels of the open components (#4433).

use crate::{
    host_caller::call,
    mass_rollup_host::{IDENTITY, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_command_core::{BillChange, BillView};
use oblikovati_foundation::DocumentId;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

struct Bench {
    ws: Workspace<MemoryDocumentFiles>,
    guids: SeqGuids,
    part: u64,
    top: DocumentId,
}

impl Bench {
    /// Top has a block and Sub, and Sub has two blocks.
    fn new() -> Self {
        let mut ws = Workspace::new(MemoryDocumentFiles::default());
        let mut guids = SeqGuids::default();
        let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
        let part = create_block_part(&host, "Block", None);
        let sub = create_document(&host, "assembly", "Sub");
        for name in ["Block:1", "Block:2"] {
            let _ = place(&host, part, name, IDENTITY);
        }
        let top = create_document(&host, "assembly", "Top");
        let _ = place(&host, part, "Block:1", IDENTITY);
        let _ = place(&host, sub, "Sub:1", IDENTITY);
        let top = DocumentId::new(top).unwrap();
        let mut bench = Self {
            ws,
            guids,
            part,
            top,
        };
        bench.set("Design Tracking Properties", "Part Number", "B-100");
        bench.set("Design Tracking Properties", "Revision Number", "C");
        bench.set("User Defined Properties", "Coat", "Zinc");
        bench
    }

    fn call(&mut self, method: &str, arguments: Value) -> Value {
        let host = WorkspaceHost::new(&mut self.ws, &mut self.guids, "test");
        call(&host, method, arguments)
    }

    fn set(&mut self, set: &str, name: &str, value: &str) {
        let value = json!({"type": "string", "value": value, "unit": ""});
        let args = json!({"document": self.part, "set": set, "name": name, "value": value});
        let _ = self.call(METHOD_DOCUMENTS_SET_PROPERTY, args);
    }

    fn enable(&mut self, view: BillView, all_levels: bool) {
        let table = self.ws.bill_table(self.top, view).unwrap();
        let mut settings = table.settings_of(view).clone();
        settings.enabled = true;
        settings.all_levels = all_levels;
        let change = BillChange::Settings(view, Box::new(settings));
        self.ws
            .change_bill(self.top, "Enable BOM View", &[change])
            .unwrap();
    }

    fn texts(&self, view: BillView, columns: [&str; 4]) -> Vec<[String; 4]> {
        let table = self.ws.bill_table(self.top, view).unwrap();
        let place = |name: &str| table.columns.iter().position(|it| it == name).unwrap();
        let places = columns.map(place);
        let rows = table.rows.iter();
        rows.map(|row| places.map(|place| row.cells[place].clone()))
            .collect()
    }
}

const COLUMNS: [&str; 4] = ["Item", "Part Number", "QTY", "REV"];

#[test]
fn the_wire_and_the_window_show_the_same_levels_and_properties() {
    let mut bench = Bench::new();
    bench.enable(BillView::Structured, true);
    let expected = [
        ["1", "B-100", "1", "C"],
        ["2", "Sub", "1", ""],
        ["2.1", "B-100", "2", "C"],
    ];
    assert_eq!(bench.texts(BillView::Structured, COLUMNS), expected);
    let wire = bench.call(METHOD_ASSEMBLY_BOM_VIEW, json!({"view": "structured"}));
    let nested = &wire["rows"][1]["children"][0];
    assert_eq!(
        (&nested["partNumber"], &nested["quantity"]),
        (&json!("B-100"), &json!(2))
    );
    assert_eq!(nested["properties"]["Coat"], "Zinc");
    let csv = json!({"view": "structured", "columns": ["Coat"]});
    let csv = bench.call(METHOD_ASSEMBLY_BOM_EXPORT, csv);
    let lines: Vec<_> = csv["csv"].as_str().unwrap().lines().collect();
    assert_eq!(lines[0], "Item,Part Number,Description,Qty,Structure,Coat");
    assert_eq!(lines[3], "2.1,B-100,,2,normal,Zinc");
}

#[test]
fn a_total_counts_the_parts_of_all_levels() {
    let mut bench = Bench::new();
    bench.enable(BillView::PartsOnly, false);
    let total = [["1", "B-100", "3", "C"]];
    assert_eq!(bench.texts(BillView::PartsOnly, COLUMNS), total);
    let wire = bench.call(METHOD_ASSEMBLY_BOM_VIEW, json!({"view": "partsOnly"}));
    assert_eq!(wire["rows"].as_array().unwrap().len(), 1);
    assert_eq!(wire["rows"][0]["quantity"], 3);
}

#[test]
fn a_change_is_one_undo_step_and_stays_in_the_saved_file() {
    let mut bench = Bench::new();
    let before = bench.ws.bill_revision(bench.top);
    bench.enable(BillView::PartsOnly, false);
    assert_ne!(bench.ws.bill_revision(bench.top), before);
    let is_enabled = |bench: &Bench, id| {
        let table = bench.ws.bill_table(id, BillView::PartsOnly).unwrap();
        table.settings_of(BillView::PartsOnly).enabled
    };
    bench.ws.undo(bench.top).unwrap();
    assert!(!is_enabled(&bench, bench.top));
    bench.ws.redo(bench.top).unwrap();
    for (document, path) in [
        (bench.part, "/work/Block.opd"),
        (bench.top.raw(), "/work/Top.oad"),
    ] {
        let args = json!({"document": document, "newFullDocumentName": path});
        let _ = bench.call(METHOD_DOCUMENTS_SAVE_AS, args);
    }
    let _ = bench.call(METHOD_DOCUMENTS_CLOSE_ALL, json!({"force": true}));
    let opened = json!({"fullDocumentName": "/work/Top.oad"});
    let opened = bench.call(METHOD_DOCUMENTS_OPEN, opened);
    let opened = DocumentId::new(opened["id"].as_u64().unwrap()).unwrap();
    assert!(is_enabled(&bench, opened));
}
