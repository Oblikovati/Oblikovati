// SPDX-License-Identifier: GPL-2.0-only
//! Joints move components, keep their limits, and drive the components that follow (#4380, #4398).
use crate::{
    parts::block,
    wire_fixture::{WireAssembly, position},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-6,
        "{actual}, expected {expected}"
    );
}

fn on(occurrence: u64, entity: &str) -> Value {
    json!({"occurrence": occurrence, "entity": entity})
}

/// Blocks of 1 cm; component 1 is grounded at the origin.
fn blocks(others: &[[f64; 3]]) -> WireAssembly {
    let mut positions = vec![[0.0; 3]];
    positions.extend(others);
    let mut assembly = WireAssembly::with_part(block([1.0; 3]), &positions);
    assembly.document.set_occurrence_grounded(1, true).unwrap();
    assembly
}

/// Join the entity of component 1 with the same entity of component `other`.
fn join(assembly: &mut WireAssembly, method: &str, entity: &str, other: u64) -> JointInfo {
    let request = json!({"a": on(1, entity), "b": on(other, entity), "gap": 0});
    let added: AssemblyJointResult = assembly.call(method, request);
    added.joint
}

fn set_state(assembly: &mut WireAssembly, request: Value) -> JointInfo {
    let changed: AssemblyJointResult = assembly.call(METHOD_ASSEMBLY_JOINTS_SET_STATE, request);
    changed.joint
}

fn drive(assembly: &mut WireAssembly, settings: Value) -> DriveResult {
    let request = json!({"joint": 1, "settings": settings});
    assembly.call(METHOD_ASSEMBLY_DRIVE_PREVIEW, request)
}

fn driven_cells(frame: &DriveFrame, occurrence: u64) -> [f64; 16] {
    let mut rows = frame.placements.iter().flatten();
    let row = rows.find(|row| row.occurrence == occurrence);
    row.unwrap().transform.cells
}

#[test]
fn a_slider_aligns_the_component_and_measures_its_position() {
    let mut assembly = blocks(&[[4.0, 5.0, 7.0]]);
    let joint = join(
        &mut assembly,
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        "X Axis",
        2,
    );
    assert_eq!(joint.health, "healthy");
    near(joint.linear_position, 4.0);
    let [x, y, z] = position(&assembly.component(2));
    near(x, 4.0);
    near(y.hypot(z), 0.0);
    let state = set_state(&mut assembly, json!({"id": 1, "linearPosition": -2.5}));
    assert_eq!(state.linear_position, -2.5);
    near(position(&assembly.component(2))[0], -2.5);
}

#[test]
fn a_new_limit_moves_the_component_and_a_position_past_it_stays() {
    let mut assembly = blocks(&[[4.0, 0.0, 0.0]]);
    join(
        &mut assembly,
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        "X Axis",
        2,
    );
    let limits = json!({"id": 1, "limits": {
        "hasLinearMax": true, "linearMax": 3, "linearMin": 0, "angularMin": 0, "angularMax": 0,
    }});
    let changed: AssemblyJointResult = assembly.call(METHOD_ASSEMBLY_JOINTS_SET_LIMITS, limits);
    near(changed.joint.linear_position, 3.0);
    near(position(&assembly.component(2))[0], 3.0);
    // The user can put a joint past its limit, and the next solve does not bring it back (#4378).
    let state = set_state(&mut assembly, json!({"id": 1, "linearPosition": 5}));
    assert_eq!(state.linear_position, 5.0);
    let state = set_state(&mut assembly, json!({"id": 1, "protected": true}));
    assert_eq!(state.linear_position, 5.0);
    near(position(&assembly.component(2))[0], 5.0);
    let request = json!({"id": 1, "angularPosition": 1});
    let refused = assembly.refusal(METHOD_ASSEMBLY_JOINTS_SET_STATE, request);
    assert!(refused.contains("Angular"), "{refused}");
}

#[test]
fn a_locked_joint_keeps_its_place_and_has_no_freedom() {
    let mut assembly = blocks(&[[4.0, 0.0, 0.0]]);
    join(
        &mut assembly,
        METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
        "X Axis",
        2,
    );
    let turned = json!({"id": 1, "angularPosition": 2.5, "linearPosition": 1, "locked": true});
    let locked = set_state(&mut assembly, turned);
    assert_eq!(
        (locked.angular_position, locked.degrees_of_freedom),
        (2.5, 0)
    );
    let health: AssemblyHealthResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_HEALTH, json!({}));
    assert_eq!(
        (health.status.as_str(), health.degrees_of_freedom),
        ("well-constrained", 0)
    );
}

/// The scenarios "Drive a locked Slider joint" and "Modify the linear position of a locked Slider
/// joint" (#4433): a lock does not stop the position that the user asks for.
#[test]
fn a_locked_joint_goes_to_an_asked_position_and_stays_locked_there() {
    let mut assembly = blocks(&[[4.0, 0.0, 0.0]]);
    join(
        &mut assembly,
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        "X Axis",
        2,
    );
    let start = json!({"id": 1, "linearPosition": 1, "locked": true});
    let _ = set_state(&mut assembly, start);
    let settings = json!({"start": 1, "end": 2, "step": 0.5});
    let drive: DriveResult = assembly.call(
        METHOD_ASSEMBLY_DRIVE_PREVIEW,
        json!({"joint": 1, "settings": settings}),
    );
    assert_eq!(drive.frames.unwrap().len(), 3);
    let moved = set_state(&mut assembly, json!({"id": 1, "linearPosition": 2}));
    near(moved.linear_position, 2.0);
    assert!(moved.locked);
    let before = assembly.component(2).transform;
    let away = json!({"id": 2, "transform": crate::wire_fixture::at(9.0, 9.0, 9.0)});
    let held: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_TRANSFORM, away);
    for (now, old) in held.occurrence.transform.cells.iter().zip(before.cells) {
        near(*now, old);
    }
}

#[test]
fn a_locked_joint_brings_a_moved_component_back() {
    let mut assembly = blocks(&[[4.0, 0.0, 0.0]]);
    join(
        &mut assembly,
        METHOD_ASSEMBLY_JOINTS_ADD_CYLINDRICAL,
        "X Axis",
        2,
    );
    let _ = set_state(&mut assembly, json!({"id": 1, "locked": true}));
    let before = assembly.component(2).transform;
    let away = json!({"id": 2, "transform": crate::wire_fixture::at(9.0, 9.0, 9.0)});
    let moved: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_TRANSFORM, away);
    for (now, old) in moved.occurrence.transform.cells.iter().zip(before.cells) {
        near(*now, old);
    }
}

#[test]
fn a_protected_joint_refuses_a_relationship_that_takes_its_motion() {
    let mut assembly = blocks(&[[4.0, 0.0, 0.0]]);
    join(
        &mut assembly,
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        "X Axis",
        2,
    );
    let _ = set_state(&mut assembly, json!({"id": 1, "protected": true}));
    let request = json!({"a": on(1, "YZ Plane"), "b": on(2, "YZ Plane"), "offset": 4});
    let added: ConstraintResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, request);
    assert_eq!(added.constraint.health, "inconsistent");
}

#[test]
fn a_joint_cannot_have_a_lock_and_a_protection() {
    let mut assembly = blocks(&[[4.0, 0.0, 0.0]]);
    join(
        &mut assembly,
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        "X Axis",
        2,
    );
    let locked = set_state(&mut assembly, json!({"id": 1, "locked": true}));
    assert_eq!(locked.health, "healthy");
    let both = set_state(&mut assembly, json!({"id": 1, "protected": true}));
    assert_eq!(both.health, "inconsistent");
    let free = set_state(&mut assembly, json!({"id": 1, "locked": false}));
    assert_eq!(free.health, "healthy");
}

#[test]
fn a_drive_turns_the_component_and_a_gear_follows_for_more_than_one_turn() {
    let mut assembly = blocks(&[[4.0, 0.0, 0.0], [0.0, 6.0, 0.0]]);
    join(
        &mut assembly,
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        "Z Axis",
        2,
    );
    let plate = json!({"a": on(0, "Center Point"), "b": on(3, "Center Point"), "gap": 0});
    let _: AssemblyJointResult = assembly.call(METHOD_ASSEMBLY_JOINTS_ADD_BALL, plate);
    let axes = json!({"a": on(0, "Z Axis"), "b": on(3, "Z Axis"), "offset": 0});
    let _: ConstraintResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE, axes);
    let gear = json!({"a": on(2, "Z Axis"), "b": on(3, "Z Axis"), "ratio": -0.5});
    let _: ConstraintResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_ADD_ROTATE_ROTATE, gear);
    let before = assembly.components();
    let result = drive(&mut assembly, json!({"start": 0, "end": 8, "step": 4}));
    let frames = result.frames.unwrap();
    assert_eq!(frames.len(), 3);
    for frame in &frames {
        let (own, other) = (driven_cells(frame, 2), driven_cells(frame, 3));
        near(own[0], frame.value.cos());
        near(own[4], frame.value.sin());
        near(other[4], (-0.5 * frame.value).sin());
        near(other[0], (-0.5 * frame.value).cos());
    }
    assert_eq!(assembly.components(), before, "a preview changes nothing");
}

#[test]
fn a_drive_goes_past_a_limit() {
    let mut assembly = blocks(&[[0.0, 0.0, 0.0]]);
    join(
        &mut assembly,
        METHOD_ASSEMBLY_JOINTS_ADD_ROTATIONAL,
        "Z Axis",
        2,
    );
    let limits = json!({"id": 1, "limits": {
        "hasAngularMax": true, "angularMax": 1, "angularMin": 0, "linearMin": 0, "linearMax": 0,
    }});
    let _: AssemblyJointResult = assembly.call(METHOD_ASSEMBLY_JOINTS_SET_LIMITS, limits);
    let settings = json!({"start": 0, "end": 2, "step": 0.5});
    let request = json!({"joint": 1, "settings": settings});
    let driven: DriveResult = assembly.call(METHOD_ASSEMBLY_DRIVE_PREVIEW, request);
    let frames = driven.frames.unwrap_or_default();
    let values: Vec<f64> = frames.iter().map(|frame| frame.value).collect();
    assert_eq!(values, [0.0, 0.5, 1.0, 1.5, 2.0]);
}

#[test]
fn a_drive_stops_at_the_first_position_with_a_common_volume() {
    let mut assembly = blocks(&[[5.0, 0.0, 0.0], [0.0, 0.0, 9.0]]);
    join(
        &mut assembly,
        METHOD_ASSEMBLY_JOINTS_ADD_SLIDER,
        "X Axis",
        2,
    );
    let settings = json!({"start": 5, "end": 0, "step": 0.5, "collisionDetection": true});
    let result = drive(&mut assembly, settings);
    assert!(result.stopped_by_collision);
    let pair = result.collision.unwrap();
    assert_eq!((pair.occurrence_a, pair.occurrence_b), (1, 2));
    let frames = result.frames.unwrap();
    let last = frames.last().unwrap();
    // The blocks touch at 1 cm, and contact is not a collision.
    assert_eq!((last.value, last.collided), (0.5, true));
    assert_eq!(result.stopped_at_step, 9);
    assert_eq!(last.collision, Some(pair));
    let with_pair = frames.iter().filter(|frame| frame.collision.is_some());
    assert_eq!(with_pair.count(), 1);
    assert_eq!(frames.iter().filter(|frame| frame.collided).count(), 1);
}

#[test]
fn a_drive_does_not_stop_when_only_the_boxes_overlap() {
    let mut assembly = blocks(&[[5.0, 0.0, 0.0]]);
    // Component 1 stands on its edge at y = 0.7. Its box ends at x = 0.707, but for y below 1 its
    // volume ends at x = 0.3.
    let (s, c) = std::f64::consts::FRAC_PI_4.sin_cos();
    let mut turned = crate::wire_fixture::at(0.0, 0.7, 0.0).cells;
    (turned[0], turned[1], turned[4], turned[5]) = (c, -s, s, c);
    let document = &mut assembly.document;
    document
        .set_occurrence_transform(1, turned.to_vec())
        .unwrap();
    let request = json!({"a": on(0, "X Axis"), "b": on(2, "X Axis"), "gap": 0});
    let _: AssemblyJointResult = assembly.call(METHOD_ASSEMBLY_JOINTS_ADD_SLIDER, request);
    let mut stops_before = |end: f64| {
        let settings = json!({"start": 1, "end": end, "step": 0.1, "collisionDetection": true});
        drive(&mut assembly, settings).stopped_by_collision
    };
    assert!(!stops_before(0.4), "only the boxes overlap");
    assert!(stops_before(0.1), "the volumes overlap");
}
