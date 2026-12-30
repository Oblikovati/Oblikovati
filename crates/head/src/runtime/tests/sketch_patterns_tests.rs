// SPDX-License-Identifier: GPL-2.0-only
//! Circular Pattern in the window (#4430): its rows, its edit, and a value out of range.

use super::{
    sketch_tool_input_tests::{Runtime, click, entities, frame},
    sketch_transform_tests::started,
};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiBrowserChoice, GuiShellAction};

const TOOL: &str = "Sketch.CircularPattern";

fn count(rt: &mut Runtime, count: &str) {
    rt.apply_panel_field_change("sides", PanelValue::Text(count.into()));
}

/// Three copies of the line at the height 0, about its left end.
fn with_pattern() -> Runtime {
    let mut rt = started(TOOL);
    click(&mut rt, [1.0, 0.0]);
    click(&mut rt, [0.0, 0.0]);
    count(&mut rt, "3");
    rt
}

fn edit_first(rt: &mut Runtime) {
    frame(rt);
    let browser = rt.build_frame_commands().browser.expect("a browser");
    let row = browser.circular_patterns.first().expect("a pattern");
    assert_eq!(row.ordinal, 1);
    let choice = GuiBrowserChoice::EditCircularPattern(row.pattern.id);
    let document = rt.workspace.active_document_id().expect("a part").raw();
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
}

fn notice(rt: &Runtime) -> Option<String> {
    rt.build_frame_commands().sheet_notice.map(|it| it.text)
}

#[test]
fn an_edit_of_a_pattern_starts_with_its_values_and_replaces_its_copies() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_pattern();
    let before = entities(&mut rt, "line").len();
    rt.finish_sketch_tool(false);
    assert_eq!(entities(&mut rt, "line").len(), before + 2);
    frame(&mut rt);
    assert_eq!(rt.pattern_labels().len(), 1);
    edit_first(&mut rt);
    assert_eq!(rt.active_sketch_tool().as_deref(), Some(TOOL));
    assert!(rt.pattern_labels().is_empty(), "the copies are the preview");
    count(&mut rt, "5");
    rt.finish_sketch_tool(false);
    assert_eq!(entities(&mut rt, "line").len(), before + 4);
    assert!(rt.active_sketch_tool().is_none());
}

#[test]
fn a_count_out_of_range_shows_a_message_and_keeps_the_picks() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_pattern();
    count(&mut rt, "0");
    let refused = rt.active_tool_panel_spec().expect("a panel").refused_fields;
    assert!(refused.contains("sides"));
    rt.finish_sketch_tool(false);
    assert!(notice(&rt).is_some_and(|text| text.contains("expected range")));
    assert!(rt.close_sheet_notice());
    assert_eq!(rt.sketch_picks("").len(), 2);
    count(&mut rt, "2.5");
    rt.finish_sketch_tool(false);
    assert_eq!(notice(&rt), None);
    assert!(rt.active_sketch_tool().is_none());
}

/// The value of a field that the panel does not show.
fn state(rt: &Runtime, field: &str) -> String {
    let tool = rt.workspace.repl().active_tool().expect("a tool");
    match tool.commit_values().remove(field) {
        Some(PanelValue::Text(text)) => text,
        other => panic!("field {field:?}: expected a text, got {other:?}"),
    }
}

#[test]
fn a_picked_axis_ends_its_switch() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_pattern();
    rt.apply_panel_field_change("pattern_axis", PanelValue::Toggle(true));
    click(&mut rt, [3.0, 1.0]);
    assert_eq!(state(&rt, "picking"), "", "the next click selects geometry");
}

#[test]
fn an_edit_can_suppress_a_copy() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_pattern();
    let before = entities(&mut rt, "line").len();
    rt.finish_sketch_tool(false);
    edit_first(&mut rt);
    rt.apply_panel_field_change("pattern_suppress", PanelValue::Toggle(true));
    // The label of the angle goes away, and the click can go to the copy.
    frame(&mut rt);
    let (sin, cos) = 120.0_f64.to_radians().sin_cos();
    click(&mut rt, [cos, sin]);
    assert_eq!(state(&rt, "suppressed"), "1");
    rt.finish_sketch_tool(false);
    assert_eq!(entities(&mut rt, "line").len(), before + 1);
}
