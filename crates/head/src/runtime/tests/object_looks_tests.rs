// SPDX-License-Identifier: GPL-2.0-only
//! Bounding Box, Transparency, and Draw Style on the live runtime (#4405).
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

fn run(rt: &mut Runtime, command: &str) {
    rt.start_command(command).unwrap();
    frame(rt);
}

/// Enter `value` in the panel of `command`, and accept it.
fn set(rt: &mut Runtime, command: &str, value: &str) {
    run(rt, command);
    change(rt, "value", PanelValue::Text(value.into()));
    rt.handle_gui_event(&DeclarativeGuiEvent::PropertyPanel(PropertyPanelEvent::Ok));
    frame(rt);
}

/// The user interface takes the parts of one click in more than one frame.
fn click_and_settle(rt: &mut Runtime, at: [f64; 2]) {
    click_at(rt, at);
    frame(rt);
    frame(rt);
}

fn opacities(rt: &Runtime) -> Vec<f32> {
    let triangles = rt.current_scene().triangles.iter();
    triangles.map(|triangle| triangle.color[3]).collect()
}

#[test]
fn a_boxed_body_shows_and_takes_clicks_only_at_the_lines_of_its_box() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    assert!(rt.start_command("View.BoundingBox").is_err(), "no pick");
    click_and_settle(&mut rt, [1.0, 0.5]);
    run(&mut rt, "View.BoundingBox");
    assert!(rt.current_scene().triangles.is_empty());
    rt.clear_model_items();
    click_and_settle(&mut rt, [1.0, 0.5]);
    assert!(rt.selected_model_items().is_empty(), "inside the box");
    click_and_settle(&mut rt, [0.0, 0.7]);
    assert_eq!(rt.selected_model_items(), ["body/0"]);
    let lines = rt.take_work_overlay().expect("a new overlay").lines;
    assert!(lines.len() >= 12, "{} lines", lines.len());
    run(&mut rt, "View.BoundingBox");
    assert!(!rt.current_scene().triangles.is_empty(), "as usual again");
}

#[test]
fn the_transparency_changes_the_faces_and_a_wrong_number_is_refused() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    set(&mut rt, "View.Transparency", "50");
    assert!(opacities(&rt).iter().all(|opacity| *opacity == 0.5));
    set(&mut rt, "View.Transparency", "120");
    assert!(rt.status_message.contains("expected a number"));
    assert!(rt.shell.property_panel().active_spec().is_some());
    set(&mut rt, "View.Transparency", "100");
    assert!(opacities(&rt).is_empty());
}

#[test]
fn a_click_goes_through_a_clear_face_to_the_curve_behind_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let args = json!({"shape": "line", "points": [[0.5, 0.5, -1.0], [1.5, 0.5, -1.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    frame(&mut rt);
    click_and_settle(&mut rt, [1.0, 0.5]);
    assert!(rt.selected_model_items()[0].starts_with("face:"));
    set(&mut rt, "View.Transparency", "100");
    click_and_settle(&mut rt, [1.0, 0.5]);
    assert_eq!(rt.selected_model_items(), ["body/1"]);
    click_and_settle(&mut rt, [1.0, 0.8]);
    assert!(rt.selected_model_items().is_empty(), "only a clear face");
}

#[test]
fn the_draw_style_changes_the_width_of_the_curves() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    let args = json!({"shape": "line", "points": [[0.0, -0.5, 0.0], [2.0, -0.5, 0.0]]});
    let line = json!({"kind": "keypointCurve", "args": args});
    call_wire(&mut rt, METHOD_FEATURES_ADD, line);
    set(&mut rt, "View.DrawStyle", "4");
    let lines = rt.take_work_overlay().expect("a new overlay").lines;
    let widths: Vec<_> = lines.iter().map(|line| line.width).collect();
    assert_eq!(widths, [4.0]);
}
