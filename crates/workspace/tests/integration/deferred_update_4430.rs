// SPDX-License-Identifier: GPL-2.0-only
//! Without Immediate Update, a changed parameter waits until the user updates the part (#4430).
use crate::{
    host_caller::call,
    part_harness::{TestPart, part_mm},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

fn send(part: &mut TestPart, method: &str, args: Value) -> Value {
    call(&part.host(), method, args)
}

/// A block of 20 x 10 mm; its height is the parameter `level`.
fn block() -> TestPart {
    let mut part = part_mm();
    let level = json!({"name": "level", "expression": "10 mm"});
    let _ = send(&mut part, METHOD_PARAMETERS_ADD, level);
    let _ = send(&mut part, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let size = json!({"sketchIndex": 0, "width": "20 mm", "height": "10 mm"});
    let _ = send(&mut part, METHOD_SKETCH_RECTANGLE, size);
    let args = json!({"sketchIndex": 0, "distance": "level"});
    let extrude = json!({"kind": "extrude", "args": args});
    let _ = send(&mut part, METHOD_FEATURES_ADD, extrude);
    assert_volume(&mut part, 2000.);
    part
}

fn assert_volume(part: &mut TestPart, expected: f64) {
    let found = part.body_volumes_mm3();
    let [volume] = found[..] else {
        panic!("expected one body, got {found:?}")
    };
    assert!((volume - expected).abs() < 1e-6, "{volume}: {expected}");
}

/// The body requests read the same body as the window shows.
fn height_mm(part: &mut TestPart) -> f64 {
    let range = send(part, METHOD_BODY_RANGE_BOX, json!({"precise": true}));
    let z = |corner: &str| range[corner][2].as_f64().expect("a height");
    (z("max") - z("min")) * 10.
}

fn set_level(part: &mut TestPart, expression: &str) {
    let level = json!({"name": "level", "expression": expression});
    let _ = send(part, METHOD_PARAMETERS_SET, level);
}

fn needs_update(part: &mut TestPart) -> bool {
    let reply = send(part, METHOD_DOCUMENTS_REQUIRES_UPDATE, json!({}));
    let document = part.document();
    let waits = part.workspace.waits_for_update(document);
    assert_eq!(reply["requiresUpdate"], json!(waits), "{reply}");
    waits
}

#[test]
fn a_changed_parameter_waits_for_the_update() {
    let mut part = block();
    part.workspace.set_immediate_update(false);
    set_level(&mut part, "15 mm");
    set_level(&mut part, "30 mm");
    assert_volume(&mut part, 2000.);
    assert!((height_mm(&mut part) - 10.).abs() < 1e-6);
    assert!(needs_update(&mut part));
    let _ = send(&mut part, METHOD_DOCUMENTS_UPDATE, json!({}));
    assert!(!needs_update(&mut part));
    assert_volume(&mut part, 6000.);
    assert!((height_mm(&mut part) - 30.).abs() < 1e-6);
}

#[test]
fn immediate_update_brings_the_waiting_change_into_the_model() {
    let mut part = block();
    part.workspace.set_immediate_update(false);
    set_level(&mut part, "30 mm");
    part.workspace.set_immediate_update(true);
    assert_volume(&mut part, 6000.);
    set_level(&mut part, "40 mm");
    assert_volume(&mut part, 8000.);
    assert!(!needs_update(&mut part));
}

#[test]
fn undo_of_a_waiting_change_leaves_nothing_to_update() {
    let mut part = block();
    part.workspace.set_immediate_update(false);
    set_level(&mut part, "30 mm");
    let _ = send(&mut part, METHOD_TRANSACTION_UNDO, json!({}));
    assert_volume(&mut part, 2000.);
    assert!(!needs_update(&mut part));
}
