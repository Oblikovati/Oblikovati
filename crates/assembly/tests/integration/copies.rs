// SPDX-License-Identifier: GPL-2.0-only
//! Copies keep the relationships between them, and a positional representation moves components
//! (#4428).
use crate::{
    integration_policy,
    parts::{block, face},
    wire_fixture::{WireAssembly, at, position},
};
use oblikovati_api::wire::*;
use oblikovati_assembly::{AssemblyCommandSlice, AssemblyEvaluationService};
use oblikovati_foundation::{DocumentId, Vec3};
use oblikovati_part::{
    EvaluatedPart, PartDocument, PartEvaluationService, PartFeatureDefinition, PrismMeshOptions,
};
use oblikovati_sketch::{Sketch2D, SketchPlane};
use serde_json::{Value, json};
use std::sync::Arc;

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

#[allow(clippy::arc_with_non_send_sync)]
fn asymmetric_l_part(doc_id: u64, mirror_x: bool) -> Arc<EvaluatedPart> {
    let sx = if mirror_x { -1.0 } else { 1.0 };
    let pts = [
        [0.0, 0.0],
        [3.0 * sx, 0.0],
        [3.0 * sx, 1.0],
        [1.0 * sx, 1.0],
        [1.0 * sx, 2.0],
        [0.0, 2.0],
    ];
    let points: Vec<Value> = (1..=6)
        .zip(pts)
        .map(|(id, p)| json!({"id": id, "position": p}))
        .collect();
    let lines: Vec<Value> = [(1, 2), (2, 3), (3, 4), (4, 5), (5, 6), (6, 1)]
        .into_iter()
        .enumerate()
        .map(|(i, (a, b))| json!({"id": 7 + i, "endpoints": [a, b]}))
        .collect();
    let raw = json!({
        "version": 5, "points": points, "lines": lines,
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12],
        "construction_curves": [], "centerlines": [], "dimension_placements": [],
    });
    let mut part = PartDocument::new(DocumentId::new(doc_id).unwrap(), "LBracket");
    let sketch = Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap();
    let sk = part.add_sketch("Base", SketchPlane::xy(), sketch).unwrap();
    let profile = part
        .discover_sketch_profiles(sk, integration_policy())
        .unwrap()[0]
        .selection();
    let extrude = PartFeatureDefinition::extrude_new_body(sk, profile, 1.0, 0.0).unwrap();
    part.append_feature("Body", extrude).unwrap();
    Arc::new(PartEvaluationService::new().evaluate(&mut part).unwrap())
}

fn signed_volume(tris: &[[[f64; 3]; 3]]) -> f64 {
    tris.iter()
        .map(|[a, b, c]| Vec3::dot(*a, Vec3::cross(*b, *c)))
        .sum::<f64>()
        / 6.0
}

fn x_bounds(tris: &[[[f64; 3]; 3]]) -> (f64, f64) {
    let min_x = tris
        .iter()
        .flatten()
        .map(|p| p[0])
        .fold(f64::INFINITY, f64::min);
    let max_x = tris
        .iter()
        .flatten()
        .map(|p| p[0])
        .fold(f64::NEG_INFINITY, f64::max);
    (min_x, max_x)
}

fn mat3_det(m: &[f64; 16]) -> f64 {
    m[0] * (m[5] * m[10] - m[6] * m[9]) - m[1] * (m[4] * m[10] - m[6] * m[8])
        + m[2] * (m[4] * m[9] - m[5] * m[8])
}

#[test]
fn opposite_hand_and_mirror_preserve_asymmetric_geometry_and_positive_volume() {
    let left = asymmetric_l_part(910, false);
    let right = asymmetric_l_part(911, true);
    let mut assembly = WireAssembly::with_bolts(&[]);
    assembly.sources.components.insert_part("left.opd", left);
    assembly.sources.components.insert_part("right.opd", right);
    let src = assembly
        .document
        .place_occurrence("Left:1", "left.opd", at(5.0, 0.0, 0.0).cells.to_vec())
        .unwrap();

    // Opposite-hand placement (used by mirrorIntoPart): positive determinant, mirrored X bounds.
    let plane = [[0.0; 3], [1.0, 0.0, 0.0]];
    let reply = AssemblyCommandSlice::place_opposite_hands(
        &mut assembly.document,
        &[(src, "right.opd".into())],
        plane,
    )
    .unwrap();
    let created: NewOccurrencesResult = serde_json::from_str(&reply).unwrap();
    let opp = &created.created.unwrap()[0];
    assert_eq!(opp.name, "Left_MIR:1");
    assert!(mat3_det(&opp.transform.cells) > 0.0);

    // Reflected placement (assembly.mirror): negative determinant, outward-wound triangles.
    let mirror_req = json!({"sources": [src], "origin": [0, 0, 0], "normal": [1, 0, 0]});
    let mirrored: NewOccurrencesResult = assembly.call(METHOD_ASSEMBLY_MIRROR, mirror_req);
    let refl = &mirrored.created.unwrap()[0];
    assert!(mat3_det(&refl.transform.cells) < 0.0);

    let evaluated = AssemblyEvaluationService::new()
        .evaluate_full(&assembly.document, &assembly.sources.components)
        .unwrap();
    let mesh = PrismMeshOptions {
        chord_error: 0.01,
        angular_error: 0.1,
    };
    for occ in [&evaluated.occurrences()[1], &evaluated.occurrences()[2]] {
        let tris = occ.triangles_placed_at(&occ.world_transform, mesh).unwrap();
        near(signed_volume(&tris), 4.0);
        let (min_x, max_x) = x_bounds(&tris);
        near(min_x, -8.0);
        near(max_x, -5.0);
        // Asymmetric arm extends to x = -8 only for y <= 1.0 (not y > 1.5).
        let far_y_max = tris
            .iter()
            .flatten()
            .filter(|p| p[0] < -7.5)
            .map(|p| p[1])
            .fold(f64::NEG_INFINITY, f64::max);
        assert!(
            far_y_max <= 1.0 + 1e-6,
            "expected arm y<=1, got {far_y_max}"
        );
    }
}
