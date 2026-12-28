// SPDX-License-Identifier: GPL-2.0-only
//! Constraints move components to the placement that their real geometry requires (#4380).
use crate::{
    parts::{block, cylinder, face, rim, side},
    wire_fixture::{WireAssembly, position},
};
use oblikovati_api::wire::*;
use serde_json::{Value, json};

const UP: [f64; 3] = [0.0, 0.0, 1.0];
const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

fn near(actual: [f64; 3], expected: [f64; 3]) {
    let is_near = (0..3).all(|i| (actual[i] - expected[i]).abs() < 1e-7);
    assert!(is_near, "{actual:?}, expected {expected:?}");
}

fn on(occurrence: u64, entity: &str) -> Value {
    json!({"occurrence": occurrence, "entity": entity})
}

/// Component 1 is grounded at the origin, and the others are free.
fn blocks(others: &[[f64; 3]]) -> (WireAssembly, [String; 2]) {
    let part = block([1.0; 3]);
    let faces = [face(&part, UP), face(&part, DOWN)];
    (grounded(part, others), faces)
}

fn grounded(part: std::sync::Arc<oblikovati_part::EvaluatedPart>, at: &[[f64; 3]]) -> WireAssembly {
    let mut positions = vec![[0.0; 3]];
    positions.extend(at);
    let mut assembly = WireAssembly::with_part(part, &positions);
    assembly.document.set_occurrence_grounded(1, true).unwrap();
    assembly
}

fn constrain(assembly: &mut WireAssembly, method: &str, request: Value) -> AssemblyConstraintInfo {
    let added: ConstraintResult = assembly.call(method, request);
    added.constraint
}

fn mate(assembly: &mut WireAssembly, a: Value, b: Value, offset: f64) -> AssemblyConstraintInfo {
    let request = json!({"a": a, "b": b, "offset": offset, "solution": "opposed"});
    constrain(assembly, METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE, request)
}

fn health(assembly: &mut WireAssembly) -> AssemblyHealthResult {
    assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_HEALTH, json!({}))
}

fn freedom(health: &AssemblyHealthResult, occurrence: u64) -> OccurrenceDOFInfo {
    let mut rows = health.occurrences.iter().flatten();
    rows.find(|row| row.occurrence == occurrence)
        .unwrap()
        .clone()
}

#[test]
fn a_mate_moves_the_free_block_onto_the_picked_face() {
    let (mut assembly, [top, bottom]) = blocks(&[[5.0, 3.0, 7.0]]);
    let added = mate(&mut assembly, on(1, &top), on(2, &bottom), 0.0);
    assert_eq!(added.health, "healthy");
    near(position(&assembly.component(1)), [0.0; 3]);
    near(position(&assembly.component(2)), [5.0, 3.0, 1.0]);
    let state = health(&mut assembly);
    assert_eq!(
        (state.status.as_str(), state.redundant),
        ("under-constrained", 0)
    );
    let left = freedom(&state, 2);
    assert_eq!((left.translation_count, left.rotation_count), (2, 1));
    assert_eq!(freedom(&state, 1).degrees_of_freedom, 0);
    assert_eq!(state.degrees_of_freedom, 3);
    let axis = &left.rotation_axes.unwrap()[0];
    assert!((axis.z.abs() - 1.0).abs() < 1e-9);
}

#[test]
fn a_mate_with_an_offset_leaves_a_gap_and_turns_a_block_that_looks_the_wrong_way() {
    let (mut assembly, [top, _]) = blocks(&[[5.0, 3.0, 7.0]]);
    let added = mate(&mut assembly, on(1, &top), on(2, &top), 3.0);
    assert_eq!(added.health, "healthy");
    let placed = assembly.component(2).transform.cells;
    assert!(
        (placed[10] + 1.0).abs() < 1e-9,
        "the top looks down: {placed:?}"
    );
    assert!(
        (placed[11] - 5.0).abs() < 1e-7,
        "its top is at 1 + 3: {placed:?}"
    );
    assert_eq!(health(&mut assembly).status, "under-constrained");
}

#[test]
fn unknown_geometry_is_refused_by_name_and_not_stored() {
    let (mut assembly, [top, _]) = blocks(&[[5.0, 3.0, 7.0]]);
    let strange = "0a".repeat(40);
    let request = json!({"a": on(1, &top), "b": on(2, &strange), "offset": 0});
    let refused = assembly.refusal(METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE, request);
    assert!(refused.contains(&strange), "{refused}");
    let listed: ConstraintsResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
    assert!(listed.constraints.unwrap().is_empty());
}

#[test]
fn an_insert_leaves_one_turn_about_the_common_axis() {
    let part = cylinder(1.0, 2.0);
    let rims = [rim(&part, UP), rim(&part, DOWN)];
    let mut assembly = grounded(part, &[[8.0, -4.0, 9.0]]);
    let request = json!({"a": on(1, &rims[0]), "b": on(2, &rims[1]), "offset": 3});
    let added = constrain(
        &mut assembly,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
        request,
    );
    assert_eq!(added.health, "healthy");
    near(position(&assembly.component(2)), [0.0, 0.0, 5.0]);
    let state = health(&mut assembly);
    assert_eq!(
        (state.status.as_str(), state.redundant),
        ("under-constrained", 0)
    );
    let left = freedom(&state, 2);
    assert_eq!((left.translation_count, left.rotation_count), (0, 1));
    assert!(left.center.x.abs() < 1e-7 && left.center.y.abs() < 1e-7);
}

#[test]
fn insert_lock_rotation_locks_rotational_dof() {
    let part = cylinder(1.0, 2.0);
    let rims = [rim(&part, UP), rim(&part, DOWN)];
    let mut assembly = grounded(part, &[[8.0, -4.0, 9.0]]);
    let request = json!({"a": on(1, &rims[0]), "b": on(2, &rims[1]), "offset": 3});
    let added = constrain(
        &mut assembly,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
        request,
    );
    let key = oblikovati_assembly::RelationshipKey::Constraint(added.id);
    oblikovati_assembly::AssemblyCommandSlice::change_relationship(
        &mut assembly.document,
        &assembly.sources,
        &oblikovati_assembly::RelationshipChange::LockRotation(key, true),
    )
    .unwrap();
    let locked = health(&mut assembly);
    assert_eq!(locked.status, "well-constrained");
    let left = freedom(&locked, 2);
    assert_eq!((left.translation_count, left.rotation_count), (0, 0));

    oblikovati_assembly::AssemblyCommandSlice::change_relationship(
        &mut assembly.document,
        &assembly.sources,
        &oblikovati_assembly::RelationshipChange::LockRotation(key, false),
    )
    .unwrap();
    let unlocked = health(&mut assembly);
    assert_eq!(unlocked.status, "under-constrained");
    let left = freedom(&unlocked, 2);
    assert_eq!((left.translation_count, left.rotation_count), (0, 1));
}

#[test]
fn lock_rotation_rejects_non_insert_constraint() {
    let (mut assembly, [top, bottom]) = blocks(&[[5.0, 3.0, 7.0]]);
    let added = mate(&mut assembly, on(1, &top), on(2, &bottom), 0.0);
    let key = oblikovati_assembly::RelationshipKey::Constraint(added.id);
    let err = oblikovati_assembly::AssemblyCommandSlice::change_relationship(
        &mut assembly.document,
        &assembly.sources,
        &oblikovati_assembly::RelationshipChange::LockRotation(key, true),
    )
    .unwrap_err();
    assert!(
        err.to_string().contains("Insert"),
        "expected Insert refusal, got: {err}"
    );
}

#[test]
fn an_insert_of_origin_axes_puts_the_origins_together() {
    let (mut assembly, _) = blocks(&[[5.0, 3.0, 7.0]]);
    let axis = |occurrence: u64| json!({"occurrence": occurrence, "entity": "Z Axis"});
    let request = json!({"a": axis(1), "b": axis(2), "offset": 2, "aligned": true});
    let added = constrain(
        &mut assembly,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
        request,
    );
    assert_eq!(added.health, "healthy");
    near(position(&assembly.component(2)), [0.0, 0.0, 2.0]);
}

#[test]
fn three_faces_fix_a_block_and_a_repeated_mate_is_over_constrained() {
    let part = block([1.0; 3]);
    let sides = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], UP].map(|along| face(&part, along));
    let bottom = face(&part, DOWN);
    let mut assembly = grounded(part, &[[5.0, 3.0, 7.0]]);
    mate(&mut assembly, on(1, &sides[2]), on(2, &bottom), 0.0);
    for along in &sides[..2] {
        let request = json!({"a": on(1, along), "b": on(2, along), "offset": 0});
        constrain(
            &mut assembly,
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
            request,
        );
    }
    near(position(&assembly.component(2)), [0.0, 0.0, 1.0]);
    let state = health(&mut assembly);
    assert_eq!(
        (state.status.as_str(), state.degrees_of_freedom),
        ("well-constrained", 0)
    );
    let again = mate(&mut assembly, on(1, &sides[2]), on(2, &bottom), 0.0);
    assert_eq!(again.health, "healthy", "it holds, but it adds nothing");
    let state = health(&mut assembly);
    assert_eq!(
        (state.status.as_str(), state.redundant),
        ("over-constrained", 1)
    );
    assert!(state.converged);
}

#[test]
fn the_newest_of_two_contradicting_mates_is_inconsistent() {
    let (mut assembly, [top, bottom]) = blocks(&[[5.0, 3.0, 7.0]]);
    mate(&mut assembly, on(1, &top), on(2, &bottom), 0.0);
    let wrong = mate(&mut assembly, on(1, &top), on(2, &bottom), 2.0);
    assert_eq!(wrong.health, "inconsistent");
    near(position(&assembly.component(2)), [5.0, 3.0, 1.0]);
    let state = health(&mut assembly);
    assert_eq!(
        (state.status.as_str(), state.converged),
        ("inconsistent", false)
    );
    let left: ConstraintsResult =
        assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_DELETE, json!({"id": 1}));
    let left = left.constraints.unwrap();
    assert_eq!(left[0].health, "healthy", "the contradiction went away");
    near(position(&assembly.component(2)), [5.0, 3.0, 3.0]);
}

#[test]
fn a_moved_or_ungrounded_component_keeps_its_relationships() {
    let (mut assembly, [top, bottom]) = blocks(&[[5.0, 3.0, 7.0], [9.0, 9.0, 9.0]]);
    mate(&mut assembly, on(1, &top), on(2, &bottom), 0.0);
    mate(&mut assembly, on(2, &top), on(3, &bottom), 0.0);
    near(position(&assembly.component(3)), [9.0, 9.0, 2.0]);
    let away = crate::wire_fixture::at(-4.0, 6.0, 20.0);
    let request = json!({"id": 2, "transform": away});
    let moved: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_TRANSFORM, &request);
    near(position(&moved.occurrence), [-4.0, 6.0, 1.0]);
    let free = json!({"id": 1, "grounded": false});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_GROUND, free);
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_TRANSFORM, request);
    near(position(&assembly.component(2)), [-4.0, 6.0, 20.0]);
    near(position(&assembly.component(1)), [0.0, 0.0, 19.0]);
    near(position(&assembly.component(3)), [9.0, 9.0, 21.0]);
}

#[test]
fn a_removed_or_suppressed_component_takes_its_relationships_out_of_the_solve() {
    let (mut assembly, [top, bottom]) = blocks(&[[5.0, 3.0, 7.0]]);
    mate(&mut assembly, on(1, &top), on(2, &bottom), 0.0);
    let hide = |suppressed: bool| json!({"id": 2, "suppressed": suppressed});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_SUPPRESS, hide(true));
    assert_eq!(health(&mut assembly).status, "well-constrained");
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_SUPPRESS, hide(false));
    assert_eq!(health(&mut assembly).degrees_of_freedom, 3);
    let _: OccurrencesResult = assembly.call(METHOD_ASSEMBLY_REMOVE, json!({"id": 2}));
    let listed: ConstraintsResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_LIST, json!({}));
    assert!(listed.constraints.unwrap().is_empty());
}

#[test]
fn each_angle_solution_turns_the_component_to_its_angle() {
    for (solution, angle) in [("", 0.5), ("directed", -0.5), ("reference-vector", 4.0)] {
        let part = block([1.0; 3]);
        let along = face(&part, [1.0, 0.0, 0.0]);
        let mut assembly = grounded(part, &[[5.0, 0.0, 0.0]]);
        let axes = json!({"a": on(1, "Z Axis"), "b": on(2, "Z Axis"), "angle": 0});
        constrain(
            &mut assembly,
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
            with_vector(axes),
        );
        let mut request = with_vector(json!({
            "a": on(1, &along), "b": on(2, &along), "angle": angle, "solution": solution,
        }));
        request["referenceVector"] = on(1, "Z Axis");
        let added = constrain(
            &mut assembly,
            METHOD_ASSEMBLY_CONSTRAINTS_ADD_ANGLE,
            request,
        );
        assert_eq!(added.health, "healthy", "{solution}");
        let cells = assembly.component(2).transform.cells;
        assert!(
            (cells[0] - f64::cos(angle)).abs() < 1e-7,
            "{solution}: {cells:?}"
        );
        if solution == "reference-vector" {
            assert!((cells[4] - f64::sin(angle)).abs() < 1e-7, "{cells:?}");
        }
    }
}

fn with_vector(mut request: Value) -> Value {
    request["referenceVector"] = on(0, "");
    request
}

#[test]
fn tangent_and_symmetry_use_the_radius_and_the_plane() {
    let part = cylinder(1.5, 2.0);
    let round = side(&part);
    let mut assembly = grounded(part, &[[8.0, 0.0, 0.0], [0.0, 8.0, 0.0]]);
    let request = json!({"a": on(1, &round), "b": on(2, &round)});
    constrain(
        &mut assembly,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
        request,
    );
    let [x, y, _] = position(&assembly.component(2));
    assert!((x.hypot(y) - 3.0).abs() < 1e-7, "{x} {y}");
    let request = json!({
        "a": on(2, "Center Point"), "b": on(3, "Center Point"), "plane": on(0, "YZ Plane"),
    });
    let added = constrain(
        &mut assembly,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_SYMMETRY,
        request,
    );
    assert_eq!(added.health, "healthy");
    let [first, second] = [2, 3].map(|id| position(&assembly.component(id)));
    near(second, [-first[0], first[1], first[2]]);
}

#[test]
fn a_wrong_pair_of_entities_is_refused_with_both_names() {
    let (mut assembly, [top, bottom]) = blocks(&[[5.0, 3.0, 7.0]]);
    for method in [
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_INSERT,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_TANGENT,
    ] {
        let request = json!({"a": on(1, &top), "b": on(2, &bottom), "offset": 0});
        let refused = assembly.refusal(method, request);
        assert!(refused.contains("plane"), "{refused}");
    }
    let same = json!({"a": on(2, &top), "b": on(2, &bottom), "offset": 0});
    let refused = assembly.refusal(METHOD_ASSEMBLY_CONSTRAINTS_ADD_MATE, same);
    assert!(refused.contains("two different components"), "{refused}");
}

#[test]
fn a_snap_reads_the_kind_from_the_geometry() {
    let part = cylinder(1.0, 2.0);
    let (rims, tops) = (
        [UP, DOWN].map(|to| rim(&part, to)),
        [UP, DOWN].map(|to| face(&part, to)),
    );
    let round = side(&part);
    for (a, b, prefer, kind) in [
        (&rims[0], &rims[1], "", "insert"),
        (&rims[0], &rims[1], "mate", "mate"),
        (&tops[0], &tops[0], "", "flush"),
        (&tops[0], &tops[1], "", "mate"),
        (&tops[0], &tops[1], "Flush", "flush"),
        (&tops[0], &round, "", "tangent"),
        (&round, &round, "", "mate"),
    ] {
        let mut assembly = grounded(part.clone(), &[[8.0, 0.0, 0.0]]);
        let request = json!({"a": on(1, a), "b": on(2, b), "prefer": prefer});
        let added = constrain(&mut assembly, METHOD_ASSEMBLY_CONSTRAINTS_SNAP, request);
        assert_eq!(
            (added.type_.as_str(), added.health.as_str()),
            (kind, "healthy")
        );
    }
    let mut assembly = grounded(part, &[[8.0, 0.0, 0.0]]);
    let request = json!({"a": on(1, &tops[0]), "b": on(2, &round), "prefer": "insert"});
    let refused = assembly.refusal(METHOD_ASSEMBLY_CONSTRAINTS_SNAP, request);
    assert!(refused.contains("tangent"), "{refused}");
}

#[test]
fn a_limit_of_a_constraint_moves_the_component_to_the_bound() {
    let (mut assembly, [top, bottom]) = blocks(&[[5.0, 3.0, 7.0]]);
    let id = mate(&mut assembly, on(1, &top), on(2, &bottom), 0.0).id;
    let limits = json!({"id": id, "limits": {"hasMin": true, "min": 2, "max": 0}});
    let _: ConstraintResult = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_SET_LIMITS, limits);
    near(position(&assembly.component(2)), [5.0, 3.0, 3.0]);
}

/// A later solve does not search a known contradiction again, and it gives the same answer (#4428).
#[test]
fn a_contradiction_stays_with_its_relationship_until_that_goes_away() {
    let (mut assembly, [top, bottom]) = blocks(&[[5.0, 3.0, 7.0], [2.0, 3.0, 9.0]]);
    for i in 1..3 {
        mate(&mut assembly, on(i, &top), on(i + 1, &bottom), 0.0);
    }
    let wrong = mate(&mut assembly, on(1, &top), on(3, &bottom), 2.0);
    assert_eq!(wrong.health, "inconsistent");
    let good = mate(&mut assembly, on(2, &top), on(3, &bottom), 0.0);
    assert_eq!(good.health, "healthy");
    assert_eq!(health(&mut assembly).status, "inconsistent");
    let first = json!({"id": 1});
    let _: Value = assembly.call(METHOD_ASSEMBLY_CONSTRAINTS_DELETE, first);
    let state = health(&mut assembly);
    assert_ne!(state.status, "inconsistent", "the gap has a place now");
}

#[test]
fn constraint_set_assembly_offset_and_occ_flush_converge_when_grounded_matches_offset() {
    let part = block([1.0; 3]);
    let mut consistent = WireAssembly::with_part(part.clone(), &[[0.0, 0.0, 0.5], [6.0, 0.0, 0.0]]);
    consistent
        .document
        .set_occurrence_grounded(1, true)
        .unwrap();
    for (plane, offset) in [("XY Plane", 0.5), ("YZ Plane", 0.0), ("XZ Plane", 0.0)] {
        let req = json!({"a": on(0, plane), "b": on(2, plane), "offset": offset});
        let added = constrain(&mut consistent, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, req);
        assert_eq!(added.health, "healthy");
    }
    for plane in ["YZ Plane", "XZ Plane", "XY Plane"] {
        let req = json!({"a": on(2, plane), "b": on(1, plane), "offset": 0.0});
        let added = constrain(&mut consistent, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, req);
        assert_eq!(added.health, "healthy");
    }
    assert!(health(&mut consistent).converged);
    near(position(&consistent.component(2)), [0.0, 0.0, 0.5]);

    // When the grounded reference sits at z = 0 instead of z = 5 mm, the 5 mm vs 0 mm XY
    // Flush pair is a genuine geometric conflict and must report inconsistent.
    let mut conflicting = grounded(part, &[[6.0, 0.0, 0.0]]);
    for (plane, offset) in [("XY Plane", 0.5), ("YZ Plane", 0.0), ("XZ Plane", 0.0)] {
        let req = json!({"a": on(0, plane), "b": on(2, plane), "offset": offset});
        constrain(&mut conflicting, METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH, req);
    }
    let bad = constrain(
        &mut conflicting,
        METHOD_ASSEMBLY_CONSTRAINTS_ADD_FLUSH,
        json!({"a": on(2, "XY Plane"), "b": on(1, "XY Plane"), "offset": 0.0}),
    );
    assert_eq!(bad.health, "inconsistent");
    assert!(!health(&mut conflicting).converged);
}
