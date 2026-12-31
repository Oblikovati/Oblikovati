// SPDX-License-Identifier: GPL-2.0-only
//! The commands that hide and show bodies on the live runtime (#4405).
use super::{
    call_wire,
    part_panel_picks_tests::{change, click_at, frame, runtime_over_box},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::METHOD_FEATURES_ADD;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// The box is body 0, and the line beside it is body 1.
fn box_and_line() -> Runtime {
    let mut rt = runtime_over_box();
    let args = json!({"shape": "line", "points": [[0.0, -0.5, 0.0], [2.0, -0.5, 0.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    frame(&mut rt);
    rt
}

fn run(rt: &mut Runtime, command: &str) {
    rt.start_command(command).unwrap();
    frame(rt);
}

fn visible(rt: &mut Runtime) -> Vec<bool> {
    let bodies = rt.active_body_rows().unwrap();
    bodies.iter().map(|body| body.visible).collect()
}

#[test]
fn a_picked_curve_becomes_invisible_and_visible_again() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    let refused = rt.start_command("View.Invisible").unwrap_err();
    assert!(refused.contains("expected a picked"), "{refused}");
    click_at(&mut rt, [1.0, -0.5]);
    run(&mut rt, "View.Invisible");
    assert_eq!(visible(&mut rt), [true, false]);
    assert!(rt.selected_model_items().is_empty(), "no outline stays");
    run(&mut rt, "View.Visible");
    assert_eq!(visible(&mut rt), [true, true]);
}

#[test]
fn hide_unselected_keeps_the_picked_body_and_toggle_swaps_the_bodies() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    click_at(&mut rt, [1.0, -0.5]);
    run(&mut rt, "View.HideUnselected");
    assert_eq!(visible(&mut rt), [false, true]);
    run(&mut rt, "View.ToggleVisibility");
    assert_eq!(visible(&mut rt), [true, false]);
    run(&mut rt, "edit.undo");
    assert_eq!(visible(&mut rt), [false, true], "one undo step");
}

#[test]
fn the_scope_of_visible_is_a_choice_in_its_panel() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    run(&mut rt, "View.Visible");
    click_at(&mut rt, [1.0, -0.5]);
    run(&mut rt, "View.Invisible");
    change(&mut rt, "scope", PanelValue::Choice("All".into()));
    let ok = DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok);
    rt.handle_gui_event(&ok);
    assert_eq!(visible(&mut rt), [true, true]);
    assert!(rt.shell.property_panel().active_spec().is_none());
}

#[path = "only_sketch_tests.rs"]
mod only_sketch_tests;
