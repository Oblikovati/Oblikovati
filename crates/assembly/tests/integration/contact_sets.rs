// SPDX-License-Identifier: GPL-2.0-only
//! A contact set stops a motion, and the wire handlers refuse what they do not know (#4391).

use crate::{parts::block, wire_fixture::WireAssembly};
use oblikovati_api::wire::*;
use oblikovati_assembly::{AssemblyCommandSlice, RelationshipChange, RelationshipKey};
use serde_json::{Value, json};

/// Blocks of 1 cm at x = 0 and x = 5; a slider moves the second one along X.
fn sliding_blocks() -> WireAssembly {
    let positions = [[0.0; 3], [5.0, 0.0, 0.0]];
    let mut assembly = WireAssembly::with_part(block([1.0; 3]), &positions);
    assembly.document.set_occurrence_grounded(1, true).unwrap();
    let on = |occurrence: u64| json!({"occurrence": occurrence, "entity": "X Axis"});
    let slider = json!({"a": on(1), "b": on(2), "gap": 0});
    let _: AssemblyJointResult = assembly.call(METHOD_ASSEMBLY_JOINTS_ADD_SLIDER, slider);
    assembly
}

fn join_in_a_set(assembly: &mut WireAssembly, members: &[u64]) {
    let made: ContactSetResult = assembly.call(METHOD_CONTACT_SETS_CREATE, json!({"name": "Stop"}));
    for occurrence in members {
        let member = json!({"set": made.contact_set.id, "occurrence": occurrence});
        let _: ContactSetResult = assembly.call(METHOD_CONTACT_SETS_ADD_MEMBER, member);
    }
}

fn turn_on(assembly: &mut WireAssembly) {
    let on = json!({"enabled": true});
    let _: ContactSolverResult = assembly.call(METHOD_CONTACT_SOLVER_SET_ENABLED, on);
}

fn last_value(assembly: &mut WireAssembly) -> (f64, bool) {
    let settings = json!({"start": 5, "end": 0, "step": 0.5});
    let request = json!({"joint": 1, "settings": settings});
    let driven: DriveResult = assembly.call(METHOD_ASSEMBLY_DRIVE_PREVIEW, request);
    let last = driven.frames.unwrap().pop().unwrap();
    assert!(!last.collided && last.collision.is_none());
    let pair = driven
        .collision
        .map(|it| [it.occurrence_a, it.occurrence_b]);
    assert_eq!(pair, driven.stopped_by_collision.then_some([1, 2]));
    (last.value, driven.stopped_by_collision)
}

#[test]
fn a_drive_stops_where_the_members_of_a_contact_set_touch() {
    let mut assembly = sliding_blocks();
    join_in_a_set(&mut assembly, &[1, 2]);
    assert_eq!(last_value(&mut assembly), (0.0, false), "the solver is off");
    turn_on(&mut assembly);
    assert_eq!(last_value(&mut assembly), (1.0, true));
}

#[test]
fn a_component_outside_the_set_does_not_stop_the_drive() {
    let mut assembly = sliding_blocks();
    join_in_a_set(&mut assembly, &[1]);
    join_in_a_set(&mut assembly, &[2]);
    turn_on(&mut assembly);
    assert_eq!(last_value(&mut assembly), (0.0, false));
}

#[test]
fn a_moved_joint_tells_if_a_contact_set_stops_it() {
    let mut assembly = sliding_blocks();
    join_in_a_set(&mut assembly, &[1, 2]);
    turn_on(&mut assembly);
    let stops = |position: f64| {
        let mut after = assembly.document.clone();
        let motion = [None, Some(position), None];
        let change = RelationshipChange::Move(RelationshipKey::Joint(1), motion);
        AssemblyCommandSlice::change_relationship(&mut after, &assembly.sources, &change).unwrap();
        AssemblyCommandSlice::contact_stops(&assembly.document, &after, &assembly.sources).unwrap()
    };
    assert!(stops(0.5));
    assert!(!stops(1.0), "contact without a common volume");
}

/// Where the free block 2 comes to on its way from x = 5 to `x`.
fn reached(assembly: &WireAssembly, x: f64) -> f64 {
    let mut to = assembly
        .document
        .find_occurrence(2)
        .unwrap()
        .placement()
        .unwrap();
    to.cells[3] = x;
    let found =
        AssemblyCommandSlice::reach_before_contact(&assembly.document, &assembly.sources, 2, &to);
    found.unwrap().cells[3]
}

#[test]
fn a_moved_component_goes_as_far_as_the_contact() {
    let mut assembly = sliding_blocks();
    join_in_a_set(&mut assembly, &[1, 2]);
    assert_eq!(reached(&assembly, 0.2), 0.2, "the solver is off");
    turn_on(&mut assembly);
    assert_eq!(reached(&assembly, 1.5), 1.5, "nothing is in the way");
    let stop = reached(&assembly, 0.2);
    assert!(
        (1.0..1.02).contains(&stop),
        "expected the contact at 1, got {stop}"
    );
}

#[test]
fn a_far_goal_behind_the_obstacle_does_not_go_through_it() {
    let mut assembly = sliding_blocks();
    join_in_a_set(&mut assembly, &[1, 2]);
    turn_on(&mut assembly);
    let stop = reached(&assembly, -3.0);
    assert!(
        (1.0..1.04).contains(&stop),
        "expected the contact at 1, got {stop}"
    );
}

#[test]
fn unknown_members_types_and_motions_are_refused_by_name() {
    let mut assembly = sliding_blocks();
    join_in_a_set(&mut assembly, &[1]);
    let mut refused = |method: &str, request: Value, expected: &str| {
        let text = assembly.refusal(method, request);
        assert!(text.contains(expected), "{text}");
    };
    let member = json!({"set": 1, "occurrence": 77});
    refused(METHOD_CONTACT_SETS_ADD_MEMBER, member, "77");
    refused(METHOD_CONTACT_SETS_DELETE, json!({"id": 9}), "9");
    let origin = |occurrence: u64| json!({"occurrence": occurrence, "entity": "X Axis"});
    let joint = |kind: &str| json!({"type": kind, "a": origin(1), "b": origin(2)});
    refused(
        METHOD_DS_JOINTS_ADD,
        joint("prismatic"),
        "dynamic simulation solver",
    );
    let motion = json!({"id": 1, "dofIndex": 0, "imposedMotion": "driven", "value": 1});
    refused(
        METHOD_DS_JOINTS_SET_IMPOSED_MOTION,
        motion,
        "dynamic simulation solver",
    );
    refused(
        METHOD_DS_JOINTS_DELETE,
        json!({"id": 1}),
        "dynamic simulation solver",
    );
    refused(
        METHOD_DS_JOINTS_LIST,
        json!({}),
        "dynamic simulation solver",
    );
}

#[test]
fn a_captured_position_comes_back_after_another_one() {
    let mut assembly = sliding_blocks();
    let mut capture = |name: &str| -> u64 {
        let made: PositionalResult =
            assembly.call(METHOD_POSITIONAL_REPS_CAPTURE, json!({"name": name}));
        made.representation.representation_info.id
    };
    let [first, second] = [capture("Open"), capture("Closed")];
    let at = |assembly: &mut WireAssembly| assembly.component(2).transform.cells[3];
    let open = at(&mut assembly);
    let closed = json!({"rep": second, "relationship": 1, "isJoint": true, "value": 2});
    let _: PositionalResult = assembly.call(METHOD_POSITIONAL_REPS_SET_OVERRIDE, closed);
    let mut activate = |id: u64| {
        let _: PositionalResult = assembly.call(METHOD_POSITIONAL_REPS_ACTIVATE, json!({"id": id}));
        at(&mut assembly)
    };
    assert!((activate(second) - 2.0).abs() < 1e-6);
    assert!((activate(first) - open).abs() < 1e-6);
    let unknown = json!({"rep": second, "relationship": 9, "isJoint": false, "value": 2});
    let text = assembly.refusal(METHOD_POSITIONAL_REPS_SET_OVERRIDE, unknown);
    assert!(text.contains("constraint with id 9"), "{text}");
}
