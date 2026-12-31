// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn each_edge_of_a_refusal_is_one_defect_with_its_key() {
    let refusal = BlendRefusal::on_edges("radius 150 mm".into(), &[vec![0, 255], vec![7]]);
    let defects = refusal.defects();
    let entities: Vec<&str> = defects.iter().map(|it| it.entity.as_str()).collect();
    assert_eq!(entities, ["edge:00ff", "edge:07"]);
    assert!(defects.iter().all(|it| it.code == BLEND_EDGE_DEFECT));
    assert!(defects.iter().all(|it| it.offending == "radius 150 mm"));
}

#[test]
fn a_refusal_without_an_edge_has_only_its_text() {
    let refusal = BlendRefusal::from("no body");
    assert!(refusal.defects().is_empty());
    assert_eq!(refusal.to_string(), "no body");
}
