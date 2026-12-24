// SPDX-License-Identifier: GPL-2.0-only
//! One click on a face selects a group of edges (#4432).
use super::{evaluated_tests::face_keys_of_all_bodies, overlap_tests::block_part};
use crate::kernel::body_queries::hex_key;

#[test]
fn a_face_of_a_block_gives_its_loop_and_the_edges_of_its_feature_and_its_solid() {
    let block = block_part();
    let face = face_keys_of_all_bodies(&block).swap_remove(0);
    let face = format!("face:{}", hex_key(&face));
    let count = |rule: &str| {
        block
            .edge_group(std::slice::from_ref(&face), rule, [0.0; 3])
            .unwrap()
            .len()
    };
    let edges = block
        .edge_group(std::slice::from_ref(&face), "Loop", [0.0; 3])
        .unwrap();
    assert_eq!(edges.len(), 4);
    let chain = block.edge_group(&edges, "Chain", [0.0; 3]).unwrap();
    assert_eq!(
        chain, edges,
        "no edge of a block continues another one smoothly"
    );
    assert_eq!(count("Feature"), 12);
    assert_eq!(count("Solid"), 12);
}

#[test]
fn a_wrong_rule_and_an_unknown_face_are_refused_by_name() {
    let block = block_part();
    let face = face_keys_of_all_bodies(&block).swap_remove(0);
    let refusal = |item: &str, rule: &str| {
        let refused = block.edge_group(&[item.to_owned()], rule, [0.0; 3]);
        refused.unwrap_err().to_string()
    };
    let wrong = refusal(&hex_key(&face), "Ring");
    assert!(
        wrong.contains("expected Chain, Loop, Feature, or Solid"),
        "{wrong}"
    );
    let unknown = refusal("face:00ff", "Loop");
    assert!(unknown.contains("expected a face or an edge"), "{unknown}");
}
