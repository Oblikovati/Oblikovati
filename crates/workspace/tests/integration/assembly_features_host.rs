// SPDX-License-Identifier: GPL-2.0-only
//! The host shows, weighs, and compares the components as the assembly features leave them (#4428).

use crate::{
    host_caller::call,
    mass_rollup_host::{IDENTITY, at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::{Value, json};

/// Blocks of 2 cm at x = 0 and x = 1, thus they have 4 cm³ in common.
fn on_two_blocks(check: impl FnOnce(&dyn Caller, u64, [u64; 2])) {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let part = create_block_part(&host, "Block", None);
    create_document(&host, "assembly", "Top");
    let first = place(&host, part, "Block:1", IDENTITY);
    let second = place(&host, part, "Block:2", at_x(1.0));
    check(&host, part, [first, second]);
}

/// Remove the half of the first block that the second one covers.
fn cut_first(host: &dyn Caller, first: u64) -> Value {
    let tool = json!({"toolMin": [1, 0, 0], "toolMax": [2, 2, 2], "operation": "cut"});
    let added = call(host, METHOD_ASSEMBLY_FEATURES_ADD, tool);
    let id = added["feature"]["id"].clone();
    let only = json!({"id": id, "participants": [first]});
    call(host, METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS, only)["feature"].clone()
}

fn volume_mm3(host: &dyn Caller) -> f64 {
    let request = json!({"includeAssembly": true});
    let mass = call(host, METHOD_ANALYSIS_MASS_PROPERTIES, request);
    mass["volumeMm3"].as_f64().unwrap()
}

#[test]
fn a_cut_changes_the_mass_and_the_interference_but_not_the_part() {
    on_two_blocks(|host, part, [first, _]| {
        assert!((volume_mm3(host) - 16_000.0).abs() < 1e-6);
        let feature = cut_first(host, first);
        assert!(feature.get("health").is_none(), "{feature}");
        assert!((volume_mm3(host) - 12_000.0).abs() < 1e-6);
        let found = call(host, METHOD_INTERFERENCE_ANALYZE, json!({}));
        assert_eq!(found, json!({"results": []}));
        call(host, METHOD_DOCUMENTS_ACTIVATE, json!({"id": part}));
        let own = call(host, METHOD_MODEL_PHYSICAL_PROPERTIES, json!({}));
        assert!(
            (own["volume"].as_f64().unwrap() - 8.0).abs() < 1e-9,
            "{own}"
        );
    });
}

#[test]
fn a_cut_in_a_subassembly_counts_in_the_assembly_above_it() {
    on_two_blocks(|host, _, [first, _]| {
        cut_first(host, first);
        let documents = call(host, METHOD_DOCUMENTS_LIST, json!({}));
        let sub = documents["documents"][1]["id"].as_u64().unwrap();
        create_document(host, "assembly", "Above");
        place(host, sub, "Top:1", at_x(30.0));
        assert!((volume_mm3(host) - 12_000.0).abs() < 1e-6);
    });
}

#[test]
fn a_feature_that_changes_nothing_says_why_in_each_reply() {
    on_two_blocks(|host, _, [first, _]| {
        let edges = json!([{"occurrence": first, "edge": "e"}]);
        let fillet = json!({"edges": edges, "radius": 0.1});
        let added = call(host, METHOD_ASSEMBLY_FEATURES_ADD_FILLET, fillet);
        let listed = call(host, METHOD_ASSEMBLY_FEATURES_LIST, json!({}));
        for feature in [&added["feature"], &listed["features"][0]] {
            let health = feature["health"].as_str().unwrap();
            assert!(health.contains("edge or face reference \"e\""), "{feature}");
        }
        let off = json!({"ids": [1], "suppressed": true});
        let listed = call(host, METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED, off);
        assert!(listed["features"][0].get("health").is_none(), "{listed}");
    });
}
