// SPDX-License-Identifier: GPL-2.0-only
//! The tools that measure, on the live runtime (#4405).
use crate::runtime::DesktopRuntime;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{change, frame, runtime_over_rectangle},
};
use oblikovati_command_core::PanelValue;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const DISTANCE: &str = "Inspect.MeasureDistance";

fn runtime_with_line() -> Runtime {
    let mut rt = runtime_over_rectangle();
    let args = json!({ "shape": "line", "points": [[0, 0, 0], [1, 0, 0]] });
    let add = json!({ "kind": "keypointCurve", "args": args });
    call_wire(&mut rt, "features.add", add);
    frame(&mut rt);
    rt
}

fn click(rt: &mut Runtime, at: [f64; 3]) {
    let pixel = rt.badge_pixel(at).expect("a place in the view");
    assert!(rt.try_route_locator_click(pixel));
    frame(rt);
}

fn labels(rt: &Runtime) -> Vec<String> {
    let lines = rt.build_frame_commands().gizmo_lines.into_iter();
    let labels = lines.map(|(_, _, label)| label);
    labels.filter(|label| !label.is_empty()).collect()
}

fn measured() -> Runtime {
    let mut rt = runtime_with_line();
    rt.start_command(DISTANCE).unwrap();
    assert_eq!(rt.status_message(), "Select the first point");
    click(&mut rt, [0.0; 3]);
    assert_eq!(rt.status_message(), "Select the second point");
    click(&mut rt, [1.0, 0.0, 0.0]);
    rt
}

fn step(rt: &mut Runtime, redo: bool) {
    let part = rt.workspace().active_document_id().unwrap();
    let done = if redo {
        rt.workspace.redo(part)
    } else {
        rt.workspace.undo(part)
    };
    done.unwrap();
    frame(rt);
}

#[test]
fn two_clicks_measure_and_the_prefix_changes_the_label_at_once() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    assert_eq!(labels(&rt), ["10 mm"]);
    change(&mut rt, "prefix", PanelValue::Toggle(true));
    frame(&mut rt);
    assert_eq!(labels(&rt), ["Distance: 10 mm"]);
    assert!(rt.commit_head_owned_contextual_panel(false));
    frame(&mut rt);
    assert_eq!(labels(&rt), ["Distance: 10 mm"], "OK keeps the value");
}

/// The line of a click beside the middle of the view is not parallel to the view.
#[test]
fn a_projected_length_uses_the_direction_of_the_view() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    rt.start_command(DISTANCE).unwrap();
    change(&mut rt, "mode", PanelValue::Choice("Projected".into()));
    for at in [[0.0; 3], [1.0, 0.0, 0.0]] {
        click(&mut rt, at);
    }
    let camera = &rt.current_camera;
    let view: Vec<f64> = (0..3).map(|i| camera.target[i] - camera.eye[i]).collect();
    let length = view.iter().map(|part| part * part).sum::<f64>().sqrt();
    let expected = 10.0 * (1.0 - (view[0] / length).powi(2)).sqrt();
    let label = labels(&rt).remove(0);
    let shown: f64 = label.trim_end_matches(" mm").parse().unwrap();
    assert!((shown - expected).abs() < 0.01, "{label}, not {expected}");
}

#[test]
fn a_new_locator_is_one_step_of_the_history() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    step(&mut rt, false);
    assert!(labels(&rt).is_empty());
    step(&mut rt, true);
    assert_eq!(labels(&rt), ["10 mm"]);
}

#[test]
fn cancel_removes_the_new_value() {
    let _lease = crate::test_context::acquire();
    let mut rt = measured();
    assert!(rt.cancel_head_contextual_panel());
    frame(&mut rt);
    assert!(labels(&rt).is_empty());
}

#[test]
fn a_tool_without_options_opens_no_panel_and_escape_ends_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_with_line();
    rt.start_command("Inspect.MeasureRadius").unwrap();
    assert!(!rt.locator_panel_is_open());
    assert!(
        rt.status_message()
            .starts_with("Select curve to get radius")
    );
    click(&mut rt, [0.5, 0.0, 0.0]);
    assert_eq!(labels(&rt), ["infinity"]);
    assert!(rt.end_locator_tool());
    frame(&mut rt);
    assert_eq!(labels(&rt), ["infinity"]);
}
