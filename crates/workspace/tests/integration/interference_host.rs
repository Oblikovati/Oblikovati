// SPDX-License-Identifier: GPL-2.0-only
//! `interference.analyze` gives the exact common volume of the placed solid bodies.

use crate::{
    host_caller::{call, call_err},
    mass_rollup_host::{IDENTITY, at_x, create_block_part, create_document, place},
    seq_guids::SeqGuids,
};
use oblikovati_api::wire::*;
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;

#[test]
fn interference_measures_bodies_and_nested_parts_and_skips_contact() {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.171.0");
    let part = create_block_part(&host, "Block", None);
    let sub = create_document(&host, "assembly", "Sub");
    place(&host, part, "Block:1", at_x(1.0));
    create_document(&host, "assembly", "Top");
    let first = place(&host, part, "Block:1", IDENTITY);
    // The nested block is at x = 0.5 + 1, thus it has 0.5 x 2 x 2 cm in common with the first.
    let nested = place(&host, sub, "Sub:1", at_x(0.5));
    let touching = place(&host, part, "Block:2", at_x(-2.0));

    let found = call(&host, METHOD_INTERFERENCE_ANALYZE, json!({}));
    let results = found["results"].as_array().unwrap();
    assert_eq!(results.len(), 1, "{found}");
    assert_eq!(results[0]["occurrenceA"], first);
    assert_eq!(results[0]["occurrenceB"], nested);
    let volume = found["totalVolume"].as_f64().unwrap();
    assert!((volume - 2.0).abs() < 1e-9, "{found}");
    let typed: InterferenceResultsResult = serde_json::from_value(found.clone()).unwrap();
    let center = &typed.results.unwrap()[0].center;
    assert!((center.x - 1.75).abs() < 1e-9, "{found}");

    let only = json!({"occurrences": [first, touching]});
    let none = call(&host, METHOD_INTERFERENCE_ANALYZE, only);
    assert_eq!(none, json!({"results": []}), "{none}");
    let unknown = json!({"occurrences": [999]});
    let error = call_err(&host, METHOD_INTERFERENCE_ANALYZE, unknown);
    assert!(error.contains("999"), "{error}");
}
