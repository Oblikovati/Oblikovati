// SPDX-License-Identifier: GPL-2.0-only
//! The sketch patterns in the window (#4430): its rows, its edit, and a value out of range.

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
    let choice = GuiBrowserChoice::EditSketchPattern(row.id);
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

/// The line at the height 0 two times to the right, along itself.
fn with_grid() -> Runtime {
    let mut rt = started("Sketch.RectangularPattern");
    click(&mut rt, [1.0, 0.0]);
    rt.apply_panel_field_change("pattern_direction1", PanelValue::Toggle(true));
    click(&mut rt, [1.0, 0.0]);
    rt
}

#[test]
fn a_grid_has_its_own_row_and_its_edit_starts_its_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_grid();
    let before = entities(&mut rt, "line").len();
    count(&mut rt, "3");
    rt.finish_sketch_tool(false);
    assert_eq!(entities(&mut rt, "line").len(), before + 2);
    frame(&mut rt);
    let browser = rt.build_frame_commands().browser.expect("a browser");
    assert!(browser.circular_patterns.is_empty());
    let row = browser.rectangular_patterns.first().expect("a grid");
    let choice = GuiBrowserChoice::EditSketchPattern(row.id);
    let document = rt.workspace.active_document_id().expect("a part").raw();
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
    let tool = rt.active_sketch_tool();
    assert_eq!(tool.as_deref(), Some("Sketch.RectangularPattern"));
    assert_eq!(state(&rt, "sides"), "3 ul");
}

#[test]
fn a_distance_of_zero_shows_the_message_of_the_grid() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_grid();
    rt.apply_panel_field_change("primary", PanelValue::Text("0".into()));
    rt.finish_sketch_tool(false);
    let shown = rt.build_frame_commands().sheet_notice.expect("a message");
    assert_eq!(shown.title, "Rectangular Pattern");
}

/// Enter cannot make a pattern when OK is not available.
#[test]
fn enter_waits_for_the_direction_of_a_grid() {
    let _lease = crate::test_context::acquire();
    let mut rt = started("Sketch.RectangularPattern");
    click(&mut rt, [1.0, 0.0]);
    let before = entities(&mut rt, "line").len();
    rt.finish_sketch_tool(false);
    assert_eq!(entities(&mut rt, "line").len(), before);
    assert!(rt.active_sketch_tool().is_some());
}

/// F8 shows the relations and ends the pattern without a change (pattern-rectangular-23).
#[test]
fn the_marks_of_all_relations_end_a_pattern() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_grid();
    let before = entities(&mut rt, "line").len();
    rt.start_command("Sketch.ShowAllConstraints")
        .expect("marks");
    assert!(rt.active_sketch_tool().is_none());
    assert_eq!(rt.status_message, "Ready");
    assert_eq!(entities(&mut rt, "line").len(), before);
}

/// The window hides the ends of a replaced copy together with its line (pattern-rectangular-38).
#[test]
fn an_edit_hides_the_points_of_the_replaced_copies() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_pattern();
    rt.finish_sketch_tool(false);
    edit_first(&mut rt);
    let copies = rt.workspace.replaced_pattern_copies();
    assert_eq!(copies.len(), 2);
    assert_eq!(rt.points_of_copies(&copies).len(), 4);
}

/// A file of recipe version 16 with a pattern that the present version cannot have: the user reads
/// which pattern is normal geometry now, and reads it one time.
#[test]
fn an_opened_file_tells_about_a_pattern_that_is_geometry_now() {
    let _lease = crate::test_context::acquire();
    let saved = include_str!(
        "../../../../../test-utilities/fixtures/sketch-pattern/rectangular-recipe-16.opd"
    );
    let options = "suppressed: []\n              options: {count_values: [2.3, 2.0]}";
    let refused = saved.replace("suppressed: []", options);
    let mut files = oblikovati_workspace::MemoryDocumentFiles::default();
    files.insert("/mem/new.opd", saved.into()).unwrap();
    files.insert("/mem/old.opd", refused.into()).unwrap();
    let mut rt = Runtime::new(files, "0.170.0").unwrap();
    rt.open_initial_paths(&["/mem/new.opd".into()]).unwrap();
    frame(&mut rt);
    assert_eq!(notice(&rt), None);
    rt.open_initial_paths(&["/mem/old.opd".into()]).unwrap();
    frame(&mut rt);
    let text = notice(&rt).expect("a message");
    assert!(text.contains("Rectangular Pattern1 of Sketch1"), "{text}");
    assert!(rt.close_sheet_notice());
    frame(&mut rt);
    assert_eq!(notice(&rt), None);
}

/// The user undoes a change of the count, looks at the pattern, and cancels. Redo must not bring the
/// larger count back after that.
#[test]
fn redo_does_nothing_after_a_cancelled_edit() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_pattern();
    rt.finish_sketch_tool(false);
    edit_first(&mut rt);
    count(&mut rt, "5");
    rt.finish_sketch_tool(false);
    let with_five = entities(&mut rt, "line").len();
    rt.builtin_undo().unwrap();
    edit_first(&mut rt);
    rt.escape_active_interaction();
    drop(rt.builtin_redo());
    assert_eq!(entities(&mut rt, "line").len(), with_five - 2);
    edit_first(&mut rt);
    assert_eq!(state(&rt, "sides"), "3 ul");
}
