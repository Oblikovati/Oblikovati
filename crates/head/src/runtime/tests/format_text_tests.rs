// SPDX-License-Identifier: GPL-2.0-only
//! The user writes and changes a text of the open sketch in the Format Text window (#4429).

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, active_tool, click, entities, frame, open_sketch, pixel},
    viewport_menu_tests::{choose, right_click, rows},
};
use oblikovati_api::wire::{
    METHOD_PARAMETERS_ADD, METHOD_SKETCH_GET_TEXT, METHOD_TRANSACTION_STATE,
    METHOD_TRANSACTION_UNDO,
};
use oblikovati_gui::GuiTextRun;
use oblikovati_gui::{
    GuiRichText, GuiShellAction, GuiSketchTextChoice as Choice, GuiSketchTextControls, GuiTextEdit,
};
use serde_json::{Value, json};

const SKETCH_TEXT: &str = "Sketch.Text";
const PLACE: [f64; 2] = [1.0, 1.0];

fn edit(rt: &mut Runtime, edit: GuiTextEdit) {
    rt.run_action(&GuiShellAction::EditText(edit)).unwrap();
    // The runtime reports the closed window for two frames more.
    (0..3).for_each(|_| frame(rt));
}

fn write(rt: &mut Runtime, letters: &str) {
    edit(rt, GuiTextEdit::Text(GuiRichText::plain(letters)));
}

fn give(rt: &mut Runtime, id: &'static str, option: &str) {
    edit(rt, GuiTextEdit::Choose(id, option.into()));
}

/// The window for a new text at `PLACE`.
fn opened() -> Runtime {
    let mut rt = open_sketch();
    rt.start_command(SKETCH_TEXT).unwrap();
    click(&mut rt, PLACE);
    assert!(rt.sketch_text_is_open(), "{}", rt.status_message());
    rt
}

fn created(letters: &str) -> Runtime {
    let mut rt = opened();
    write(&mut rt, letters);
    edit(&mut rt, GuiTextEdit::Accept);
    rt.escape_active_interaction();
    frame(&mut rt);
    rt
}

fn texts(rt: &mut Runtime) -> Vec<Value> {
    let ids = entities(rt, "text").into_iter();
    let read = ids.map(|text| {
        let args = json!({"sketchIndex": 0, "entityId": text["id"]});
        call_wire(rt, METHOD_SKETCH_GET_TEXT, args)["style"].clone()
    });
    read.collect()
}

fn contents(rt: &mut Runtime) -> Vec<String> {
    let texts = texts(rt).into_iter();
    let letters = texts.map(|text| text["content"].as_str().unwrap().to_owned());
    letters.collect()
}

fn letters(rt: &Runtime) -> String {
    let shown = rt.build_frame_commands().text_editor;
    shown.map(|it| it.text.text()).unwrap_or_default()
}

fn controls(rt: &Runtime) -> GuiSketchTextControls {
    let shown = rt.build_frame_commands().sketch_text;
    shown.unwrap_or_else(|| panic!("expected Format Text: {}", rt.status_message()))
}

/// Open the menu of the text at `PLACE` and choose its row.
fn reopen(rt: &mut Runtime) {
    let at = pixel(rt, PLACE);
    right_click(rt, at);
    let labels: Vec<_> = rows(rt).into_iter().map(|row| row.label).collect();
    assert_eq!(labels[0], "Edit Text", "{labels:?}");
    choose(rt, "Edit Text");
}

#[test]
fn a_click_opens_an_empty_window_and_ok_makes_the_text() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    assert_eq!(letters(&rt), "");
    let shown = controls(&rt);
    assert_eq!(
        (shown.size.as_str(), shown.vertical),
        ("3.05 mm", "Baseline")
    );
    assert!(!rt.shell().property_panel().is_open());
    let strokes = rt.frame.sketches.model_points().len();
    write(&mut rt, "ab");
    let shown = rt.frame.sketches.model_points().len();
    assert!(shown > strokes, "the view shows the text");
    assert!(contents(&mut rt).is_empty(), "the text is not accepted yet");
    edit(&mut rt, GuiTextEdit::Accept);
    assert_eq!(contents(&mut rt), ["ab"]);
    assert!(!rt.sketch_text_is_open());
    assert_eq!(active_tool(&rt).as_deref(), Some(SKETCH_TEXT));
    assert!(
        !rt.shell().property_panel().is_open(),
        "the window is the only one of the command"
    );
    let undo = call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert!(
        contents(&mut rt).is_empty(),
        "one step makes the text: {undo}"
    );
}

#[test]
fn cancel_and_an_empty_text_change_nothing() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    let history = call_wire(&mut rt, METHOD_TRANSACTION_STATE, json!({}));
    write(&mut rt, "a");
    edit(&mut rt, GuiTextEdit::Cancel);
    click(&mut rt, PLACE);
    assert_eq!(letters(&rt), "", "the canceled letters do not come back");
    edit(&mut rt, GuiTextEdit::Accept);
    assert!(!rt.sketch_text_is_open() && contents(&mut rt).is_empty());
    let after = call_wire(&mut rt, METHOD_TRANSACTION_STATE, json!({}));
    assert_eq!(after, history);
    assert_eq!(active_tool(&rt).as_deref(), Some(SKETCH_TEXT));
}

#[test]
fn the_menu_opens_an_accepted_text_and_ok_changes_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = created("b");
    reopen(&mut rt);
    assert_eq!(letters(&rt), "b");
    write(&mut rt, "c");
    give(&mut rt, "font", "Arial");
    give(&mut rt, Choice::SIZE, "6.10 mm");
    give(&mut rt, Choice::HORIZONTAL, "Center");
    give(&mut rt, Choice::ROTATION, "90");
    give(&mut rt, Choice::LINE_SPACING, "Double");
    assert_eq!(contents(&mut rt), ["b"]);
    edit(&mut rt, GuiTextEdit::Accept);
    let text = &texts(&mut rt)[0];
    assert_eq!(
        (&text["content"], &text["family"]),
        (&json!("c"), &json!("Arial"))
    );
    assert_eq!(
        (&text["hAlign"], &text["vAlign"]),
        (&json!("center"), &json!("baseline"))
    );
    assert_eq!(text["lineSpacing"]["mode"], "double");
    let turn = text["rotation"].as_f64().unwrap();
    assert!((turn - std::f64::consts::FRAC_PI_2).abs() < 1e-9, "{turn}");
    assert_eq!(rt.status_message(), "Ready");
}

#[test]
fn an_accepted_text_cannot_become_empty() {
    let _lease = crate::test_context::acquire();
    let mut rt = created("b");
    reopen(&mut rt);
    write(&mut rt, "");
    rt.handle_shell_action(&GuiShellAction::EditText(GuiTextEdit::Accept));
    assert!(rt.status_message().contains("enter a text"));
    assert!(rt.cancel_sketch_text() && !rt.cancel_sketch_text());
    assert_eq!(contents(&mut rt), ["b"]);
}

#[test]
fn a_double_click_opens_the_text_and_one_click_does_not() {
    let _lease = crate::test_context::acquire();
    let mut rt = created("ab");
    click(&mut rt, PLACE);
    assert!(!rt.sketch_text_is_open());
    click(&mut rt, PLACE);
    assert_eq!(letters(&rt), "ab", "{}", rt.status_message());
}

#[test]
fn an_inserted_parameter_is_a_live_value() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    let width = json!({"name": "width", "expression": "10 mm", "kind": "user"});
    call_wire(&mut rt, METHOD_PARAMETERS_ADD, width);
    give(&mut rt, "kind", "Parameters - User");
    give(&mut rt, "name", "width = 10");
    give(&mut rt, "precision", "2.12");
    let editor = rt.build_frame_commands().text_editor.unwrap();
    assert_eq!(editor.inserted, "10.00");
    let run = GuiTextRun {
        text: editor.inserted,
        field: Some(oblikovati_gui::GuiTextField {
            source: controls(&rt).inserted_source,
            nth: 0,
        }),
        ..Default::default()
    };
    edit(&mut rt, GuiTextEdit::Text(GuiRichText { runs: vec![run] }));
    edit(&mut rt, GuiTextEdit::Accept);
    let field = texts(&mut rt)[0]["linkedFields"][0].clone();
    assert_eq!(
        (&field["parameter"], &field["precision"]),
        (&json!("width"), &json!(2))
    );
    rt.escape_active_interaction();
    reopen(&mut rt);
    assert_eq!(letters(&rt), "10.00");
}

#[test]
fn a_colored_text_is_accepted_and_opens_with_its_color() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    let blue = GuiTextRun {
        text: "AB".into(),
        color: Some([0, 128, 255]),
        ..Default::default()
    };
    edit(&mut rt, GuiTextEdit::Text(GuiRichText { runs: vec![blue] }));
    edit(&mut rt, GuiTextEdit::Accept);
    assert_eq!(contents(&mut rt), ["AB"], "{}", rt.status_message());
    rt.escape_active_interaction();
    reopen(&mut rt);
    let shown = rt.build_frame_commands().text_editor.unwrap();
    assert_eq!(shown.text.runs[0].color, Some([0, 128, 255]));
    edit(&mut rt, GuiTextEdit::Cancel);
    assert!(
        rt.workspace.selected_sketch_entities().is_empty(),
        "the color of a selection hides the color of the text"
    );
}

#[test]
fn a_preset_brings_its_content_into_a_new_text() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    write(&mut rt, "ab");
    give(&mut rt, Choice::SIZE, "6.10 mm");
    give(&mut rt, Choice::NEW_PRESET, "f");
    edit(&mut rt, GuiTextEdit::Accept);
    click(&mut rt, [3.0, 1.0]);
    let before = controls(&rt).revision;
    assert_eq!(controls(&rt).presets.shown(), "No Preset");
    give(&mut rt, Choice::PRESET, "f");
    let shown = controls(&rt);
    assert_eq!(
        (letters(&rt).as_str(), shown.size.as_str()),
        ("ab", "6.10 mm")
    );
    assert_ne!(shown.revision, before, "the window takes the new text");
    give(&mut rt, Choice::SIZE, "3.05 mm");
    assert_eq!(controls(&rt).presets.shown(), "*f");
}

#[test]
fn a_fill_color_and_a_wrong_option_are_refused_by_name() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    for (id, option) in [
        (Choice::FILL, "#ff0000"),
        (Choice::VERTICAL, "Side"),
        ("odd", "row"),
    ] {
        let edit = GuiShellAction::EditText(GuiTextEdit::Choose(id, option.into()));
        let refused = rt.run_action(&edit).unwrap_err();
        assert!(refused.contains(option), "{refused}");
    }
}
