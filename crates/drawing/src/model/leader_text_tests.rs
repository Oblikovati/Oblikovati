// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn leader_text_crud_and_terminator_update() {
    let mut doc = DrawingDocument::new();
    let sheet = doc.active_sheet();
    let leader = DrawingLeaderTextDefinition::new(
        "",
        Some("VIEW1".into()),
        vec![[100.0, 120.0], [130.0, 145.0], [160.0, 145.0]],
        "Inspect tip",
    );
    let name = doc.add_leader_text(sheet, leader).expect("add leader");
    assert_eq!(name, "LEADER:1");
    let list = doc.leader_texts_on_sheet(sheet);
    assert_eq!(list.len(), 1);
    assert_eq!(list[0].segment_count(), 2);
    assert_eq!(list[0].arrowhead_style, DrawingArrowheadStyle::ByStyle);
    assert!(list[0].unit_attributes.use_standards_notation);

    let mut updated = list[0].clone();
    updated.arrowhead_style = DrawingArrowheadStyle::Circle;
    updated.text = "Inspect edge updated".into();
    doc.update_leader_text(sheet, updated).expect("update");
    let stored = doc.leader_texts_on_sheet(sheet)[0];
    assert_eq!(stored.arrowhead_style, DrawingArrowheadStyle::Circle);
    assert_eq!(stored.text, "Inspect edge updated");

    assert!(doc.delete_leader_text(sheet, &name).expect("delete"));
    assert!(doc.leader_texts_on_sheet(sheet).is_empty());
}
