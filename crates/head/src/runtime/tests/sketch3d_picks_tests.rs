// SPDX-License-Identifier: GPL-2.0-only
//! Clicks in the viewport for the 3D sketch tools (#4308).
//!
//! The view looks down on a box from (0, 0) to (2, 1) that is 0.5 cm high.

use super::{
    call_wire,
    part_panel_picks_tests::{click_at, frame, pixel_at, runtime_over_box},
};
use crate::runtime::{
    DesktopRuntime,
    sketch3d_picks::{point_facing_view, point_on_triad},
};
use oblikovati_api::wire::*;
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent, Sketch3DTriadAxis};
use oblikovati_viewport::{
    ViewRay, ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

#[path = "sketch3d_face_curve_menu_tests.rs"]
mod face_curve_menu;
#[path = "sketch3d_helix_axis_tests.rs"]
mod helix_axis_tests;
#[path = "sketch3d_helix_preview_tests.rs"]
mod helix_preview_tests;
#[path = "sketch3d_mirror_tests.rs"]
mod mirror;
#[path = "sketch3d_transform_tests.rs"]
mod transform;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
/// A click has an error of less than one pixel, which is about 0.013 cm in this view.
const PIXEL: f64 = 0.02;

fn start(rt: &mut Runtime, command: &str) {
    rt.start_command(command).expect("3D sketch command");
    frame(rt);
}

fn press_ok(rt: &mut Runtime) {
    let ok = DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok);
    rt.handle_gui_event(&ok);
}

fn entities(rt: &mut Runtime, kind: &str) -> Vec<Value> {
    let reply = call_wire(rt, METHOD_SKETCH3_D_ENTITIES, json!({"sketchIndex": 0}));
    let all = reply["entities"].as_array().cloned().unwrap_or_default();
    all.into_iter().filter(|it| it["kind"] == kind).collect()
}

fn near(at: [f64; 3], wanted: [f64; 3], limit: f64) -> bool {
    at.iter().zip(wanted).all(|(a, b)| (a - b).abs() < limit)
}

fn picks(rt: &Runtime, field: &str) -> Vec<([f64; 3], String)> {
    rt.sketch3d_panels.selector_picks(field).to_vec()
}

/// A line of the 3D sketch beside the box, from (3, -1) to (3, 2).
fn draw_line(rt: &mut Runtime) {
    start(rt, "Sketch3D.Line");
    click_at(rt, [3.0, -1.0]);
    click_at(rt, [3.0, 2.0]);
    assert_eq!(entities(rt, "line").len(), 1, "{}", rt.status_message());
}

#[test]
fn a_point_is_a_corner_of_the_model_or_a_position_at_the_depth_of_the_last_point() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.Spline");
    click_at(&mut rt, [3.0, 0.5]);
    click_at(&mut rt, [2.0, 1.0]);
    click_at(&mut rt, [3.0, 1.5]);
    let points: Vec<_> = picks(&rt, "points").iter().map(|(at, _)| *at).collect();
    assert_eq!(points.len(), 3, "{points:?}");
    assert!(near(points[0], [3.0, 0.5, 0.0], PIXEL), "{points:?}");
    assert!(near(points[1], [2.0, 1.0, 0.5], 1e-9), "{points:?}");
    assert!(near(points[2], [3.0, 1.5, 0.5], PIXEL), "{points:?}");
    let marks = rt.take_work_overlay().expect("overlay").lines;
    assert!(
        marks.iter().filter(|line| line.selected).count() >= 9,
        "a cross for each point"
    );
    let enter = ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::Enter,
        pressed: true,
        layout_key: ViewportPhysicalKey::Enter,
        command: None,
        modifiers: ViewportModifiers::default(),
    };
    rt.push_viewport_event(ViewportEvent::Input(enter));
    frame(&mut rt);
    assert_eq!(
        entities(&mut rt, "spline").len(),
        1,
        "{}",
        rt.status_message()
    );
}

#[test]
fn a_second_click_moves_the_center_of_a_circle() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.Circle");
    click_at(&mut rt, [3.0, 0.5]);
    click_at(&mut rt, [4.0, 1.5]);
    let center = picks(&rt, "points");
    assert_eq!(center.len(), 1, "{center:?}");
    assert!(near(center[0].0, [4.0, 1.5, 0.0], PIXEL), "{center:?}");
}

#[test]
fn a_dimension_takes_a_curve_of_the_sketch_and_no_edge_of_the_model() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    draw_line(&mut rt);
    start(&mut rt, "Sketch3D.Dimension");
    click_at(&mut rt, [1.0, 0.0]);
    assert!(picks(&rt, "entities").is_empty());
    assert!(
        rt.status_message().contains("no "),
        "{}",
        rt.status_message()
    );
    click_at(&mut rt, [3.0, 0.5]);
    let line = entities(&mut rt, "line")[0]["id"].clone();
    assert_eq!(picks(&rt, "entities")[0].1, format!("entity:{line}"));
    let outline = rt.take_work_overlay().expect("overlay").lines;
    assert!(
        outline.iter().any(|line| line.selected),
        "{}",
        rt.status_message()
    );
    click_at(&mut rt, [3.0, 1.0]);
    assert!(
        picks(&rt, "entities").is_empty(),
        "the second click removes it"
    );
    click_at(&mut rt, [3.0, 1.0]);
    press_ok(&mut rt);
    assert_eq!(rt.active_sketch3d_panel(), None, "{}", rt.status_message());
}

#[test]
fn include_geometry_copies_the_selected_edge_and_refuses_an_empty_selection() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.IncludeGeometry");
    press_ok(&mut rt);
    assert!(rt.active_sketch3d_panel().is_some(), "the panel stays open");
    assert!(
        rt.status_message().contains("selected 0 items"),
        "{}",
        rt.status_message()
    );
    click_at(&mut rt, [1.0, 0.0]);
    assert_eq!(included_curves(&mut rt), 1, "{}", rt.status_message());
    assert!(rt.active_sketch3d_panel().is_some(), "ready for more");
    press_ok(&mut rt);
    assert_eq!(rt.active_sketch3d_panel(), None, "{}", rt.status_message());
    assert_eq!(included_curves(&mut rt), 1);
}

#[test]
fn escape_keeps_each_edge_that_include_geometry_copied() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.IncludeGeometry");
    click_at(&mut rt, [1.0, 0.0]);
    click_at(&mut rt, [1.0, 1.0]);
    assert!(rt.cancel_sketch3d_panel());
    assert_eq!(included_curves(&mut rt), 2, "{}", rt.status_message());
    assert_eq!(rt.status_message(), "Ready");
}

fn included_curves(rt: &mut Runtime) -> usize {
    let args = json!({"sketchIndex": 0});
    let reply = call_wire(rt, METHOD_SKETCH3_D_ENTITIES, args);
    let rows = reply["entities"].as_array().expect("entities").iter();
    rows.filter(|row| row["kind"] == "includedCurve").count()
}

#[test]
fn a_curve_on_a_face_goes_through_the_clicked_positions() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.CurveOnFace");
    click_at(&mut rt, [1.0, 0.5]);
    assert!(picks(&rt, "face")[0].1.starts_with("face:"));
    click_at(&mut rt, [3.0, 0.5]);
    assert_eq!(rt.status_message(), "Fit Points: click on the target face");
    let wanted = [[0.5, 0.25, 0.5], [1.5, 0.75, 0.5]];
    for at in wanted {
        click_at(&mut rt, [at[0], at[1]]);
    }
    press_ok(&mut rt);
    let reply = call_wire(
        &mut rt,
        METHOD_SKETCH3_D_ENTITIES,
        json!({"sketchIndex": 0}),
    );
    let points = positions(&reply);
    for at in wanted {
        let found = points.iter().any(|point| near(*point, at, PIXEL));
        assert!(found, "{at:?} in {reply}");
    }
}

#[test]
fn a_double_click_ends_a_curve_on_a_face_and_the_command_stays_active() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.CurveOnFace");
    let first = "Select first point on face or vertex on face";
    assert_eq!(rt.status_message(), first);
    click_at(&mut rt, [0.5, 0.25]);
    assert_eq!(picks(&rt, "points").len(), 1, "the click on the face");
    let next = "Select next point on face, snap vertex on face or double click to end spline.";
    assert_eq!(rt.status_message(), next);
    click_at(&mut rt, [1.0, 0.75]);
    for _ in 0..2 {
        click_at(&mut rt, [1.5, 0.25]);
    }
    let [curve] = &entities(&mut rt, "onFace")[..] else {
        panic!("expected one curve: {}", rt.status_message());
    };
    assert_eq!(curve["points"].as_array().map(Vec::len), Some(3), "{curve}");
    assert_eq!(rt.status_message(), first);
    assert!(picks(&rt, "face").is_empty() && picks(&rt, "points").is_empty());
    assert!(rt.active_sketch3d_panel().is_some());
}

/// Each position of three coordinates in a reply.
fn positions(reply: &Value) -> Vec<[f64; 3]> {
    if let Ok(point) = serde_json::from_value::<[f64; 3]>(reply.clone()) {
        return vec![point];
    }
    let list = reply.as_array().into_iter().flatten();
    let fields = reply.as_object().into_iter().flat_map(|it| it.values());
    list.chain(fields).flat_map(positions).collect()
}

#[test]
fn a_drag_with_shift_moves_along_the_axis_in_model_units() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    start(&mut rt, "Sketch3D.Line");
    click_at(&mut rt, [3.0, 0.5]);
    let modifiers = ViewportModifiers {
        shift: true,
        ..Default::default()
    };
    let button = |position, pressed| ViewportInput::Button {
        button: ViewportButton::Left,
        pressed,
        position,
        modifiers,
    };
    let (from, to) = (pixel_at(&rt, [3.0, 0.5]), pixel_at(&rt, [5.0, 1.5]));
    let motion = ViewportInput::Motion {
        position: to,
        modifiers,
    };
    for input in [button(from, true), motion, button(to, false)] {
        rt.push_viewport_event(ViewportEvent::Input(input));
    }
    frame(&mut rt);
    let delta = rt.sketch3d_triad_drag().expect("drag").delta();
    assert!(near(delta, [2.0, 0.0, 0.0], PIXEL), "{delta:?}");
}

#[test]
fn a_3d_sketch_needs_a_part() {
    let _guard = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    rt.open_sketch3d_panel(
        oblikovati_gui::Sketch3DPanelKind::Point,
        oblikovati_command_core::ToolLaunchMode::Create,
    );
    rt.handle_sketch3d_viewport_pick("1,2,3", [1.0, 2.0, 3.0]);
    press_ok(&mut rt);
    assert!(
        rt.status_message().contains("needs a part"),
        "{}",
        rt.status_message()
    );
}

#[test]
fn a_free_position_is_on_the_plane_that_faces_the_view() {
    let ray = |origin, direction| ViewRay { origin, direction };
    let side = ray([9.0, 1.0, 2.0], [-1.0, 0.0, 0.0]);
    let base = [4.0, 5.0, 6.0];
    assert_eq!(point_facing_view(&side, base), Some([4.0, 1.0, 2.0]));
    let behind = ray([3.0, 1.0, 2.0], [-1.0, 0.0, 0.0]);
    assert_eq!(point_facing_view(&behind, base), None);
    use Sketch3DTriadAxis as T;
    assert_eq!(point_on_triad(&side, T::Y, base), Some([4.0, 1.0, 6.0]));
    assert_eq!(point_on_triad(&side, T::Yz, base), Some([4.0, 1.0, 2.0]));
    // The view line is parallel to the X axis and to the XY plane.
    assert_eq!(point_on_triad(&side, T::X, base), None);
    assert_eq!(point_on_triad(&side, T::Xy, base), None);
}
