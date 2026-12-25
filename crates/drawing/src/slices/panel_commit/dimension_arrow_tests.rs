// SPDX-License-Identifier: GPL-2.0-only
//! The window for one arrowhead of a dimension (#4434).

use super::tests::{drawing_with_a_dimension, set};
use crate::{model::DrawingArrowheadStyle, slices::DrawingCommandSlice};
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
fn the_window_needs_a_dimension_of_the_sheet() {
    let doc = drawing_with_a_dimension("WIDTH");
    let refused = DrawingCommandSlice::dimension_arrowhead_tool(&doc, "HEIGHT", true);
    let refused = refused.err().expect("a refusal").to_string();
    assert!(refused.contains("HEIGHT"), "{refused}");
}
