// SPDX-License-Identifier: GPL-2.0-only
//! Bridge Curve in the window (#4430): it asks for two different curves and ends after one bridge.

use super::{
    call_wire,
    sketch_tool_input_tests::{Runtime, active_tool, click, entities, frame, open_sketch},
};
use oblikovati_api::wire::METHOD_SKETCH_ADD_ENTITY;
use serde_json::json;

const BRIDGE: &str = "Sketch.BridgeCurve";

/// Bridge Curve is active beside two level lines with a gap between them.
fn on_two_lines() -> Runtime {
    let mut rt = open_sketch();
    for points in [[[-3, 0], [-1, 0]], [[1, 0], [3, 0]]] {
        let line = json!({"sketchIndex": 0, "kind": "line", "points": points});
        call_wire(&mut rt, METHOD_SKETCH_ADD_ENTITY, line);
    }
    rt.start_command(BRIDGE).expect("a sketch command");
    frame(&mut rt);
    rt
}

#[test]
fn a_bridge_ends_the_command() {
    let _lease = crate::test_context::acquire();
    let mut rt = on_two_lines();
    assert_eq!(rt.status_message(), "Select first curve");
    click(&mut rt, [-1.4, 0.0]);
    assert_eq!(rt.status_message(), "Select second curve");
    click(&mut rt, [1.4, 0.0]);
    assert_eq!(rt.status_message(), "Ready");
    assert_eq!(active_tool(&rt), None);
    assert_eq!(entities(&mut rt, "controlPointSpline").len(), 1);
}

#[test]
fn the_same_curve_is_not_a_second_source() {
    let _lease = crate::test_context::acquire();
    let mut rt = on_two_lines();
    click(&mut rt, [-1.4, 0.0]);
    click(&mut rt, [-2.6, 0.0]);
    assert_eq!(rt.status_message(), "Select second curve");
    assert_eq!(active_tool(&rt).as_deref(), Some(BRIDGE));
    assert!(entities(&mut rt, "controlPointSpline").is_empty());
}
