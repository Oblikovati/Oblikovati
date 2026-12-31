// SPDX-License-Identifier: GPL-2.0-only
//! Hide Others and Show All in the menu of the open sketch (#4430).

use super::super::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_box},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::METHOD_SKETCH_EDIT;
use oblikovati_gui::GuiShellAction;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// The number of triangles in the view, and if the browser shows the model as hidden.
fn view(rt: &Runtime) -> (usize, bool) {
    let dim = rt.build_frame_commands().only_sketch_shown;
    (rt.current_scene.triangles.len(), dim)
}

fn show_only(rt: &mut Runtime, only: bool) {
    rt.handle_shell_action(&GuiShellAction::ShowOnlySketch(only));
    frame(rt);
}

fn enabled_rows(rt: &Runtime) -> [bool; 2] {
    rt.only_sketch_rows().map(|row| row.enabled)
}

fn over_sketch() -> Runtime {
    let mut rt = runtime_over_box();
    call_wire(&mut rt, METHOD_SKETCH_EDIT, json!({"sketchIndex": 0}));
    frame(&mut rt);
    rt
}

#[test]
fn only_the_open_sketch_stays_until_show_all() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_sketch();
    let before = view(&rt);
    let step = |rt: &Runtime| rt.workspace().active_document().unwrap().generation();
    let document = step(&rt);
    assert!(before.0 > 0 && !before.1, "{before:?}");
    assert_eq!(enabled_rows(&rt), [true, false]);
    show_only(&mut rt, true);
    assert_eq!(view(&rt), (0, true));
    assert_eq!(enabled_rows(&rt), [false, true]);
    let strokes = rt.take_sketch_overlay().flatten();
    assert!(strokes.is_some(), "the open sketch stays in the view");
    show_only(&mut rt, false);
    assert_eq!(view(&rt), before);
    assert_eq!(step(&rt), document, "the document does not change");
}

#[test]
fn the_end_of_the_sketch_shows_the_model_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = over_sketch();
    let before = view(&rt);
    show_only(&mut rt, true);
    rt.start_command("Sketch.Finish")
        .expect("finish the sketch");
    frame(&mut rt);
    assert_eq!(view(&rt), before);
    call_wire(&mut rt, METHOD_SKETCH_EDIT, json!({"sketchIndex": 0}));
    frame(&mut rt);
    assert_eq!(view(&rt), before, "a new edit starts with the full model");
}
