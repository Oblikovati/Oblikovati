// SPDX-License-Identifier: GPL-2.0-only
//! Construction Plane and Construction Point on the live runtime (#4405).
use super::*;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_box, runtime_over_rectangle},
};
use oblikovati_gui::GuiCommandState;
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const PLANE: &str = TOOLS[0].command;
const POINT: &str = TOOLS[1].command;

fn started(mut rt: Runtime, command: &str) -> Runtime {
    rt.start_command(command).unwrap();
    frame(&mut rt);
    rt
}

fn choose(rt: &mut Runtime, creation: Creation) {
    let choice = PanelValue::Choice(creation.label().into());
    assert!(rt.edit_construction_panel(CREATION, &choice));
}

fn press(rt: &mut Runtime, at: Place) {
    let pixel = rt.badge_pixel(at).expect("a place in the view");
    assert!(rt.try_route_evaluation_click(pixel, false));
}

fn own(rt: &mut Runtime, method: &str, list: &str) -> Vec<Value> {
    let listed = call_wire(rt, method, json!({}));
    let rows = listed[list].as_array().unwrap().iter();
    rows.filter(|row| row["isOrigin"] == json!(false))
        .cloned()
        .collect()
}

fn planes(rt: &mut Runtime) -> Vec<Value> {
    own(rt, "workPlanes.list", "planes")
}

/// The axes of the only plane.
fn axes(rt: &mut Runtime) -> Frame {
    let planes = planes(rt);
    assert_eq!(planes.len(), 1, "{}", rt.status_message);
    let plane = rt.plane_axes(planes[0]["ref"].as_str().unwrap()).unwrap();
    [plane.origin, plane.x_axis, plane.y_axis]
}

fn assert_near(found: Frame, expected: Frame, tolerance: f64) {
    for (found, expected) in found.iter().zip(expected) {
        let distance = oblikovati_foundation::Vec3::dist(*found, expected);
        assert!(distance <= tolerance, "{found:?}, not {expected:?}");
    }
}

fn labels(rt: &mut Runtime) -> Vec<String> {
    frame(rt);
    let mut commands = GuiCommandState::default();
    rt.draw_shown_names(&mut commands);
    commands
        .backed_labels
        .into_iter()
        .map(|label| label.2)
        .collect()
}

const X: Place = [1.0, 0.0, 0.0];
const Y: Place = [0.0, 1.0, 0.0];

#[test]
fn a_click_makes_a_plane_parallel_to_the_view_with_its_name() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(runtime_over_rectangle(), PLANE);
    press(&mut rt, [1.5, 0.5, 0.0]);
    assert_near(axes(&mut rt), [[1.5, 0.5, 0.0], X, Y], 0.02);
    assert_eq!(labels(&mut rt), ["cplane#1"]);
    assert_eq!(planes(&mut rt)[0]["kind"], json!("view"));
    call_wire(&mut rt, "transaction.undo", json!({}));
    assert!(labels(&mut rt).is_empty());
    assert!(planes(&mut rt).is_empty(), "one step");
    call_wire(&mut rt, "transaction.redo", json!({}));
    assert_eq!(labels(&mut rt), ["cplane#1"]);
}

#[test]
fn a_hidden_plane_has_no_name_in_the_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(runtime_over_rectangle(), PLANE);
    assert_eq!(rt.submit_repl_line("10 0 0").error, "");
    assert_eq!(labels(&mut rt).len(), 1);
    let reference = planes(&mut rt)[0]["ref"].clone();
    let hide = json!({ "ref": reference, "visible": false });
    call_wire(&mut rt, "workFeatures.setVisible", hide);
    assert!(labels(&mut rt).is_empty());
}

#[test]
fn a_drag_makes_a_slice_along_the_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(runtime_over_rectangle(), PLANE);
    choose(&mut rt, Creation::Slice);
    press(&mut rt, [0.5, 0.2, 0.0]);
    assert!(planes(&mut rt).is_empty(), "the line has no end");
    let end = rt.badge_pixel([0.5, 0.9, 0.0]).unwrap();
    rt.release_evaluation(end);
    let expected = [[0.5, 0.2, 0.0], Y, [0.0, 0.0, -1.0]];
    assert_near(axes(&mut rt), expected, 0.02);
    assert_eq!(planes(&mut rt)[0]["kind"], json!("slice"));
    rt.release_evaluation(end);
    assert_eq!(planes(&mut rt).len(), 1, "no button is down");
}

#[test]
fn three_typed_points_make_a_plane_and_a_line_is_refused() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(runtime_over_rectangle(), PLANE);
    choose(&mut rt, Creation::ThreePoints);
    for line in ["0 0 10", "r 10 0 0"] {
        assert_eq!(rt.submit_repl_line(line).error, "");
    }
    assert_eq!(rt.submit_repl_line("20 0 10").error, COLLINEAR);
    assert!(planes(&mut rt).is_empty());
    assert_eq!(rt.submit_repl_line("0 0 30").error, "");
    assert_near(axes(&mut rt), [[0.0, 0.0, 1.0], X, [0.0, 0.0, 1.0]], 1e-9);
}

#[test]
fn a_surface_and_a_plane_give_their_planes() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(runtime_over_box(), PLANE);
    choose(&mut rt, Creation::Geometry);
    press(&mut rt, [1.0, 0.5, 0.5]);
    let [origin, x, y] = axes(&mut rt);
    assert!(
        (origin[2] - 0.5).abs() < 1e-9,
        "the top of the box: {origin:?}"
    );
    let normal = oblikovati_foundation::Vec3::cross(x, y);
    assert!((normal[2].abs() - 1.0).abs() < 1e-9, "{normal:?}");
}

/// A curve through the places, seen from above.
fn over_curve(points: [[f64; 3]; 4]) -> Runtime {
    let mut rt = runtime_over_rectangle();
    let args = json!({ "degree": 3, "points": points });
    let add = json!({ "kind": "cvCurve", "args": args });
    call_wire(&mut rt, "features.add", add);
    let mut rt = started(rt, PLANE);
    choose(&mut rt, Creation::Geometry);
    rt
}

#[test]
fn a_curve_gives_its_plane_only_when_it_is_planar() {
    let _lease = crate::test_context::acquire();
    let flat = [[0.0; 3], [0.5, 1.0, 0.0], [1.5, 1.0, 0.0], [2.0, 0.0, 0.0]];
    {
        let mut rt = over_curve(flat);
        press(&mut rt, [1.0, 0.75, 0.0]);
        assert_near(axes(&mut rt), [[0.0; 3], X, Y], 1e-9);
    }
    let mut bent = flat;
    bent[1][2] = 0.4;
    let mut rt = over_curve(bent);
    press(&mut rt, [1.0, 0.75, 0.0]);
    assert!(planes(&mut rt).is_empty());
    assert!(
        rt.status_message.ends_with(frames::NOT_PLANAR),
        "{}",
        rt.status_message
    );
}

#[test]
fn ok_makes_the_plane_at_the_origin_one_time() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(runtime_over_rectangle(), PLANE);
    choose(&mut rt, Creation::World);
    assert!(rt.commit_construction_panel(true));
    assert!(rt.construction_panel_is_open());
    assert!(rt.commit_construction_panel(false));
    assert!(!rt.construction_panel_is_open());
    assert_near(axes(&mut rt), [[0.0; 3], X, Y], 0.0);
}

#[test]
fn each_click_and_each_line_makes_a_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(runtime_over_box(), POINT);
    assert!(rt.status_message.contains(POINT_PROMPT));
    press(&mut rt, [1.0, 0.5, 0.5]);
    assert_eq!(rt.submit_repl_line("100 50 0").error, "");
    let points = own(&mut rt, "workPoints.list", "points");
    let names: Vec<&str> = points.iter().filter_map(|it| it["name"].as_str()).collect();
    assert_eq!(names, ["cpoint#1", "cpoint#2"]);
    let height = points[0]["position"][2].as_f64().unwrap();
    assert!((height - 0.5).abs() < 1e-9, "on the top of the box");
    assert_eq!(points[1]["position"], json!([10.0, 5.0, 0.0]));
    assert!(labels(&mut rt).is_empty(), "Show Name is off");
    rt.escape_active_interaction();
    assert!(!rt.frame.construction_tool.is_running());
}

#[test]
fn reset_sets_the_defaults_of_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(runtime_over_box(), PLANE);
    choose(&mut rt, Creation::World);
    assert!(rt.edit_construction_panel(SHOW_NAME, &PanelValue::Toggle(false)));
    assert!(rt.edit_construction_panel(RESET, &PanelValue::Toggle(true)));
    let state = &rt.frame.construction_tool;
    assert_eq!((state.creation, state.shows_name), (Creation::View, true));
    assert!(!rt.edit_construction_panel("Size", &PanelValue::Toggle(true)));
}

/// Click with a key down, as the window gives it.
fn press_with(rt: &mut Runtime, at: Place, modifiers: ViewportModifiers) {
    let position = rt.badge_pixel(at).expect("a place in the view");
    let click = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position,
        modifiers,
    });
    assert!(rt.try_route_pointer_event(&click), "{}", rt.status_message);
}

const CONTROL: ViewportModifiers = ViewportModifiers {
    control: true,
    shift: false,
    alt: false,
    super_key: false,
};
const ALT: ViewportModifiers = ViewportModifiers {
    alt: true,
    control: false,
    ..CONTROL
};

#[test]
fn control_puts_a_point_on_a_curve_and_alt_on_a_surface() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(runtime_over_box(), POINT);
    press_with(&mut rt, [0.5, 0.5, 0.5], ALT);
    press_with(&mut rt, [0.5, 0.0, 0.5], CONTROL);
    press_with(&mut rt, [0.5, 0.5, 0.5], ViewportModifiers::default());
    let points = own(&mut rt, "workPoints.list", "points");
    let kinds: Vec<&str> = points.iter().filter_map(|it| it["kind"].as_str()).collect();
    assert_eq!(kinds, ["on-surface", "on-curve", "position"]);
    assert!(points[0]["attachment"]["referenceKey"].is_string());
    let at: Place = serde_json::from_value(points[1]["position"].clone()).unwrap();
    assert!((at[0] - 0.5).abs() < 0.02 && at[1].abs() < 1e-9, "{at:?}");
}

#[test]
fn control_puts_a_point_on_a_sketch_curve_or_refuses_the_click() {
    let _lease = crate::test_context::acquire();
    let mut rt = started(runtime_over_rectangle(), POINT);
    press_with(&mut rt, [0.5, 0.5, 0.0], CONTROL);
    assert!(own(&mut rt, "workPoints.list", "points").is_empty());
    assert!(rt.status_message.contains("expected a curve"));
    press_with(&mut rt, [2.0, 0.5, 0.0], CONTROL);
    let points = own(&mut rt, "workPoints.list", "points");
    assert_eq!(points[0]["kind"], "on-curve");
    assert_eq!(points[0]["attachment"]["sketchIndex"], 0);
    let at: Place = serde_json::from_value(points[0]["position"].clone()).unwrap();
    assert!(
        (at[0] - 2.0).abs() < 1e-9 && (at[1] - 0.5).abs() < 0.02,
        "{at:?}"
    );
}

/// The box becomes lower than the point on its vertical edge.
#[test]
fn a_point_past_the_end_of_its_edge_has_the_warning_color() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let edges: Vec<String> = rt.listed_bodies().unwrap().remove(0).edge_keys.unwrap();
    let is_vertical = |rt: &mut Runtime, key: &str| {
        let lines = rt.workspace.item_outline(&format!("edge:{key}")).unwrap();
        lines.iter().all(|[a, b]| a[0] == b[0] && a[1] == b[1])
    };
    let edge = edges.into_iter().find(|key| is_vertical(&mut rt, key));
    let args = json!({ "kind": "on-curve", "attachment": { "referenceKey": edge }, "param": 0.4 });
    call_wire(&mut rt, "workPoints.create", args);
    let yellow = |rt: &mut Runtime| {
        rt.frame.work_overlay = Default::default();
        let overlay = rt.take_work_overlay().unwrap();
        let is_yellow = |line: &&oblikovati_viewport::ViewportDatumAxis| {
            line.color.r > 0.9 && line.color.g > 0.7 && line.color.b < 0.3
        };
        overlay.lines.iter().filter(is_yellow).count()
    };
    assert_eq!(yellow(&mut rt), 0);
    let part = rt.workspace.active_document().unwrap().as_part().unwrap();
    let solid = part.document().features().features()[0].id();
    let edit = json!({ "id": solid.0, "scalars": [{ "index": 0, "value": "2 mm" }] });
    call_wire(&mut rt, "features.edit", edit);
    assert!(yellow(&mut rt) > 0);
}
