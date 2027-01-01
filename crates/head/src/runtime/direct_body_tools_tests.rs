// SPDX-License-Identifier: GPL-2.0-only
//! Zero Transforms on the live runtime (#4405).
use crate::runtime::DesktopRuntime;
use crate::runtime::tests::{
    call_wire,
    part_panel_picks_tests::{frame, runtime_over_box},
};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;
const COMMAND: &str = "Surface.ZeroTransforms";

/// A box from (0, 0) to (2, 1) that moved 1 mm along X.
fn moved_box() -> Runtime {
    let mut rt = runtime_over_box();
    let shift = json!({ "type": "freeDrag", "x": "1 mm" });
    let moved = json!({
        "kind": "moveBody", "args": { "bodyIndex": 0, "operations": [shift] }
    });
    call_wire(&mut rt, "features.add", moved);
    frame(&mut rt);
    rt
}

fn transform(rt: &mut Runtime) -> Value {
    call_wire(rt, "objectTransforms.get", json!({}))["transforms"][0].clone()
}

fn assert_x(rt: &mut Runtime, expected: f64) {
    let found = transform(rt);
    let x = found["translation"][0].as_f64().expect("a number");
    assert!((x - expected).abs() < 1.0e-9, "{found}, not {expected}");
}

fn click(rt: &mut Runtime, at: [f64; 3]) -> bool {
    let pixel = rt.badge_pixel(at).expect("a place in the view");
    let taken = rt.try_route_evaluation_click(pixel, false);
    frame(rt);
    taken
}

#[test]
fn a_click_changes_a_body_and_the_tool_stays_until_escape() {
    let _lease = crate::test_context::acquire();
    let mut rt = moved_box();
    rt.start_command(COMMAND).unwrap();
    frame(&mut rt);
    assert!(rt.shell.property_panel().active_spec().is_none());
    assert!(rt.status_message().starts_with("Zero Transforms: Select"));
    assert!(click(&mut rt, [1.0, 0.5, 0.5]));
    assert_x(&mut rt, 0.0);
    assert_eq!(rt.status_message(), "Zero Transforms: 1 body");
    assert!(click(&mut rt, [2.5, 0.5, 0.5]), "a click beside the body");
    assert!(rt.status_message().starts_with("Zero Transforms: Select"));
    rt.escape_active_interaction();
    assert!(!click(&mut rt, [1.0, 0.5, 0.5]));
}

#[test]
fn a_selected_body_changes_at_the_start() {
    let _lease = crate::test_context::acquire();
    let mut rt = moved_box();
    assert_x(&mut rt, 0.1);
    call_wire(
        &mut rt,
        "model.select",
        json!({ "refs": ["body/0"], "mode": "replace" }),
    );
    rt.start_command(COMMAND).unwrap();
    assert_x(&mut rt, 0.0);
    assert!(!click(&mut rt, [1.0, 0.5, 0.5]), "the tool does not wait");
}

#[test]
fn a_new_command_ends_the_tool() {
    let _lease = crate::test_context::acquire();
    let mut rt = moved_box();
    rt.start_command(COMMAND).unwrap();
    rt.start_command("Inspect.DynamicSection").unwrap();
    assert!(rt.frame.direct_body_pick.0.is_none());
}
