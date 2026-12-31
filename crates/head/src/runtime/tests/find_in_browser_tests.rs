// SPDX-License-Identifier: GPL-2.0-only
//! The menu of a relation command, and Find in Browser (#4430).

use super::{
    call_wire,
    model_selection_tests::{choose_feature, runtime_over_box},
    sketch_tool_input_tests::{Runtime, click, frame, open_sketch, pixel},
    viewport_menu_tests::{choose, right_click, rows},
};
use oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY;
use oblikovati_gui::{GuiBrowserRow, GuiFoundRow, GuiShellAction};
use oblikovati_viewport::{ViewportModifiers, ViewportPhysicalKey};
use serde_json::json;

const FREE: [f64; 2] = [2.0, -2.0];

/// Symmetric with two free lines and no pick.
fn relating() -> Runtime {
    let mut rt = open_sketch();
    for y in [0.0, 1.0] {
        let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, y], [2.0, y]]});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    }
    rt.start_command("Sketch.Symmetric").expect("Symmetric");
    frame(&mut rt);
    rt
}

fn labels(rt: &mut Runtime) -> Vec<String> {
    let place = pixel(rt, FREE);
    right_click(rt, place);
    let labels = rows(rt).into_iter().map(|row| row.label);
    labels.collect()
}

fn found(rt: &Runtime) -> Option<GuiFoundRow> {
    let browser = rt.build_frame_commands().browser.expect("a browser");
    browser.found_row
}

/// Scenario symmetric:149.
#[test]
fn a_relation_command_has_its_own_menu() {
    let mut rt = relating();
    let first = ["Restart", "Show Constraints", "Create Constraint"];
    assert_eq!(labels(&mut rt), first);
    assert!(rt.close_viewport_menu() || rt.viewport_menu().is_none());
    (0..3).for_each(|_| frame(&mut rt));
    click(&mut rt, [0.5, 0.0]);
    let second = labels(&mut rt);
    assert_eq!(second.last().map(String::as_str), Some("Find In Browser"));
    assert_eq!(second.len(), 4);
    let picks = rt.sketch_picks("");
    choose(&mut rt, "Show Constraints");
    assert_eq!(
        rt.sketch_picks(""),
        picks,
        "the marks do not end the command"
    );
}

#[test]
fn restart_drops_the_picks_of_the_relation() {
    let mut rt = relating();
    click(&mut rt, [0.5, 0.0]);
    assert_eq!(rt.sketch_picks("").len(), 1);
    labels(&mut rt);
    choose(&mut rt, "Restart");
    assert_eq!(rt.active_sketch_tool().as_deref(), Some("Sketch.Symmetric"));
    assert!(rt.sketch_picks("").is_empty());
}

#[test]
fn the_browser_shows_the_sketch_of_a_picked_line() {
    let mut rt = relating();
    click(&mut rt, [0.5, 0.0]);
    labels(&mut rt);
    choose(&mut rt, "Find In Browser");
    let sketch = rt.active_sketch().expect("an open sketch");
    let row = GuiBrowserRow::Sketch(sketch);
    assert_eq!(found(&rt), Some(GuiFoundRow { row, is_new: true }));
    assert_eq!(rt.sketch_picks("").len(), 1, "the command keeps its pick");
    (0..4).for_each(|_| frame(&mut rt));
    assert_eq!(found(&rt), Some(GuiFoundRow { row, is_new: false }));
    let find = GuiShellAction::RunCommand("Sketch.Symmetric".into());
    rt.handle_shell_action(&find);
    assert_eq!(found(&rt), None, "a different selection has no found row");
}

/// Ctrl+B, as the user presses it.
fn find_with_key(rt: &mut Runtime) {
    let keys = ViewportModifiers {
        control: true,
        ..Default::default()
    };
    assert!(rt.route_physical_key(ViewportPhysicalKey::B, keys, true));
    frame(rt);
}

#[test]
fn a_selected_relation_shows_its_sketch() {
    let mut rt = open_sketch();
    let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0.0, 0.0], [2.0, 0.0]]});
    call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    rt.workspace_mut().select_sketch_constraint(7, false);
    find_with_key(&mut rt);
    let row = GuiBrowserRow::Sketch(rt.active_sketch().expect("an open sketch"));
    assert_eq!(found(&rt).map(|found| found.row), Some(row));
    rt.workspace_mut().clear_selection();
    assert_eq!(found(&rt), None, "the row is for the relation only");
}

#[test]
fn a_selected_feature_or_sketch_of_the_model_shows_its_own_row() {
    let mut rt = runtime_over_box();
    let browser = rt.build_frame_commands().browser.expect("a browser");
    let (feature, sketch) = (browser.features[0].id, browser.sketches[0].id);
    choose_feature(&mut rt, feature.0);
    find_with_key(&mut rt);
    let row = |rt: &Runtime| found(rt).map(|found| found.row);
    assert_eq!(row(&rt), Some(GuiBrowserRow::Feature(feature)));
    let document = rt.workspace().active_document_id().expect("a part").raw();
    rt.handle_shell_action(&GuiShellAction::SelectBrowserSketch {
        document,
        sketch,
        toggle: false,
    });
    assert_eq!(row(&rt), None, "a different selection");
    find_with_key(&mut rt);
    assert_eq!(row(&rt), Some(GuiBrowserRow::Sketch(sketch)));
}

#[test]
fn no_selection_gives_a_reason() {
    let mut rt = open_sketch();
    let refused = rt.try_find_in_browser("View.FindInBrowser");
    assert!(refused.unwrap_err().contains("expected a selected item"));
    assert_eq!(rt.try_find_in_browser("View.Home"), Ok(false));
}
