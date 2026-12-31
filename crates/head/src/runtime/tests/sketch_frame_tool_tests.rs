// SPDX-License-Identifier: GPL-2.0-only
//! The triad of Edit Coordinate System takes references for the origin and the axes (#4430).

use super::{
    ACCEPT, EDIT_FRAME, FINISH_FIRST, FLIP_AXIS, ORIGIN_PROMPT, START_PROMPT, origin_text,
};
use crate::runtime::{
    DesktopRuntime,
    tests::{
        call_wire,
        part_panel_picks_tests::{frame, runtime_over_box},
        sketch_tool_input_tests::open_sketch,
    },
};
use oblikovati_api::wire::METHOD_SKETCH_GET_COORDINATE_FRAME;
use oblikovati_gui::GuiShellAction;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// The command for the sketch of the box, as the browser menu starts it.
fn opened() -> Runtime {
    let mut rt = runtime_over_box();
    let document = rt.workspace.active_document_id().unwrap().raw();
    let sketch = rt.build_frame_commands().browser.unwrap().sketches[0].id;
    rt.handle_shell_action(&GuiShellAction::SelectBrowserSketch {
        document,
        sketch,
        toggle: false,
    });
    rt.start_command(EDIT_FRAME).unwrap();
    frame(&mut rt);
    rt
}

fn stored(rt: &mut Runtime) -> Value {
    call_wire(
        rt,
        METHOD_SKETCH_GET_COORDINATE_FRAME,
        json!({"sketchIndex": 0}),
    )
}

fn grip(rt: &Runtime, name: &str) -> [i32; 2] {
    let bar = rt.sketch_frame_bar().expect("the triad");
    let handle = bar.handles.iter().find(|it| it.name == name);
    handle.unwrap_or_else(|| panic!("{name}: {bar:?}")).grip
}

/// The arm in the window: to the right, and up.
fn arm(rt: &Runtime, name: &str) -> [i32; 2] {
    let ([x, y], [cx, cy]) = (grip(rt, name), grip(rt, "Sketch Origin"));
    [(x - cx).signum(), (cy - y).signum()]
}

#[test]
fn an_edge_gives_the_origin_and_ok_moves_the_sketch() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    assert_eq!(rt.status_message(), START_PROMPT);
    let before = grip(&rt, "Sketch Origin");
    assert!(rt.click_sketch_frame(before));
    assert_eq!(rt.status_message(), ORIGIN_PROMPT);
    // The upper right corner of the box.
    let corner = rt.view_pixel([2.0, 1.0, 0.5]).unwrap();
    assert!(rt.click_sketch_frame(corner));
    let after = grip(&rt, "Sketch Origin");
    assert!(
        after[0] > before[0] && after[1] < before[1],
        "{before:?} {after:?}"
    );
    assert_eq!(
        stored(&mut rt)["origin"],
        json!([0.0, 0.0, 0.0]),
        "a preview"
    );
    rt.start_command(ACCEPT).unwrap();
    assert_eq!(stored(&mut rt)["origin"], json!([2.0, 1.0, 0.5]));
    frame(&mut rt);
    assert_eq!(rt.sketch_frame_bar(), None, "the command ended");
}

#[test]
fn an_origin_axis_turns_the_triad_and_flip_turns_it_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    assert_eq!(arm(&rt, "Sketch X Axis"), [1, 0]);
    let grip = grip(&rt, "Sketch X Axis");
    assert!(rt.click_sketch_frame(grip));
    let has_flip = |rt: &Runtime| rt.sketch_frame_menu().rows[0].enabled;
    assert!(!has_flip(&rt), "no axis yet");
    rt.offer_row_to_projection("origin/axis/y")
        .unwrap()
        .unwrap();
    assert_eq!(arm(&rt, "Sketch X Axis"), [0, 1]);
    assert_eq!(arm(&rt, "Sketch Y Axis"), [-1, 0]);
    assert!(has_flip(&rt));
    rt.start_command(FLIP_AXIS).unwrap();
    assert_eq!(arm(&rt, "Sketch X Axis"), [0, -1]);
    assert_eq!(
        stored(&mut rt)["xAxis"],
        json!([1.0, 0.0, 0.0]),
        "a preview"
    );
}

#[test]
fn a_refused_axis_keeps_the_triad_and_the_values() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    let grip = grip(&rt, "Sketch X Axis");
    rt.click_sketch_frame(grip);
    let refused = rt.offer_row_to_projection("origin/axis/z").unwrap();
    assert!(refused.unwrap_err().contains("projection"));
    assert_eq!(arm(&rt, "Sketch X Axis"), [1, 0]);
    assert_eq!(rt.frame_choice("axis").as_deref(), Some(""));
    assert!(
        !rt.sketch_frame_menu().sectors[0].row.enabled,
        "nothing to accept"
    );
}

/// Cancel closed the menu only, and the triad stayed in the view (#4430).
#[test]
fn cancel_in_the_menu_ends_the_command() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened();
    assert!(rt.open_sketch_frame_menu([960, 400]));
    rt.start_command("Tool.Cancel").unwrap();
    frame(&mut rt);
    assert!(!rt.edits_sketch_frame());
    assert_eq!(rt.sketch_frame_bar(), None);
}

#[test]
fn an_open_sketch_gets_a_message_and_no_command() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.start_command(EDIT_FRAME).unwrap();
    let notice = rt.frame.sheet_notice.as_ref().expect("a message");
    assert_eq!(notice.text, FINISH_FIRST);
    assert!(!rt.edits_sketch_frame());
    assert!(
        rt.start_command(FLIP_AXIS).is_err(),
        "the command does not run"
    );
}

#[test]
fn the_origin_field_takes_each_kind_of_reference() {
    assert_eq!(origin_text("edge:0a1b"), "0a1b");
    assert_eq!(origin_text("point/7"), "point/7");
    assert_eq!(origin_text("1,2.5,0"), "1 cm, 2.5 cm, 0 cm");
}
