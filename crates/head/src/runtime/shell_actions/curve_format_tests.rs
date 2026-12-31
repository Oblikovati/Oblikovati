// SPDX-License-Identifier: GPL-2.0-only
//! The Geometry Format window of the open sketch (#4430).

use super::CurveFormatSession;
use crate::runtime::tests::{
    call_wire,
    sketch_tool_input_tests::{Runtime, click, frame, open_sketch},
};
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_SKETCH_ADD_ENTITY, METHOD_SKETCH_CREATE,
};
use oblikovati_gui::{
    GuiCurveFormatAction as Ask, GuiCurveFormatWindow, GuiShellAction, GuiSketchLineStyle,
};
use serde_json::json;

const LINES: [f64; 2] = [1.0, 2.0];
const FREE: [f64; 2] = [-1.0, -2.0];
const RED: [u8; 3] = [255, 0, 0];

/// Two horizontal lines, and the open window.
fn with_window() -> Runtime {
    let mut rt = open_sketch();
    for height in LINES {
        let points = json!([[-2.0, height], [2.0, height]]);
        let line = json!({"sketchIndex": 0, "kind": "line", "points": points});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    }
    frame(&mut rt);
    open(&mut rt);
    rt
}

fn open(rt: &mut Runtime) {
    rt.start_command("Sketch.Format").expect("the window");
    frame(rt);
}

fn ask(rt: &mut Runtime, asked: Ask) {
    rt.handle_shell_action(&GuiShellAction::CurveFormat(asked));
    frame(rt);
}

fn shown(rt: &Runtime) -> GuiCurveFormatWindow {
    let window = rt.build_frame_commands().curve_format;
    window.unwrap_or_else(|| panic!("no window: {}", rt.status_message()))
}

fn select(rt: &mut Runtime, line: usize) {
    click(rt, [0.5, LINES[line]]);
}

#[test]
fn the_window_needs_a_sketch_and_a_free_place_closes_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_window();
    select(&mut rt, 0);
    assert_eq!(shown(&rt).style, GuiSketchLineStyle::default());
    click(&mut rt, FREE);
    assert_eq!(rt.build_frame_commands().curve_format, None);
    open(&mut rt);
    rt.start_command("Sketch.Finish").expect("the part");
    frame(&mut rt);
    assert_eq!(rt.build_frame_commands().curve_format, None);
    assert!(rt.start_command("Sketch.Format").is_err());
}

#[test]
fn a_choice_changes_the_selected_line_and_undo_leaves_the_next_format() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_window();
    select(&mut rt, 0);
    ask(&mut rt, Ask::SetColor(Some(RED)));
    ask(&mut rt, Ask::SetWeight(Some(0.61)));
    let red = GuiSketchLineStyle {
        color: Some(RED),
        weight: Some(0.61),
        ..Default::default()
    };
    assert_eq!(shown(&rt).style, red);
    select(&mut rt, 1);
    assert_eq!(shown(&rt).style, GuiSketchLineStyle::default());
    rt.start_command("Edit.Undo").expect("undo");
    click(&mut rt, FREE);
    open(&mut rt);
    assert_eq!(shown(&rt).style, red, "the next line has the last choices");
    select(&mut rt, 0);
    assert_eq!(shown(&rt).style.weight, None);
    assert_eq!(shown(&rt).style.color, Some(RED));
}

#[test]
fn escape_closes_the_window_before_it_clears_the_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_window();
    select(&mut rt, 0);
    ask(&mut rt, Ask::SetColor(Some(RED)));
    rt.escape_active_interaction();
    assert_eq!(rt.build_frame_commands().curve_format, None);
    open(&mut rt);
    assert_eq!(shown(&rt).style.color, Some(RED), "the line stays selected");
    ask(&mut rt, Ask::Close);
    rt.escape_active_interaction();
    assert!(rt.workspace().selected_curve_formats().is_empty());
}

#[test]
fn a_type_from_a_file_goes_to_the_line_in_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_window();
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("own.lin");
    std::fs::write(&path, "*BORDER,Border __ .\nA,.5,-.25,0,-.25\n").expect("a file");
    select(&mut rt, 0);
    let standard = shown(&rt);
    assert_eq!(standard.available[0].name, "CENTER");
    ask(&mut rt, Ask::ReadLineTypes(path.display().to_string()));
    assert_eq!(shown(&rt).file, "own.lin");
    assert_eq!(shown(&rt).available[0].description, "Border __ .");
    ask(&mut rt, Ask::LoadLineType("BORDER".into()));
    ask(&mut rt, Ask::SetLineType(Some("BORDER".into())));
    assert_eq!(shown(&rt).style.line_type.as_deref(), Some("BORDER"));
    assert_eq!(rt.workspace().loaded_line_types(), ["BORDER"]);
    rt.start_command("Edit.Undo").expect("undo");
    assert_eq!(rt.workspace().loaded_line_types(), [""; 0]);
    ask(&mut rt, Ask::ReadLineTypes("/no/such.lin".into()));
    assert!(rt.status_message().contains("/no/such.lin"));
}

/// The document keeps the types of its curves, and a new session knows nothing about their file.
#[test]
fn the_list_has_the_types_of_the_document_in_a_new_session() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_window();
    let folder = tempfile::tempdir().expect("a folder");
    let path = folder.path().join("own.lin");
    let types = "*BORDER,Border __ .\nA,.5,-.25,0,-.25\n*WAVE,Wave _\nA,.5,-.1\n";
    std::fs::write(&path, types).expect("a file");
    select(&mut rt, 0);
    ask(&mut rt, Ask::ReadLineTypes(path.display().to_string()));
    for name in ["BORDER", "WAVE"] {
        ask(&mut rt, Ask::LoadLineType(name.into()));
        ask(&mut rt, Ask::SetLineType(Some(name.into())));
    }
    let names = |rt: &Runtime| {
        let loaded = shown(rt).loaded.into_iter();
        loaded.map(|row| row.name).collect::<Vec<_>>()
    };
    assert_eq!(names(&rt), ["BORDER", "WAVE"], "each type one time");
    rt.frame.curve_format = CurveFormatSession::default();
    open(&mut rt);
    assert_eq!(names(&rt), ["WAVE", "BORDER"]);
    select(&mut rt, 1);
    ask(&mut rt, Ask::SetLineType(Some("BORDER".into())));
    assert_eq!(shown(&rt).style.line_type.as_deref(), Some("BORDER"));
}

#[test]
fn a_loaded_type_is_not_in_the_list_of_a_different_document() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_window();
    ask(&mut rt, Ask::LoadLineType("CENTER".into()));
    assert_eq!(shown(&rt).loaded.len(), 1);
    let part = json!({"type": "part", "name": "Other"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    call_wire(&mut rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    frame(&mut rt);
    assert_eq!(rt.build_frame_commands().curve_format, None);
    open(&mut rt);
    assert_eq!(shown(&rt).loaded, []);
}

#[test]
fn the_check_box_and_the_ribbon_button_each_make_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_window();
    assert!(shown(&rt).shows_formats);
    ask(&mut rt, Ask::ShowFormats(false));
    assert!(!shown(&rt).shows_formats);
    ask(&mut rt, Ask::ShowFormats(false));
    rt.start_command("Sketch.ShowFormat").expect("the button");
    assert!(shown(&rt).shows_formats);
    for shows in [false, true] {
        rt.start_command("Edit.Undo").expect("undo");
        frame(&mut rt);
        assert_eq!(shown(&rt).shows_formats, shows);
    }
    ask(&mut rt, Ask::Close);
    assert_eq!(rt.build_frame_commands().curve_format, None);
}
