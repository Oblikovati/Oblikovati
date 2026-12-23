// SPDX-License-Identifier: GPL-2.0-only
//! The triad and the handles of the add-ins: the pointer moves them, and the add-in hears each
//! step (#4423).

use crate::host_caller::{call, call_err};
use crate::seq_guids::SeqGuids;
use oblikovati_api::{
    types::{OverlayColorRole, Point, ThemeToken, Vector},
    wire::*,
};
use oblikovati_workspace::{GraphicsColors, MemoryDocumentFiles, Workspace, WorkspaceHost};
use serde_json::{Value, json};

type Files = Workspace<MemoryDocumentFiles>;

/// The size of a pixel: an axis of the triad is 90 pixels and thus 0.9 long.
const PIXEL: f64 = 0.01;

struct NoColors;

impl GraphicsColors for NoColors {
    fn token(&self, _: &ThemeToken) -> Option<[f32; 4]> {
        None
    }
    fn role(&self, _: &OverlayColorRole) -> Option<[f32; 4]> {
        None
    }
    fn colormap(&self, _: &str, _: f32) -> Option<[f32; 4]> {
        None
    }
}

fn session() -> Files {
    Files::new(MemoryDocumentFiles::default())
}

fn ask(ws: &mut Files, method: &str, args: Value) -> Value {
    let mut guids = SeqGuids::default();
    call(&WorkspaceHost::new(ws, &mut guids, "test"), method, args)
}

/// A view line that looks down on the point `[x, y]`.
fn over(x: f64, y: f64) -> DragContext {
    DragContext {
        ray_origin: Point { x, y, z: 10. },
        ray_dir: Vector {
            x: 0.,
            y: 0.,
            z: -1.,
        },
        ..Default::default()
    }
}

fn last_event(ws: &mut Files) -> Value {
    ws.take_addin_events().pop().expect("an event")
}

fn numbers(value: &Value) -> Vec<f64> {
    let cells = value.as_array().unwrap();
    cells.iter().map(|cell| cell.as_f64().unwrap()).collect()
}

fn near(value: &Value, expected: &[f64]) {
    let found = numbers(value);
    let close = found
        .iter()
        .zip(expected)
        .all(|(a, b)| (a - b).abs() < PIXEL * PIXEL);
    assert!(
        close && found.len() == expected.len(),
        "{found:?} {expected:?}"
    );
}

#[test]
fn an_axis_moves_the_triad_only_along_itself() {
    let mut ws = session();
    let triad = json!({"triad": {"position": [1, 2, 0], "visible": true}});
    ask(&mut ws, METHOD_TRIAD_SHOW, triad);
    let pixel = |_: [f64; 3]| PIXEL;
    assert!(ws.hover_gizmo(&over(1.9, 2.), &pixel));
    let hovered = last_event(&mut ws);
    assert_eq!(
        (&hovered["segment"], &hovered["hovered"]),
        (&json!(1), &json!(true))
    );
    assert!(ws.press_gizmo(&over(1.9, 2.), &pixel));
    assert_eq!(last_event(&mut ws)["phase"], "start");
    assert!(ws.drag_gizmo(&over(4.9, 7.), false));
    let moved = last_event(&mut ws);
    assert_eq!(
        (&moved["type"], &moved["moveType"]),
        (&json!(EVENT_TRIAD_DRAG), &json!(0))
    );
    let shift = [
        1., 0., 0., 3., 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    near(&moved["delta"], &shift);
    assert!(ws.drag_gizmo(&over(4.9, 7.), true));
    assert_eq!(last_event(&mut ws)["phase"], "end");
    assert!(!ws.drag_gizmo(&over(5., 7.), true), "the gesture is over");
    near(
        &ask(&mut ws, METHOD_TRIAD_GET, json!({}))["position"],
        &[4., 2., 0.],
    );
}

#[test]
fn a_ring_turns_about_its_axis_and_keeps_the_position() {
    let mut ws = session();
    let triad = json!({"triad": {"position": [1, 0, 0], "allowed": [9], "visible": true}});
    ask(&mut ws, METHOD_TRIAD_SHOW, triad);
    let pixel = |_: [f64; 3]| PIXEL;
    assert!(
        !ws.hover_gizmo(&over(1.9, 0.), &pixel),
        "the X axis is not allowed"
    );
    assert!(ws.press_gizmo(&over(1.675, 0.), &pixel));
    ws.drag_gizmo(&over(1., 5.), true);
    let turned = last_event(&mut ws);
    assert_eq!(turned["moveType"], 2);
    let quarter = [
        0., -1., 0., 1., 1., 0., 0., -1., 0., 0., 1., 0., 0., 0., 0., 1.,
    ];
    near(&turned["delta"], &quarter);
    near(
        &ask(&mut ws, METHOD_TRIAD_GET, json!({}))["position"],
        &[1., 0., 0.],
    );
}

#[test]
fn an_axis_that_points_at_the_viewer_does_not_jump() {
    let mut ws = session();
    let triad = json!({"triad": {"position": [0, 0, 0], "allowed": [3], "visible": true}});
    ask(&mut ws, METHOD_TRIAD_SHOW, triad);
    assert!(ws.press_gizmo(&over(0., 0.), &|_| PIXEL));
    ws.drag_gizmo(&over(3., 0.), true);
    near(
        &ask(&mut ws, METHOD_TRIAD_GET, json!({}))["position"],
        &[0., 0., 0.],
    );
}

#[test]
fn a_handle_moves_in_the_plane_of_the_view() {
    let mut ws = session();
    let handle = json!({"id": "tip", "position": [2, 0, 1], "label": "Depth", "radiusPx": 20});
    ask(
        &mut ws,
        METHOD_MANIPULATORS_SET,
        json!({"id": "g", "handles": [handle]}),
    );
    let strokes = ws.gizmo_strokes(&|_| PIXEL, &NoColors);
    assert!(
        strokes
            .iter()
            .any(|(points, _, name)| name == "Depth" && points[0] == [2., 0., 1.])
    );
    assert!(!ws.press_gizmo(&over(2.3, 0.), &|_| PIXEL));
    assert!(ws.press_gizmo(&over(2.15, 0.), &|_| PIXEL));
    ws.drag_gizmo(&over(3.15, 4.), true);
    let moved = last_event(&mut ws);
    assert_eq!(
        (&moved["gizmo"], &moved["handle"]),
        (&json!("g"), &json!("tip"))
    );
    near(&moved["position"], &[3., 4., 1.]);
    ask(&mut ws, METHOD_MANIPULATORS_REMOVE, json!({"id": "g"}));
    assert!(ws.gizmo_strokes(&|_| PIXEL, &NoColors).is_empty());
}

#[test]
fn a_gizmo_snaps_to_a_work_point() {
    let mut ws = session();
    ask(
        &mut ws,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "P"}),
    );
    let point = json!({"kind": "position", "at": [3, 3, 0]});
    ask(&mut ws, METHOD_WORK_POINTS_CREATE, point);
    let triad = json!({"triad": {"position": [1, 1, 0], "allowed": [0], "visible": true}});
    ask(&mut ws, METHOD_TRIAD_SHOW, triad);
    assert!(ws.press_gizmo(&over(1., 1.), &|_| PIXEL));
    ws.drag_gizmo(&over(3.05, 3.02), true);
    assert_eq!(last_event(&mut ws)["context"]["inference"], 1);
    near(
        &ask(&mut ws, METHOD_TRIAD_GET, json!({}))["position"],
        &[3., 3., 0.],
    );
}

#[test]
fn a_gizmo_without_a_name_or_with_a_wrong_segment_is_refused() {
    let mut ws = session();
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let unnamed = json!({"id": "g", "handles": [{"id": "", "position": [0, 0, 0]}]});
    assert!(call_err(&host, METHOD_MANIPULATORS_SET, unnamed).contains("\"g\""));
    let wrong = json!({"triad": {"position": [0, 0, 0], "allowed": [10], "visible": true}});
    assert!(call_err(&host, METHOD_TRIAD_SHOW, wrong).contains("segment 10"));
}

#[test]
fn a_context_menu_keeps_the_rows_until_the_addin_clears_them() {
    let mut ws = session();
    let item = json!({"label": "Mill", "commandId": "cam.mill"});
    let menu = json!({"addin": "cam", "kind": "body", "items": [item]});
    ask(&mut ws, METHOD_UI_SET_CONTEXT_MENU, menu.clone());
    ask(&mut ws, METHOD_UI_SET_CONTEXT_MENU, menu);
    let every = json!({"addin": "cam", "kind": "", "items": [item]});
    ask(&mut ws, METHOD_UI_SET_CONTEXT_MENU, every);
    let kinds = |ws: &Files| ws.context_menu_rows().into_iter().map(|(kind, _)| kind);
    assert_eq!(kinds(&ws).collect::<Vec<_>>(), ["", "body"]);
    let none = json!({"addin": "cam", "kind": "", "items": []});
    ask(&mut ws, METHOD_UI_SET_CONTEXT_MENU, none);
    assert_eq!(kinds(&ws).collect::<Vec<_>>(), ["body"]);
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "test");
    let unnamed =
        json!({"addin": "cam", "kind": "body", "items": [{"label": "", "commandId": "x"}]});
    assert!(call_err(&host, METHOD_UI_SET_CONTEXT_MENU, unnamed).contains("expected"));
    let unknown = json!({"addin": "cam", "kind": "face", "items": []});
    assert!(call_err(&host, METHOD_UI_SET_CONTEXT_MENU, unknown).contains("\"face\""));
}
