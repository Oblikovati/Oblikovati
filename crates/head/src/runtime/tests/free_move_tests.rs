// SPDX-License-Identifier: GPL-2.0-only
//! Free Move by a drag in the viewport, and the notice before a component is suppressed (#4433).

use super::{
    assembly_panel_picks_tests::{Runtime, SECOND, placed, position, runtime_over_two_boxes},
    call_wire,
    part_panel_picks_tests::{frame, pixel_at},
};
use oblikovati_api::wire::*;
use oblikovati_gui::{GuiBrowserChoice, GuiCommandState, GuiOccurrencePath, GuiShellAction};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use serde_json::json;

const DRAG_PROMPT: &str = "Drag a component to a new location";

fn button(rt: &mut Runtime, at: [f64; 2], pressed: bool) {
    let event = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position: pixel_at(rt, at),
        modifiers: ViewportModifiers::default(),
    });
    rt.route_viewport_events(&[event]);
}

fn motion(rt: &mut Runtime, at: [f64; 2]) {
    let event = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel_at(rt, at),
        modifiers: ViewportModifiers::default(),
    });
    rt.route_viewport_events(&[event]);
}

fn start(rt: &mut Runtime) {
    rt.start_command("Assembly.FreeMove").unwrap();
    frame(rt);
}

/// The place of the second box, in millimeters so that a pixel of the drag does not count.
fn second_place(rt: &mut Runtime) -> [i64; 3] {
    let rows = placed(rt);
    position(&rows[1]).map(|value| (value * 10.0).round() as i64)
}

fn shown(rt: &mut Runtime) -> GuiCommandState {
    frame(rt);
    rt.build_frame_commands()
}

#[test]
fn a_drag_moves_the_component_in_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    start(&mut rt);
    assert_eq!(rt.status_message, DRAG_PROMPT);
    button(&mut rt, SECOND, true);
    motion(&mut rt, [4.0, 1.5]);
    motion(&mut rt, [4.0, 2.5]);
    button(&mut rt, [4.0, 2.5], false);
    assert_eq!(second_place(&mut rt), [45, 10, 0]);
    rt.handle_shell_action(&GuiShellAction::Undo);
    assert_eq!(second_place(&mut rt), [35, 0, 0]);
}

#[test]
fn escape_gives_a_drag_back_and_then_ends_the_command() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    start(&mut rt);
    button(&mut rt, SECOND, true);
    motion(&mut rt, [4.0, 2.5]);
    rt.escape_active_interaction();
    assert_eq!(second_place(&mut rt), [35, 0, 0]);
    assert!(shown(&mut rt).free_move_active);
    rt.escape_active_interaction();
    assert!(!shown(&mut rt).free_move_active);
    assert_eq!(rt.status_message, "Ready");
}

#[test]
fn another_command_gives_an_open_drag_back() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    start(&mut rt);
    button(&mut rt, SECOND, true);
    motion(&mut rt, [4.0, 2.5]);
    rt.start_command("Assembly.Mirror").unwrap();
    assert_eq!(second_place(&mut rt), [35, 0, 0]);
    assert!(!shown(&mut rt).free_move_active);
}

#[test]
fn a_grounded_component_does_not_move() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    let second = placed(&mut rt)[1]["id"].clone();
    let args = json!({"id": second, "grounded": true});
    call_wire(&mut rt, METHOD_ASSEMBLY_GROUND, args);
    start(&mut rt);
    button(&mut rt, SECOND, true);
    motion(&mut rt, [4.0, 2.5]);
    assert_eq!(rt.status_message, "Cannot drag ground component");
    assert_eq!(second_place(&mut rt), [35, 0, 0]);
}

#[test]
fn a_band_goes_to_each_component_with_a_relationship() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    start(&mut rt);
    button(&mut rt, SECOND, true);
    assert!(shown(&mut rt).gizmo_lines.is_empty());
    button(&mut rt, SECOND, false);
    let plane = |occurrence| json!({"occurrence": occurrence, "entity": "XY Plane"});
    let args = json!({"a": plane(1), "b": plane(2)});
    call_wire(&mut rt, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, args);
    button(&mut rt, SECOND, true);
    motion(&mut rt, [3.5, 1.5]);
    assert_eq!(shown(&mut rt).gizmo_lines.len(), 1);
}

fn suppress(rt: &mut Runtime, path: &GuiOccurrencePath, suppressed: bool) {
    let document = rt.workspace().active_document_id().unwrap().raw();
    let path = path.clone();
    let choice = GuiBrowserChoice::SetOccurrenceSuppressed { path, suppressed };
    rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
}

fn is_suppressed(rt: &mut Runtime) -> bool {
    placed(rt)[1]["suppressed"] == json!(true)
}

#[test]
fn a_component_is_suppressed_after_the_notice_is_accepted() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    let path = shown(&mut rt).browser.unwrap().occurrences[1].path.clone();
    for (accepted, expected) in [(false, false), (true, true)] {
        suppress(&mut rt, &path, true);
        assert!(shown(&mut rt).suppression_notice);
        assert!(!is_suppressed(&mut rt));
        rt.handle_shell_action(&GuiShellAction::AnswerSuppression(accepted));
        assert!(!shown(&mut rt).suppression_notice);
        assert_eq!(is_suppressed(&mut rt), expected);
    }
}

/// The second box covers x 25..35 mm, and the first one ends at 20 mm.
#[test]
fn a_contact_set_stops_the_dragged_component() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_two_boxes();
    call_wire(&mut rt, METHOD_CONTACT_SETS_CREATE, json!({"name": "Stop"}));
    for occurrence in [1, 2] {
        let member = json!({"set": 1, "occurrence": occurrence});
        call_wire(&mut rt, METHOD_CONTACT_SETS_ADD_MEMBER, member);
    }
    let on = json!({"enabled": true});
    call_wire(&mut rt, METHOD_CONTACT_SOLVER_SET_ENABLED, on);
    start(&mut rt);
    button(&mut rt, SECOND, true);
    motion(&mut rt, [1.0, 1.5]);
    frame(&mut rt);
    assert!(
        rt.status_message
            .ends_with("a contact set stops the component"),
        "{}",
        rt.status_message
    );
    button(&mut rt, [1.0, 1.5], false);
    assert_eq!(second_place(&mut rt), [30, 0, 0]);
}
