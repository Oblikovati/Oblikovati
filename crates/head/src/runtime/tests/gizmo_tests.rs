// SPDX-License-Identifier: GPL-2.0-only
//! The user drags the triad of an add-in in the view, and a toolbar follows its point (#4423).

use super::call_wire;
use crate::runtime::DesktopRuntime;
use oblikovati_api::{
    types::{MINI_TOOLBAR_BUTTON, ORTHOGRAPHIC_PROJECTION, PERSPECTIVE_PROJECTION},
    wire::*,
};
use oblikovati_gui::{GuiCommandState, GuiShellAction, ShellDockEdge};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const CENTER: [i32; 2] = [640, 400];

fn frame(rt: &mut Runtime) -> Vec<String> {
    let output = rt.step_frame([1280, 800], [1.0, 1.0], 1.0 / 60.0).unwrap();
    let widgets = output.accessible_widgets.into_iter();
    widgets.map(|widget| widget.label).collect()
}

/// An empty part, seen from above.
fn runtime_from_above() -> Runtime {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    let part = json!({"type": "part", "name": "Seen"});
    call_wire(&mut rt, METHOD_DOCUMENTS_CREATE, part);
    let view = json!({
        "eye": [0, 0, 20], "target": [0, 0, 0], "up": [0, 1, 0], "fov": 0.5,
        "projection": ORTHOGRAPHIC_PROJECTION.0,
    });
    frame(&mut rt);
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, view);
    frame(&mut rt);
    rt
}

fn motion(position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Motion {
        position,
        modifiers: ViewportModifiers::default(),
    })
}

fn left(pressed: bool, position: [i32; 2]) -> ViewportEvent {
    ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers: ViewportModifiers::default(),
    })
}

fn show_triad(rt: &mut Runtime) {
    let triad = json!({"triad": {"position": [0, 0, 0], "allowed": [1], "visible": true}});
    call_wire(rt, METHOD_TRIAD_SHOW, triad);
    frame(rt);
    rt.workspace.take_addin_events();
}

fn phases(rt: &mut Runtime) -> Vec<Value> {
    let events = rt.workspace.take_addin_events().into_iter();
    let drags = events.filter(|event| event["type"] == EVENT_TRIAD_DRAG);
    drags.map(|event| event["phase"].clone()).collect()
}

fn x_of(rt: &mut Runtime) -> f64 {
    let triad = call_wire(rt, METHOD_TRIAD_GET, json!({}));
    triad["position"][0].as_f64().unwrap()
}

#[test]
fn a_drag_of_the_axis_moves_the_triad_with_the_pointer() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_from_above();
    show_triad(&mut rt);
    let mut commands = GuiCommandState::default();
    rt.apply_gizmo_lines(&mut commands);
    let (ends, ..) = &commands.gizmo_lines[0];
    let length = ends[1][0] - ends[0][0];
    assert!((89..=91).contains(&length), "{ends:?}");

    let tip = [CENTER[0] + 85, CENTER[1]];
    let away = [tip[0] + 100, tip[1] + 60];
    rt.route_viewport_events(&[motion(tip)]);
    let to_gui = rt.route_viewport_events(&[left(true, tip), motion(away)]);
    assert!(
        to_gui.is_empty(),
        "the panels do not get the drag: {to_gui:?}"
    );
    rt.route_viewport_events(&[left(false, away)]);
    assert_eq!(phases(&mut rt), ["start", "move", "end"]);
    let pixel = rt.pixel_scale().unwrap().at([0.; 3]);
    assert!(
        (x_of(&mut rt) - 100. * pixel).abs() < pixel,
        "{}",
        x_of(&mut rt)
    );
}

#[test]
fn a_window_without_focus_ends_the_drag() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_from_above();
    show_triad(&mut rt);
    let tip = [CENTER[0] + 85, CENTER[1]];
    rt.route_viewport_events(&[left(true, tip), ViewportEvent::Focus(false)]);
    rt.route_viewport_events(&[motion([700, 500])]);
    assert_eq!(phases(&mut rt), ["start", "end"]);
}

#[test]
fn a_toolbar_shows_at_its_point_and_not_behind_the_viewer() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_from_above();
    let toolbar = json!({"toolbar": {
        "id": "t", "visible": true, "title": "Offset", "anchor": [0, 0, 0],
        "controls": [{"id": "go", "kind": MINI_TOOLBAR_BUTTON, "label": "Follow me"}],
    }});
    call_wire(&mut rt, METHOD_MINI_TOOLBAR_SET, toolbar);
    frame(&mut rt);
    assert!(frame(&mut rt).iter().any(|label| label == "Follow me"));
    let behind = json!({
        "eye": [0, 0, 20], "target": [0, 0, 40], "up": [0, 1, 0], "fov": 0.5,
        "projection": PERSPECTIVE_PROJECTION.0,
    });
    call_wire(&mut rt, METHOD_VIEW_SET_CAMERA, behind);
    frame(&mut rt);
    assert!(!frame(&mut rt).iter().any(|label| label == "Follow me"));
}

#[test]
fn the_model_browser_goes_to_the_chosen_edge() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_from_above();
    for (edge, right) in [(ShellDockEdge::Right, true), (ShellDockEdge::Left, false)] {
        rt.shell.dock_model_browser(edge);
        for _ in 0..3 {
            frame(&mut rt);
        }
        let output = rt.step_frame([1280, 800], [1.0, 1.0], 1.0 / 60.0).unwrap();
        let mut widgets = output.accessible_widgets.iter();
        let row = widgets.find(|widget| widget.label.starts_with("Origin"));
        let model = row.expect("a row of the Model browser");
        assert_eq!(model.bounds[0] > 640., right, "{edge:?} {:?}", model.bounds);
    }
}

#[test]
fn a_row_of_a_context_menu_runs_the_command_of_the_addin() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_from_above();
    let command = json!({"id": "cam.mill", "displayName": "Mill"});
    call_wire(&mut rt, METHOD_COMMANDS_CREATE, command);
    let item = json!({"label": "Mill", "commandId": "cam.mill"});
    let menu = json!({"addin": "cam", "kind": "body", "items": [item]});
    call_wire(&mut rt, METHOD_UI_SET_CONTEXT_MENU, menu);
    let mut commands = GuiCommandState::default();
    rt.apply_addin_menu(&mut commands);
    let (_, row) = commands.addin_menu_rows.remove(0);
    rt.workspace.take_addin_events();
    rt.handle_shell_action(&GuiShellAction::RunAddInRow(row.command_id));
    let events = rt.workspace.take_addin_events();
    assert!(
        events.iter().any(|event| event["command"] == "cam.mill"),
        "{events:?}"
    );
}
