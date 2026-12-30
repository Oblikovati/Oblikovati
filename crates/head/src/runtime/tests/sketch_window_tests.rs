// SPDX-License-Identifier: GPL-2.0-only
//! Ctrl+A and a drag from a free place select the entities of the open sketch (#4429).

use super::sketch_tool_input_tests::{Runtime, click, entities, frame, open_sketch, pixel, press};
use oblikovati_gui::GuiShellAction;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

/// Two lines, on the left and on the right of the origin, which is also an entity.
fn two_lines() -> Runtime {
    let mut rt = open_sketch();
    for ends in [[[-3.0, 0.5], [-1.0, 0.5]], [[1.0, 0.5], [3.0, 0.5]]] {
        rt.start_command("Sketch.Line").expect("line tool");
        for end in ends {
            click(&mut rt, end);
        }
        press(&mut rt, &[ViewportPhysicalKey::Escape]);
    }
    assert_eq!(entities(&mut rt, "line").len(), 2);
    rt
}

pub(super) fn button(rt: &mut Runtime, at: [f64; 2], pressed: bool) {
    let position = pixel(rt, at);
    rt.push_viewport_event(ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: ViewportModifiers::default(),
    }));
    frame(rt);
}

pub(super) fn hold(rt: &mut Runtime, from: [f64; 2], to: [f64; 2]) {
    button(rt, from, true);
    super::sketch_tool_input_tests::hover(rt, to);
}

#[test]
fn control_a_selects_all_and_delete_removes_them() {
    let _lease = crate::test_context::acquire();
    let mut rt = two_lines();
    let key = ViewportPhysicalKey::A;
    for pressed in [true, false] {
        rt.push_viewport_event(ViewportEvent::Input(ViewportInput::PhysicalKey {
            key,
            layout_key: key,
            command: None,
            pressed,
            modifiers: ViewportModifiers {
                control: true,
                ..Default::default()
            },
        }));
    }
    frame(&mut rt);
    assert_eq!(rt.status_message(), "3 sketch entities selected");
    rt.handle_shell_action(&GuiShellAction::DeleteSketchSelection);
    assert!(entities(&mut rt, "line").is_empty());
}

#[test]
fn a_drag_to_the_right_takes_complete_lines_and_a_drag_to_the_left_also_parts() {
    let _lease = crate::test_context::acquire();
    let mut rt = two_lines();
    hold(&mut rt, [-3.5, 1.5], [2.0, 0.2]);
    let window = rt
        .build_frame_commands()
        .selection_window
        .expect("a window");
    assert!(!window.crossing);
    button(&mut rt, [2.0, 0.2], false);
    assert_eq!(rt.workspace().selected_sketch_entities().len(), 1);
    assert!(rt.build_frame_commands().selection_window.is_none());
    hold(&mut rt, [2.0, 0.2], [-3.5, 1.5]);
    button(&mut rt, [-3.5, 1.5], false);
    assert_eq!(rt.workspace().selected_sketch_entities().len(), 2);
}
