// SPDX-License-Identifier: GPL-2.0-only
//! Display Control on the live runtime (#4405).
use super::{
    call_wire,
    part_panel_picks_tests::{change, click_at, frame, runtime_over_box},
};
use crate::runtime::DesktopRuntime;
use oblikovati_api::wire::{METHOD_FEATURES_ADD, METHOD_TRANSACTION_UNDO};
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// A box, and a line beside it.
fn box_and_line() -> Runtime {
    let mut rt = runtime_over_box();
    let args = json!({"shape": "line", "points": [[0.0, -0.5, 0.0], [2.0, -0.5, 0.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    frame(&mut rt);
    rt
}

/// Accept the panel with these values.
fn show(rt: &mut Runtime, scope: &str, [vertices, hulls]: [bool; 2]) {
    rt.start_command("View.DisplayControl").unwrap();
    frame(rt);
    change(rt, "Scope", PanelValue::Choice(scope.into()));
    change(rt, "CVs", PanelValue::Toggle(vertices));
    change(rt, "Hulls", PanelValue::Toggle(hulls));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(rt);
}

/// How many hull lines and control vertices the view shows.
fn shown(rt: &mut Runtime) -> [usize; 2] {
    rt.shown_hulls().unwrap().map(|lines| lines.len())
}

#[test]
fn only_the_picked_object_shows_its_hull() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    show(&mut rt, "Active", [true, true]);
    assert_eq!(rt.status_message, "Display Control: nothing selected");
    assert_eq!(shown(&mut rt), [0, 0]);
    click_at(&mut rt, [1.0, -0.5]);
    frame(&mut rt);
    show(&mut rt, "Active", [false, true]);
    let [hulls, vertices] = shown(&mut rt);
    assert_eq!((hulls, vertices), (1, 0), "a line has one hull segment");
}

#[test]
fn all_objects_show_their_vertices_in_one_undo_step() {
    let _lease = crate::test_context::acquire();
    let mut rt = box_and_line();
    drop(rt.take_work_overlay());
    show(&mut rt, "All", [true, false]);
    let [hulls, vertices] = shown(&mut rt);
    assert_eq!(hulls, 0);
    assert!(vertices > 2, "{vertices} vertices of the box and the line");
    assert!(rt.take_work_overlay().is_some(), "a new picture");
    show(&mut rt, "All", [false, false]);
    assert_eq!(shown(&mut rt), [0, 0]);
    call_wire(&mut rt, METHOD_TRANSACTION_UNDO, json!({}));
    assert_eq!(shown(&mut rt), [0, vertices]);
}
