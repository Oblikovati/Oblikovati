// SPDX-License-Identifier: GPL-2.0-only
//! The user imports a drawing into the open sketch, corrects a refused file, and undoes it (#4430).

use crate::runtime::tests::sketch_tool_input_tests::{Runtime, frame, open_sketch};
use oblikovati_gui::{
    GuiDrawingImport, GuiPointForm, GuiShellAction, GuiSketchImportAction as Ask,
    GuiSketchImportPage as Page,
};

const PATH: &str = "/drawings/a.dxf";
const CORNER: &str = "9\n$INSUNITS\n70\n4\n0\nLINE\n10\n0\n20\n0\n11\n20\n21\n0\n0\nLINE\n10\n20\n20\n0\n11\n20\n21\n10\n0\nEOF\n";

fn ask(rt: &mut Runtime, asked: Ask) {
    rt.handle_shell_action(&GuiShellAction::SketchImport(asked));
    frame(rt);
}

fn page(rt: &Runtime) -> Option<Page> {
    let window = rt.build_frame_commands().sketch_import_window;
    window.map(|window| window.page)
}

fn refusal(rt: &Runtime) -> Option<String> {
    rt.build_frame_commands().sketch_import_window?.refusal
}

fn needed(rt: &mut Runtime) -> Option<usize> {
    rt.build_frame_commands().dimensions_needed
}

fn with_file(path: &str, contents: &str) -> Runtime {
    let mut rt = open_sketch();
    let files = rt.workspace.files_mut();
    files
        .insert(path, contents.as_bytes().to_vec())
        .expect("a file");
    rt
}

#[test]
fn a_drawing_comes_into_the_sketch_as_one_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_file(PATH, CORNER);
    let before = needed(&mut rt).unwrap_or_default();
    rt.start_command("Sketch.InsertAcad").expect("the command");
    ask(&mut rt, Ask::OpenDrawing(PATH.into()));
    assert_eq!(page(&rt), Some(Page::DrawingOptions(Some("mm"))));
    let options = GuiDrawingImport {
        unit: Some("mm"),
        joins_ends: true,
        relates_curves: true,
        parametric: false,
    };
    ask(&mut rt, Ask::ImportDrawing(options));
    assert_eq!((page(&rt), rt.status_message()), (None, "Ready"));
    assert_eq!(
        needed(&mut rt),
        Some(before + 5),
        "a corner with a right angle"
    );
    rt.run_command_or_status("Edit.Undo");
    frame(&mut rt);
    assert_eq!(needed(&mut rt).unwrap_or_default(), before);
}

#[test]
fn a_refused_file_keeps_the_window_for_a_correction() {
    let _lease = crate::test_context::acquire();
    let mut rt = with_file("/points/a.xlsx", "0,0");
    rt.start_command("Sketch.ImportPoints")
        .expect("the command");
    let points = Ask::ImportPoints {
        path: "/points/a.xlsx".into(),
        form: GuiPointForm::Lines,
    };
    ask(&mut rt, points);
    assert!(refusal(&rt).is_some_and(|text| text.contains("expected a workbook")));
    ask(&mut rt, Ask::CloseRefusal);
    assert_eq!((page(&rt), refusal(&rt)), (Some(Page::Points), None));
    rt.escape_active_interaction();
    assert!(page(&rt).is_some(), "the window reads Escape itself");
    ask(&mut rt, Ask::Cancel);
    assert_eq!((page(&rt), rt.status_message()), (None, "Ready"));
}

#[test]
fn the_import_needs_an_open_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.finish_active_sketch_shell_action();
    let refused = rt.start_command("Sketch.ImportPoints").unwrap_err();
    assert!(refused.contains("expected an open 2D sketch"), "{refused}");
}
