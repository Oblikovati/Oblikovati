// SPDX-License-Identifier: GPL-2.0-only
//! Copies keep the relationships between them, and a positional representation moves components
//! (#4428).
use crate::{
    parts::{block, face},
    wire_fixture::{WireAssembly, position},
};
use oblikovati_api::wire::*;
use oblikovati_assembly::AssemblyCommandSlice;
use serde_json::{Value, json};

fn near(actual: f64, expected: f64) {
    let is_near = (actual - expected).abs() < 1e-6;
    assert!(is_near, "{actual}, expected {expected}");
}

/// Blocks of 1 cm; component 1 is grounded, and component 2 is 2 cm above it.
fn stacked() -> WireAssembly {
    let part = block([1.0; 3]);
    let (top, bottom) = (face(&part, [0.0, 0.0, 1.0]), face(&part, [0.0, 0.0, -1.0]));
    let mut assembly = WireAssembly::with_part(part, &[[0.0; 3], [4.0, 0.0, 7.0]]);
    assembly.document.set_occurrence_grounded(1, true).unwrap();
    let mate = json!({
        "a": {"occurrence": 1, "entity": top}, "b": {"occurrence": 2, "entity": bottom},
        "offset": 2, "solution": "opposed",
    });
    let _: ConstraintResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE, mate);
    assembly
}

fn copy(assembly: &mut WireAssembly, sources: &[u64], with_relationships: bool) -> Vec<u64> {
    let document = &mut assembly.document;
    let copies = sources.iter().map(|id| (*id, None, "Bolt_CPY".to_owned()));
    let copies: Vec<_> = copies.collect();
    AssemblyCommandSlice::place_copies(document, &copies, [0.0; 3], with_relationships).unwrap()
}

fn constraints(assembly: &mut WireAssembly) -> Vec<AssemblyConstraintInfo> {
    let listed: ConstraintsResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
    listed.constraints.unwrap_or_default()
}

#[test]
fn copies_have_the_suffix_and_their_own_relationship() {
    let mut assembly = stacked();
    let copies = copy(&mut assembly, &[1, 2], true);
    let names: Vec<String> = copies
        .iter()
        .map(|id| assembly.component(*id).name)
        .collect();
    assert_eq!(names, ["Bolt_CPY:1", "Bolt_CPY:2"]);
    let rows = constraints(&mut assembly);
    assert_eq!(rows.len(), 2);
    let sides = [rows[1].a.occurrence, rows[1].b.occurrence];
    assert_eq!(sides, [copies[0], copies[1]]);
    assert_ne!((rows[0].id, &rows[0].name), (rows[1].id, &rows[1].name));
}

#[test]
fn only_the_copies_stay_in_a_new_assembly() {
    let mut assembly = stacked();
    let copies = copy(&mut assembly, &[1, 2], true);
    AssemblyCommandSlice::keep_only(&mut assembly.document, &copies).unwrap();
    let ids = assembly.document.occurrences().iter();
    assert_eq!(ids.map(|row| row.session_id).collect::<Vec<_>>(), copies);
    let rows = constraints(&mut assembly);
    assert_eq!(rows.len(), 1);
    assert_eq!(
        [rows[0].a.occurrence, rows[0].b.occurrence],
        [copies[0], copies[1]]
    );
}

#[test]
fn the_copied_relationship_moves_the_copy() {
    let mut assembly = stacked();
    let copies = copy(&mut assembly, &[1, 2], true);
    assembly
        .document
        .set_occurrence_grounded(copies[0], true)
        .unwrap();
    let mut raised = assembly.component(copies[0]).transform;
    raised.cells[11] = 10.0;
    let request = json!({"id": copies[0], "transform": raised});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_TRANSFORM, request);
    near(position(&assembly.component(copies[1]))[2], 13.0);
    near(position(&assembly.component(2))[2], 3.0);
}

#[test]
fn a_relationship_to_a_component_outside_of_the_copies_is_not_copied() {
    let mut assembly = stacked();
    let _ = copy(&mut assembly, &[2], true);
    assert_eq!(constraints(&mut assembly).len(), 1);
    let _ = copy(&mut assembly, &[1, 2], false);
    assert_eq!(constraints(&mut assembly).len(), 1);
}

#[test]
fn a_copied_joint_connects_the_copies() {
    let mut assembly = WireAssembly::with_part(block([1.0; 3]), &[[0.0; 3], [4.0, 0.0, 0.0]]);
    let axis = |occurrence: u64| json!({"occurrence": occurrence, "entity": "X Axis"});
    let joint = json!({"a": axis(1), "b": axis(2), "gap": 0});
    let _: AssemblyJointResult = assembly.call(METHOD_ASSEMBLY_JOINTS_ADD_SLIDER, joint);
    let copies = copy(&mut assembly, &[2, 1], true);
    let listed: AssemblyJointsResult = assembly.call(METHOD_ASSEMBLY_JOINTS_LIST, json!({}));
    let joints = listed.joints.unwrap();
    assert_eq!(joints.len(), 2);
    let sides = [joints[1].a.occurrence, joints[1].b.occurrence];
    assert_eq!(sides, [copies[1], copies[0]]);
}

/// Capture a representation, give it `value` for the relationship 1, and activate it.
fn activate_position(assembly: &mut WireAssembly, is_joint: bool, value: f64) {
    let captured: Value = assembly.call(METHOD_POSITIONAL_REPS_CAPTURE, json!({"name": "Open"}));
    let id = captured["representation"]["id"].clone();
    let change = json!({"rep": id, "relationship": 1, "isJoint": is_joint, "value": value});
    let _: Value = assembly.call(METHOD_POSITIONAL_REPS_SET_OVERRIDE, change);
    let _: Value = assembly.call(METHOD_POSITIONAL_REPS_ACTIVATE, json!({"id": id}));
}

#[test]
fn a_positional_representation_moves_a_constrained_component() {
    let mut assembly = stacked();
    near(position(&assembly.component(2))[2], 3.0);
    activate_position(&mut assembly, false, 5.0);
    near(position(&assembly.component(2))[2], 6.0);
}

#[test]
fn a_positional_representation_moves_a_joined_component() {
    let mut assembly = WireAssembly::with_part(block([1.0; 3]), &[[0.0; 3], [4.0, 0.0, 0.0]]);
    assembly.document.set_occurrence_grounded(1, true).unwrap();
    let axis = |occurrence: u64| json!({"occurrence": occurrence, "entity": "X Axis"});
    let joint = json!({"a": axis(1), "b": axis(2), "gap": 0});
    let _: AssemblyJointResult = assembly.call(METHOD_ASSEMBLY_JOINTS_ADD_SLIDER, joint);
    activate_position(&mut assembly, true, 9.0);
    near(position(&assembly.component(2))[0], 9.0);
}
