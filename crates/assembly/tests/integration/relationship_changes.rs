// SPDX-License-Identifier: GPL-2.0-only
//! The changes of a relationship that a window makes and the wire contract does not have (#4433).

use crate::{
    parts::{block, cylinder, face, side},
    wire_fixture::{WireAssembly, position},
};
use oblikovati_api::wire::*;
use oblikovati_assembly::{
    AssemblyCommandSlice, RelationshipChange as Change, RelationshipKey as Key, RelationshipRecord,
    RelationshipRequest,
};
use serde_json::json;

const UP: [f64; 3] = [0.0, 0.0, 1.0];
const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

/// Block 1 is grounded at the origin. Block 2 is free at Z 7.
fn blocks() -> (WireAssembly, [String; 2]) {
    let part = block([1.0; 3]);
    let faces = [face(&part, UP), face(&part, DOWN)];
    let mut assembly = WireAssembly::with_part(part, &[[0.0; 3], [5.0, 3.0, 7.0]]);
    assembly.document.set_occurrence_grounded(1, true).unwrap();
    (assembly, faces)
}

fn change(assembly: &mut WireAssembly, change: Change) -> Result<Key, String> {
    let done = AssemblyCommandSlice::change_relationship(
        &mut assembly.document,
        &assembly.sources,
        &change,
    );
    done.map_err(|cause| cause.to_string())
}

fn mate([top, bottom]: &[String; 2], offset: f64) -> RelationshipRequest {
    let arguments = json!({
        "a": {"occurrence": 1, "entity": top}, "b": {"occurrence": 2, "entity": bottom},
        "offset": offset, "solution": "opposed",
    });
    RelationshipRequest {
        method: METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE.into(),
        arguments: arguments.to_string(),
        ..RelationshipRequest::default()
    }
}

fn height(assembly: &mut WireAssembly) -> f64 {
    position(&assembly.component(2))[2]
}

fn only(assembly: &WireAssembly) -> (AssemblyConstraintInfo, bool) {
    match assembly.document.relationship_records().as_slice() {
        [RelationshipRecord::Constraint { info, shown, .. }] => (*info.clone(), *shown),
        other => panic!("expected one constraint, got {other:?}"),
    }
}

fn near(actual: f64, expected: f64) {
    assert!(
        (actual - expected).abs() < 1e-7,
        "{actual}, expected {expected}"
    );
}

#[test]
fn a_suppressed_request_moves_nothing_before_it_is_restored() {
    let (mut assembly, faces) = blocks();
    let request = RelationshipRequest {
        suppressed: true,
        name: "Seat".into(),
        ..mate(&faces, 0.0)
    };
    let key = change(&mut assembly, Change::Add(request)).unwrap();
    near(height(&mut assembly), 7.0);
    let (info, shown) = only(&assembly);
    assert_eq!(
        (info.name.as_str(), info.suppressed, shown),
        ("Seat", true, false)
    );
    change(&mut assembly, Change::Suppress(key, false)).unwrap();
    near(height(&mut assembly), 1.0);
    change(&mut assembly, Change::Value(key, 2.0)).unwrap();
    near(height(&mut assembly), 3.0);
}

#[test]
fn a_new_definition_keeps_the_identity_the_name_and_the_glyph() {
    let (mut assembly, faces) = blocks();
    let key = change(&mut assembly, Change::Add(mate(&faces, 0.0))).unwrap();
    change(&mut assembly, Change::Rename(key, "Seat".into())).unwrap();
    change(&mut assembly, Change::Show(key, true)).unwrap();
    let limits = ConstraintLimits {
        has_max: true,
        max: 4.0,
        ..ConstraintLimits::default()
    };
    let request = RelationshipRequest {
        limits: Some(limits),
        ..mate(&faces, 6.0)
    };
    assert_eq!(
        change(&mut assembly, Change::Replace(key, request)),
        Ok(key)
    );
    near(height(&mut assembly), 5.0);
    let (info, shown) = only(&assembly);
    assert_eq!((info.name.as_str(), info.value, shown), ("Seat", 6.0, true));
    let own_name = RelationshipRequest {
        name: "Seat".into(),
        ..mate(&faces, 4.0)
    };
    let same = change(&mut assembly, Change::Replace(key, own_name));
    assert_eq!(same, Ok(key), "its own name is not taken");
    assert_eq!(only(&assembly).0.name, "Seat");
    let next = change(&mut assembly, Change::Add(mate(&faces, 0.0))).unwrap();
    assert_eq!(next, Key::Constraint(2), "the replacement used no number");
}

#[test]
fn a_constraint_that_no_place_can_satisfy_is_the_unhealthy_one() {
    let (mut assembly, faces) = blocks();
    change(&mut assembly, Change::Add(mate(&faces, 0.0))).unwrap();
    change(&mut assembly, Change::Add(mate(&faces, 1.0))).unwrap();
    let records = assembly.document.relationship_records();
    let healthy: Vec<bool> = records.iter().map(RelationshipRecord::is_healthy).collect();
    assert_eq!(healthy, [true, false]);
    near(height(&mut assembly), 1.0);
}

#[test]
fn a_change_of_something_that_is_not_there_is_refused() {
    let (mut assembly, faces) = blocks();
    let first = change(&mut assembly, Change::Add(mate(&faces, 0.0))).unwrap();
    let second = change(&mut assembly, Change::Add(mate(&faces, 0.0))).unwrap();
    let same_name = change(&mut assembly, Change::Rename(second, "Mate:1".into()));
    assert!(same_name.unwrap_err().contains("Mate:1"));
    assert!(change(&mut assembly, Change::Value(first, f64::NAN)).is_err());
    change(&mut assembly, Change::Delete(first)).unwrap();
    let gone = change(&mut assembly, Change::Suppress(first, true)).unwrap_err();
    assert!(gone.contains("Constraint(1)"), "{gone}");
    let no_joint = Change::Replace(Key::Joint(1), mate(&faces, 0.0));
    assert!(
        change(&mut assembly, no_joint)
            .unwrap_err()
            .contains("Joint(1)")
    );
}

#[test]
fn a_tangent_keeps_its_offset_from_the_plane() {
    let part = cylinder(1.0, 2.0);
    let (curved, top) = (side(&part), face(&part, UP));
    let mut assembly = WireAssembly::with_part(part, &[[0.0; 3], [0.0, 0.0, 9.0]]);
    assembly.document.set_occurrence_grounded(1, true).unwrap();
    let arguments = json!({
        "a": {"occurrence": 1, "entity": top}, "b": {"occurrence": 2, "entity": curved},
    });
    let request = RelationshipRequest {
        method: METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT.into(),
        arguments: arguments.to_string(),
        value: Some(0.5),
        ..RelationshipRequest::default()
    };
    change(&mut assembly, Change::Add(request)).unwrap();
    let (info, _) = only(&assembly);
    assert_eq!(info.health, "healthy");
    // The top is at 2, the radius is 1, and the offset is 0.5.
    let center = assembly.component(2).transform.cells;
    let axis_height = center[11];
    near(axis_height, 3.5);
}
