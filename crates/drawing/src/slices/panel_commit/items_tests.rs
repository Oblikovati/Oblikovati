// SPDX-License-Identifier: GPL-2.0-only
//! The browser opens and deletes the changes of a view (#4434).

use super::{
    tests::{set, started},
    views_tests::{drawing, ok, on_front, view},
};
use crate::{
    model::{DrawingBreakOrientation, DrawingBreakStyle, DrawingDocument},
    slices::DrawingCommandSlice,
};
use oblikovati_command_core::{InteractiveTool, PanelValue, ToolPick};

fn choice(name: &str) -> PanelValue {
    PanelValue::Choice(name.into())
}

fn broken() -> DrawingDocument {
    let mut doc = drawing();
    let ends = [[90.0, 150.0], [110.0, 150.0]];
    ok(&mut doc, on_front("Drawing.BreakView", &ends).as_ref());
    doc
}

#[test]
fn the_panel_of_a_break_has_its_values_and_changes_only_it() {
    let mut doc = broken();
    let before = doc.sheets()[0].views[0].breaks.clone();
    let mut tool = DrawingCommandSlice::item_tool(&doc, "Front", "Break1").unwrap();
    ok(&mut doc, tool.as_ref());
    assert_eq!(
        doc.sheets()[0].views[0].breaks,
        before,
        "OK without a change"
    );
    set(&mut tool, "break_style", choice("Rectangular"));
    set(&mut tool, "orientation", choice("Vertical"));
    ok(&mut doc, tool.as_ref());
    let [changed] = doc.sheets()[0].views[0].breaks.as_slice() else {
        panic!("expected one break");
    };
    assert_eq!(changed.name, "Break1");
    assert_eq!(changed.style, DrawingBreakStyle::Rectangular);
    assert_eq!(changed.orientation, DrawingBreakOrientation::Vertical);
}

#[test]
fn a_deleted_break_is_gone_and_an_unknown_one_is_refused_by_name() {
    let mut doc = broken();
    DrawingCommandSlice::delete_item(&mut doc, "Front", "Break1").unwrap();
    assert!(doc.sheets()[0].views[0].breaks.is_empty());
    let refused = DrawingCommandSlice::delete_item(&mut doc, "Front", "Break1").unwrap_err();
    assert!(refused.to_string().contains("\"Break1\""), "{refused}");
}

#[test]
fn the_guide_follows_the_pointer_and_keeps_the_first_end() {
    let corners = [[60.0, 140.0], [140.0, 160.0]];
    let mut tool = started("Drawing.BreakView", &[]);
    tool.on_viewport_pick(view("Front"));
    let guide = |tool: &dyn InteractiveTool| {
        DrawingCommandSlice::break_guide(tool, corners, [95.0, 150.0]).unwrap()
    };
    let one = guide(tool.as_ref());
    assert_eq!(one.len(), 1);
    assert_eq!(one[0][0], [95.0, 138.0], "2 mm outside of the view");
    tool.on_viewport_pick(ToolPick::Point2D([80.0, 150.0]));
    let two = guide(tool.as_ref());
    assert_eq!([two[0][0][0], two[1][0][0]], [80.0, 95.0]);
    set(&mut tool, "orientation", choice("Vertical"));
    assert_eq!(guide(tool.as_ref())[1][0], [58.0, 150.0], "a level line");
}
