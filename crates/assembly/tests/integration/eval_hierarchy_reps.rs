// SPDX-License-Identifier: GPL-2.0-only
//! Nested subassembly browser hierarchy and representation evaluation tests (#4428).

use crate::{build_box_part, translate_matrix};
use oblikovati_api::wire::{METHOD_ASSEMBLY_OCCURRENCES, OccurrencesResult};
use oblikovati_assembly::{
    AssemblyCommandSlice, AssemblyDocument, AssemblyEvaluationService, AssemblySources,
    ComponentSnapshotRegistry, identity_transform,
};
use oblikovati_foundation::DocumentId;
use std::sync::Arc;

#[test]
fn subassemblies_expose_nested_browser_rows_in_evaluation_and_occurrences_query() {
    let box_part = build_box_part(60, 2.0);
    let mut inner_doc = AssemblyDocument::new(DocumentId::new(61).unwrap(), "Inner");
    let _ = inner_doc
        .place_occurrence("Block:1", "box.opd", translate_matrix(1.0, 0.0, 0.0))
        .unwrap();
    let mut inner_reg = ComponentSnapshotRegistry::new();
    inner_reg.insert_part("box.opd", Arc::clone(&box_part));
    let mut eval = AssemblyEvaluationService::new();
    let eval_inner = eval.evaluate_full(&inner_doc, &inner_reg).unwrap();

    let mut middle_doc = AssemblyDocument::new(DocumentId::new(62).unwrap(), "Middle");
    let _ = middle_doc
        .place_occurrence("Inner:1", "inner.opd", identity_transform())
        .unwrap();
    let mut middle_reg = ComponentSnapshotRegistry::new();
    middle_reg.insert_assembly("inner.opd", Arc::clone(&eval_inner));
    let eval_middle = eval.evaluate_full(&middle_doc, &middle_reg).unwrap();

    let mut top_doc = AssemblyDocument::new(DocumentId::new(63).unwrap(), "Top");
    let _ = top_doc
        .place_occurrence("Middle:1", "middle.opd", identity_transform())
        .unwrap();
    let _ = top_doc
        .place_occurrence("Block:7", "box.opd", identity_transform())
        .unwrap();
    let mut top_reg = ComponentSnapshotRegistry::new();
    top_reg.insert_assembly("middle.opd", Arc::clone(&eval_middle));
    top_reg.insert_part("box.opd", Arc::clone(&box_part));

    let eval_top = eval.evaluate_full(&top_doc, &top_reg).unwrap();
    let tree = eval_top.occurrence_tree();
    assert_eq!(tree.len(), 2);
    assert_eq!(tree[0].name, "Middle:1");
    assert!(tree[1].children.is_none(), "part row must have no children");
    let inner_rows = tree[0].children.as_deref().expect("Middle children");
    assert_eq!(inner_rows.len(), 1);
    assert_eq!(inner_rows[0].name, "Inner:1");
    let leaf_rows = inner_rows[0].children.as_deref().expect("Inner children");
    assert_eq!(leaf_rows.len(), 1);
    assert_eq!(leaf_rows[0].name, "Block:1");
    assert!((leaf_rows[0].transform.cells[3] - 1.0).abs() < 1e-9);

    let sources = AssemblySources {
        components: top_reg,
        ..AssemblySources::default()
    };
    let reply = AssemblyCommandSlice::dispatch_query_with_sources(
        &top_doc,
        &sources,
        METHOD_ASSEMBLY_OCCURRENCES,
        "{}",
    )
    .unwrap();
    let listed: OccurrencesResult = serde_json::from_str(&reply).unwrap();
    assert_eq!(listed.occurrences.as_deref().unwrap(), tree);
}
