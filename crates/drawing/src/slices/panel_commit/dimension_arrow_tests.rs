// SPDX-License-Identifier: GPL-2.0-only
//! The window for one arrowhead of a dimension (#4434).

use super::tests::{drawing_with_a_dimension, set};
use crate::{
    model::{DrawingArrowheadStyle, DrawingDocument, DrawingLeaderTextDefinition},
    slices::DrawingCommandSlice,
};
use oblikovati_command_core::PanelValue;

#[test]
fn each_end_of_a_dimension_has_its_own_arrowhead() {
    let mut doc = drawing_with_a_dimension("WIDTH");
    for (is_first, style) in [(true, "Open"), (false, "Circle")] {
        let opened = DrawingCommandSlice::dimension_arrowhead_tool(&doc, "WIDTH", is_first);
        let mut tool = opened.unwrap();
        assert_eq!(tool.panel_spec().title, "Change Arrowhead");
        set(&mut tool, "arrowhead", PanelValue::Choice(style.into()));
        DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    }
    let changed = doc.dimensions_on_sheet(0)[0];
    let styles = [
        changed.first_arrowhead_style,
        changed.second_arrowhead_style,
    ];
    let expected = [DrawingArrowheadStyle::Open, DrawingArrowheadStyle::Circle];
    assert_eq!(styles, expected);
}

#[test]
fn a_leader_text_has_the_arrowhead_that_the_user_selects() {
    let mut doc = DrawingDocument::new();
    let points = vec![[10.0, 10.0], [30.0, 20.0]];
    let leader = DrawingLeaderTextDefinition::new("LEADER:1", None, points, "Edge");
    doc.add_leader_text(0, leader).unwrap();
    let open = |doc: &DrawingDocument| DrawingCommandSlice::leader_arrowhead_tool(doc, "LEADER:1");
    let mut tool = open(&doc).unwrap();
    set(&mut tool, "arrowhead", PanelValue::Choice("Circle".into()));
    DrawingCommandSlice::commit_panel(&mut doc, tool.as_ref(), None).unwrap();
    let style = doc.leader_texts_on_sheet(0)[0].arrowhead_style;
    assert_eq!(style, DrawingArrowheadStyle::Circle);
    let shown = open(&doc).unwrap().commit_values();
    assert_eq!(shown["arrowhead"], PanelValue::Choice("Circle".into()));
    assert!(DrawingCommandSlice::leader_arrowhead_tool(&doc, "LEADER:2").is_err());
}

#[test]
fn the_window_needs_a_dimension_of_the_sheet() {
    let doc = drawing_with_a_dimension("WIDTH");
    let refused = DrawingCommandSlice::dimension_arrowhead_tool(&doc, "HEIGHT", true);
    let refused = refused.err().expect("a refusal").to_string();
    assert!(refused.contains("HEIGHT"), "{refused}");
}
