// SPDX-License-Identifier: GPL-2.0-only
//! The features of an assembly change its placed components and keep the parts (#4428).
use crate::{
    parts::{block, cylinder},
    wire_fixture::{WireAssembly, at},
};
use oblikovati_api::wire::*;
use oblikovati_assembly::{AssemblyEvaluationService, EvaluatedAssembly};
use serde_json::{Value, json};
use std::{f64::consts::PI, sync::Arc};

/// Blocks of 2 cm at x = 0 and x = 10.
fn two_blocks() -> WireAssembly {
    WireAssembly::with_part(block([2.0; 3]), &[[0.0; 3], [10.0, 0.0, 0.0]])
}

fn add(assembly: &mut WireAssembly, method: &str, request: Value) -> u64 {
    let added: AssemblyFeatureResult = assembly.call(method, request);
    added.feature.id
}

fn evaluate(
    assembly: &WireAssembly,
    service: &mut AssemblyEvaluationService,
) -> Arc<EvaluatedAssembly> {
    let components = &assembly.sources.components;
    service
        .evaluate_full(&assembly.document, components)
        .unwrap()
}

fn volumes(assembly: &WireAssembly) -> Vec<f64> {
    let evaluated = evaluate(assembly, &mut AssemblyEvaluationService::new());
    let placed = evaluated.occurrences().iter();
    let of_bodies = placed.map(|row| {
        row.bodies
            .iter()
            .map(|b| b.properties.geometry.volume)
            .sum()
    });
    of_bodies.collect()
}

fn assert_volumes(assembly: &WireAssembly, expected: &[f64]) {
    let actual = volumes(assembly);
    let mut pairs = actual.iter().zip(expected);
    let is_near = pairs.all(|(a, b)| (a - b).abs() < 1e-9);
    assert!(
        is_near && actual.len() == expected.len(),
        "{actual:?}, expected {expected:?}"
    );
}

fn box_tool(min: [f64; 3], max: [f64; 3], operation: &str) -> Value {
    json!({"toolMin": min, "toolMax": max, "operation": operation})
}

#[test]
fn a_box_cut_goes_through_each_component_that_it_reaches() {
    let mut assembly = two_blocks();
    // One box from the first block to the second one, 1 cm wide and 2 cm high.
    let tool = box_tool([1.0, 0.0, 0.0], [11.0, 1.0, 2.0], "cut");
    let id = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD, tool);
    assert_volumes(&assembly, &[6.0, 6.0]);
    let only_second = json!({"id": id, "participants": [2]});
    let _: AssemblyFeatureResult =
        assembly.call(METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS, only_second);
    assert_volumes(&assembly, &[8.0, 6.0]);
}

#[test]
fn a_component_that_moves_away_from_the_tool_is_whole_again() {
    let mut assembly = two_blocks();
    let tool = box_tool([1.0, 0.0, 0.0], [2.0, 2.0, 2.0], "cut");
    let _ = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD, tool);
    assert_volumes(&assembly, &[4.0, 8.0]);
    let away = json!({"id": 1, "transform": at(0.0, 20.0, 0.0)});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_TRANSFORM, away);
    assert_volumes(&assembly, &[8.0, 8.0]);
}

#[test]
fn a_hole_has_the_exact_volume_of_its_cylinder() {
    let mut assembly = two_blocks();
    let hole = json!({"center": [1, 1, 2], "axis": [0, 0, -3], "diameter": 1, "depth": 1.5});
    let id = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_HOLE, hole);
    assert_volumes(&assembly, &[8.0 - PI * 0.25 * 1.5, 8.0]);
    let deeper = json!({"id": id, "scalars": [{"index": 1, "value": "9"}]});
    let _: AssemblyFeatureResult = assembly.call(METHOD_ASSEMBLY_FEATURES_EDIT, deeper);
    assert_volumes(&assembly, &[8.0 - PI * 0.25 * 2.0, 8.0]);
}

#[test]
fn a_proxy_cut_follows_its_tool() {
    let mut assembly = two_blocks();
    let pin = cylinder(0.5, 2.0);
    assembly.sources.components.insert_part("pin.opd", pin);
    let placement = at(1.0, 1.0, 0.0).cells.to_vec();
    let pin = assembly
        .document
        .place_occurrence("Pin:1", "pin.opd", placement);
    let pin = pin.unwrap();
    let cut = json!({"source": pin, "operation": "difference"});
    let _ = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_PROXY_CUT, cut);
    let (bore, whole) = (PI * 0.25 * 2.0, 8.0);
    assert_volumes(&assembly, &[whole - bore, whole, bore]);
    let moved = json!({"id": pin, "transform": at(11.0, 1.0, 0.0)});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_TRANSFORM, moved);
    assert_volumes(&assembly, &[whole, whole - bore, bore]);
}

#[test]
fn a_feature_that_is_suppressed_or_rolled_back_changes_nothing() {
    let mut assembly = two_blocks();
    for x in [0.0, 1.0] {
        let tool = box_tool([x, 0.0, 0.0], [x + 0.5, 2.0, 2.0], "cut");
        let _ = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD, tool);
    }
    assert_volumes(&assembly, &[4.0, 8.0]);
    let end = json!({"position": 1});
    let _: AssemblyFeaturesResult = assembly.call(METHOD_ASSEMBLY_SET_END_OF_FEATURES, end);
    assert_volumes(&assembly, &[6.0, 8.0]);
    let off = json!({"ids": [1], "suppressed": true});
    let _: AssemblyFeaturesResult = assembly.call(METHOD_ASSEMBLY_FEATURES_SET_SUPPRESSED, off);
    assert_volumes(&assembly, &[8.0, 8.0]);
}

#[test]
fn a_feature_that_cannot_run_says_why_and_the_next_one_runs() {
    let mut assembly = two_blocks();
    let fillet = json!({"edges": [{"occurrence": 1, "edge": "e"}], "radius": 0.2});
    let fillet = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_FILLET, fillet);
    let keep = box_tool([0.0; 3], [1.0, 2.0, 2.0], "intersect");
    let keep = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD, keep);
    let evaluated = evaluate(&assembly, &mut AssemblyEvaluationService::new());
    let reason = evaluated.feature_failure(fillet).unwrap();
    assert!(
        reason.contains("a fillet in an assembly is not evaluated"),
        "{reason}"
    );
    // Nothing of the second block is in the box, and a component cannot become empty.
    let reason = evaluated.feature_failure(keep).unwrap();
    assert!(reason.contains("Bolt:2"), "{reason}");
    assert_volumes(&assembly, &[4.0, 8.0]);
}

#[test]
fn an_unchanged_component_is_not_machined_again() {
    let mut assembly = two_blocks();
    let tool = box_tool([1.0, 0.0, 0.0], [11.0, 1.0, 2.0], "cut");
    let _ = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD, tool);
    let mut service = AssemblyEvaluationService::new();
    let before = evaluate(&assembly, &mut service);
    let lower = json!({"id": 1, "transform": at(0.0, 0.0, -0.5)});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_TRANSFORM, lower);
    let after = evaluate(&assembly, &mut service);
    let is_kept = [0, 1].map(|row| {
        Arc::ptr_eq(
            &before.occurrences()[row].part,
            &after.occurrences()[row].part,
        )
    });
    assert_eq!(is_kept, [false, true]);
}
