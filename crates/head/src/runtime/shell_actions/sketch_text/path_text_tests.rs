// SPDX-License-Identifier: GPL-2.0-only
//! The Geometry Text command and its window (#4430).

use crate::runtime::tests::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, frame, open_sketch},
};
use oblikovati_api::wire::{
    METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_ENTITIES, METHOD_SKETCH_GET_TEXT,
    METHOD_TRANSACTION_UNDO,
};
use oblikovati_gui::{
    GuiPathTextAction as Ask, GuiPathTextChoice as Choice, GuiPathTextWindow, GuiRichText,
    GuiShellAction,
};
use serde_json::json;

const FREE: [f64; 2] = [-1.0, -2.0];
const LOW: f64 = 1.0;
const HIGH: f64 = 2.0;

/// Two horizontal lines, and the command that waits for its curve.
fn started() -> Runtime {
    let mut rt = open_sketch();
    for height in [LOW, HIGH] {
        let points = json!([[-2.0, height], [2.0, height]]);
        let line = json!({"sketchIndex": 0, "kind": "line", "points": points});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    }
    frame(&mut rt);
    rt.start_command("Sketch.GeometryText")
        .expect("the command");
    rt
}

/// The window for a new text on the low line, with `letters`.
fn written(letters: &str) -> Runtime {
    let mut rt = started();
    click(&mut rt, [0.5, LOW]);
    ask(&mut rt, Ask::Text(GuiRichText::plain(letters)));
    rt
}

fn ask(rt: &mut Runtime, asked: Ask) {
    rt.run_action(&GuiShellAction::PathText(asked)).unwrap();
    frame(rt);
}

fn shown(rt: &Runtime) -> GuiPathTextWindow {
    let window = rt.build_frame_commands().path_text;
    window.unwrap_or_else(|| panic!("no window: {}", rt.status_message()))
}

fn is_closed(rt: &Runtime) -> bool {
    rt.build_frame_commands().path_text.is_none()
}

/// The identity and the letters of each text of the sketch.
fn texts(rt: &mut Runtime) -> Vec<(u64, String)> {
    let listed = call_wire(rt, METHOD_SKETCH_ENTITIES, json!({"sketchIndex": 0}));
    let rows = listed["entities"].as_array().expect("entities").iter();
    let rows = rows.filter(|row| row["kind"] == "text");
    let ids: Vec<u64> = rows.map(|row| row["id"].as_u64().expect("id")).collect();
    let read = ids.into_iter().map(|id| {
        let args = json!({"sketchIndex": 0, "entityId": id});
        let text = call_wire(rt, METHOD_SKETCH_GET_TEXT, args);
        let content = text["style"]["content"].as_str().expect("letters");
        (id, content.to_owned())
    });
    read.collect()
}

fn path_of(rt: &Runtime, text: u64) -> u64 {
    rt.workspace.text_path_layout(text).expect("a curve").path
}

#[test]
fn the_command_waits_for_a_curve_and_ends_with_escape() {
    let _lease = crate::test_context::acquire();
    let mut rt = started();
    click(&mut rt, FREE);
    assert!(is_closed(&rt), "a free place is not a curve");
    click(&mut rt, [0.5, LOW]);
    assert!(shown(&rt).text.runs.iter().all(|run| run.text.is_empty()));
    let refused = rt.run_action(&GuiShellAction::PathText(Ask::Update));
    assert!(refused.unwrap_err().contains("enter a text"));
    rt.escape_active_interaction();
    frame(&mut rt);
    assert!(is_closed(&rt));
    assert_eq!(texts(&mut rt), []);
}

#[test]
fn update_keeps_the_text_and_cancel_drops_only_later_changes() {
    let _lease = crate::test_context::acquire();
    let mut rt = written("ab");
    ask(&mut rt, Ask::Update);
    let text = texts(&mut rt)[0].0;
    ask(
        &mut rt,
        Ask::Choose(Choice::POSITION, Choice::SECOND.into()),
    );
    ask(&mut rt, Ask::Text(GuiRichText::plain("abc")));
    ask(&mut rt, Ask::Cancel);
    assert!(is_closed(&rt));
    assert_eq!(texts(&mut rt), [(text, "ab".to_owned())]);
    let layout = rt.workspace.text_path_layout(text).unwrap();
    assert!(!layout.second_position);
}

#[test]
fn a_different_curve_takes_the_same_text() {
    let _lease = crate::test_context::acquire();
    let mut rt = written("ab");
    ask(&mut rt, Ask::Update);
    let text = texts(&mut rt)[0].0;
    let low = path_of(&rt, text);
    ask(&mut rt, Ask::PickPath);
    click(&mut rt, [0.5, HIGH]);
    assert_eq!(path_of(&rt, text), low, "the sketch changes with Update");
    ask(&mut rt, Ask::Accept);
    assert!(is_closed(&rt));
    assert_ne!(path_of(&rt, text), low);
    assert_eq!(texts(&mut rt).len(), 1);
}

#[test]
fn a_text_that_undo_removed_is_new_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = written("ab");
    ask(&mut rt, Ask::Update);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    frame(&mut rt);
    assert_eq!(texts(&mut rt), []);
    ask(&mut rt, Ask::Update);
    assert_eq!(texts(&mut rt).len(), 1);
}

#[test]
fn a_wrong_offset_is_refused_and_a_length_has_its_unit() {
    let _lease = crate::test_context::acquire();
    let mut rt = written("ab");
    let wrong = Ask::Choose(Choice::OFFSET, "2 deg".into());
    let refused = rt.run_action(&GuiShellAction::PathText(wrong));
    assert!(refused.unwrap_err().contains("2 deg"));
    ask(&mut rt, Ask::Choose(Choice::OFFSET, "2 mm".into()));
    ask(&mut rt, Ask::Accept);
    let text = texts(&mut rt)[0].0;
    let offset = rt.workspace.text_path_layout(text).unwrap().offset;
    assert!((offset - 0.2).abs() < 1e-12, "{offset}"); // tol:test
}
