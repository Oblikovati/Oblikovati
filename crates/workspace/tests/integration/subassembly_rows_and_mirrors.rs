// SPDX-License-Identifier: GPL-2.0-only
//! The rows of a subassembly are below its own row, and `mirrorIntoPart` makes a new part with the
//! opposite hand (#4428).

use crate::{
    host_caller::{call, call_err},
    mass_rollup_host::{IDENTITY, at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

fn on_host(check: impl FnOnce(&dyn Caller)) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    check(&WorkspaceHost::new(&mut ws, &mut guids, "test"));
}

fn occurrences(host: &dyn Caller) -> Vec<Value> {
    let listed = call(host, METHOD_ASSEMBLY_OCCURRENCES, json!({}));
    listed["occurrences"].as_array().unwrap().clone()
}

fn documents(host: &dyn Caller) -> usize {
    let listed = call(host, METHOD_DOCUMENTS_LIST, json!({}));
    listed["documents"].as_array().unwrap().len()
}

#[test]
fn a_subassembly_has_its_components_below_its_row() {
    on_host(|host| {
        let part = create_block_part(host, "Block", None);
        let inner = create_document(host, "assembly", "Inner");
        place(host, part, "Block:1", at_x(1.0));
        let middle = create_document(host, "assembly", "Middle");
        place(host, inner, "Inner:1", IDENTITY);
        create_document(host, "assembly", "Top");
        place(host, middle, "Middle:1", IDENTITY);
        place(host, part, "Block:7", IDENTITY);

        let rows = occurrences(host);
        assert_eq!(rows.len(), 2, "{rows:?}");
        assert!(rows[1].get("children").is_none(), "a part has no rows");
        let below = &rows[0]["children"][0];
        assert_eq!(below["name"], "Inner:1");
        assert_eq!(below["children"][0]["name"], "Block:1");
        assert_eq!(below["children"][0]["transform"][3], 1.0);
    });
}

/// A saved part and an assembly that has it at x = 5.
fn saved_block_in_assembly(host: &dyn Caller) -> u64 {
    let part = create_block_part(host, "Block", None);
    let path = json!({"document": part, "newFullDocumentName": "/parts/block.opd"});
    call(host, METHOD_DOCUMENTS_SAVE_AS, path);
    create_document(host, "assembly", "Top");
    place(host, part, "Block:1", at_x(5.0))
}

fn mirror_x(sources: &[u64]) -> Value {
    json!({"sources": sources, "origin": [0, 0, 0], "normal": [1, 0, 0]})
}

#[test]
fn a_mirror_into_a_part_makes_one_new_part_with_the_opposite_hand() {
    on_host(|host| {
        let block = saved_block_in_assembly(host);
        let before = documents(host);
        let request = mirror_x(&[block]);
        let made = call(host, METHOD_ASSEMBLY_MIRROR_INTO_PART, request);
        assert_eq!(documents(host), before + 1);
        let mirrored = &made["created"][0];
        // The part is the mirror image, thus its placement has no reflection.
        let cells = [0, 3, 5, 10].map(|cell| mirrored["transform"][cell].as_f64().unwrap());
        assert_eq!(cells, [1.0, -5.0, 1.0, 1.0], "{mirrored}");
        assert_eq!(mirrored["name"], "Block_MIR:1");

        // The block fills x = 5 to 7, thus its image fills x = -7 to -5.
        let probe = create_block_part(host, "Probe", None);
        activate(host, "Top");
        place(host, probe, "Probe:1", at_x(-7.0));
        let found = call(host, METHOD_INTERFERENCE_ANALYZE, json!({}));
        let volume = found["totalVolume"].as_f64().unwrap();
        assert!((volume - 8.0).abs() < 1e-6, "{found}");
    });
}

fn activate(host: &dyn Caller, name: &str) {
    let listed = call(host, METHOD_DOCUMENTS_LIST, json!({}));
    let mut rows = listed["documents"].as_array().unwrap().iter();
    let row = rows.find(|row| row["name"] == name);
    let id = row.unwrap_or_else(|| panic!("{name} in {listed}"))["id"].clone();
    call(host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": id}));
}

#[test]
fn two_mirrored_occurrences_of_one_part_share_the_new_part() {
    on_host(|host| {
        let first = saved_block_in_assembly(host);
        let again = json!({"source": first, "name": "Block:2", "transform": at_x(9.0)});
        let second = call(host, METHOD_ASSEMBLY_PLACE_BY_DEFINITION, again);
        let second = second["occurrence"]["id"].as_u64().unwrap();
        let before = documents(host);
        let request = mirror_x(&[first, second]);
        let made = call(host, METHOD_ASSEMBLY_MIRROR_INTO_PART, request);
        assert_eq!(made["created"].as_array().unwrap().len(), 2);
        assert_eq!(documents(host), before + 1);
    });
}

#[test]
fn a_refused_mirror_leaves_no_document_and_no_component() {
    on_host(|host| {
        let saved = saved_block_in_assembly(host);
        let loose = create_block_part(host, "Loose", None);
        activate(host, "Top");
        let unsaved = place(host, loose, "Loose:1", IDENTITY);
        let state = (documents(host), occurrences(host));
        let flat = json!({"sources": [saved], "origin": [0, 0, 0], "normal": [0, 0, 0]});
        for (request, cause) in [
            (mirror_x(&[saved, unsaved]), "has no file"),
            (mirror_x(&[]), "one or more occurrences"),
            (mirror_x(&[99]), "occurrence 99"),
            (flat, "non-zero direction vector"),
        ] {
            let refused = call_err(host, METHOD_ASSEMBLY_MIRROR_INTO_PART, request);
            assert!(refused.contains(cause), "{refused}");
            assert_eq!((documents(host), occurrences(host)), state, "{refused}");
        }
    });
}
