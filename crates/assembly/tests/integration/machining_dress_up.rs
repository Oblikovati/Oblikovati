// SPDX-License-Identifier: GPL-2.0-only
//! A fillet, a chamfer, and a moved face of an assembly change the placed parts (#4428).
use crate::{
    machining::{add, assert_volumes, evaluate, two_blocks},
    parts::{block, cylinder, face, key},
    wire_fixture::{WireAssembly, at},
};
use oblikovati_api::wire::*;
use oblikovati_assembly::AssemblyEvaluationService;
use oblikovati_part::ReferenceShape;
use serde_json::{Value, json};
use std::f64::consts::PI;

/// The key of the edge of the block on the Z axis.
fn corner_edge() -> String {
    key(&block([2.0; 3]), |shape| match shape {
        ReferenceShape::Line { at, along } => {
            along[2].abs() > 0.5 && at[0].abs() < 0.5 && at[1].abs() < 0.5
        }
        _ => false,
    })
}

fn edges(occurrences: &[u64], edge: &str) -> Value {
    let of = |id: &u64| json!({"occurrence": id, "edge": edge});
    occurrences.iter().map(of).collect()
}

fn failure(assembly: &WireAssembly, feature: u64) -> Option<String> {
    let evaluated = evaluate(assembly, &mut AssemblyEvaluationService::new());
    evaluated.feature_failure(feature).map(str::to_owned)
}

#[test]
fn a_fillet_and_a_chamfer_change_the_copies_that_they_name() {
    let mut assembly = two_blocks();
    let fillet = json!({"edges": edges(&[1], &corner_edge()), "radius": 0.5});
    let id = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_FILLET, fillet);
    let round = 8.0 - (1.0 - PI / 4.0) * 0.25 * 2.0;
    assert_volumes(&assembly, &[round, 8.0]);
    let chamfer = json!({"edges": edges(&[2], &corner_edge()), "distance": 0.5});
    let _ = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER, chamfer);
    assert_volumes(&assembly, &[round, 8.0 - 0.25]);
    let larger = json!({"id": id, "scalars": [{"index": 0, "value": "10 mm"}]});
    let _: AssemblyFeatureResult = assembly.call(METHOD_ASSEMBLY_FEATURES_EDIT, larger);
    assert_volumes(&assembly, &[8.0 - (1.0 - PI / 4.0) * 2.0, 8.0 - 0.25]);
}

#[test]
fn one_edge_changes_each_participating_copy_of_the_part() {
    let mut assembly = two_blocks();
    let chamfer = json!({"edges": edges(&[1], &corner_edge()), "distance": 0.5});
    let id = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER, chamfer);
    let both = json!({"id": id, "participants": [1, 2]});
    let _: AssemblyFeatureResult = assembly.call(METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS, both);
    assert_volumes(&assembly, &[7.75, 7.75]);
    assert_eq!(failure(&assembly, id), None);
}

#[test]
fn a_face_moves_along_a_vector_of_the_assembly() {
    let mut assembly = two_blocks();
    // A quarter turn about Z: the +X face of the part looks along +Y of the assembly.
    let mut turned = at(10.0, 0.0, 0.0);
    turned.cells[..2].copy_from_slice(&[0.0, -1.0]);
    turned.cells[4..6].copy_from_slice(&[1.0, 0.0]);
    let turn = json!({"id": 2, "transform": turned});
    let _: OccurrenceResult = assembly.call(METHOD_ASSEMBLY_TRANSFORM, turn);
    let right = face(&block([2.0; 3]), [1.0, 0.0, 0.0]);
    let faces = json!([{"occurrence": 2, "face": right}]);
    let moved = json!({"faces": faces, "translation": [0, 1, 0]});
    let id = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_MOVE_FACE, moved);
    assert_volumes(&assembly, &[8.0, 12.0]);
    assert_eq!(failure(&assembly, id), None);
}

#[test]
fn a_reference_or_a_component_without_effect_is_a_fault() {
    let mut assembly = two_blocks();
    let lost = json!({"edges": edges(&[1], "00ff"), "distance": 0.5});
    let lost = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER, lost);
    let reason = failure(&assembly, lost).unwrap();
    assert!(reason.contains("reference \"00ff\""), "{reason}");
    assert_volumes(&assembly, &[8.0, 8.0]);

    let pin = cylinder(0.5, 2.0);
    assembly.sources.components.insert_part("pin.opd", pin);
    let away = at(30.0, 0.0, 0.0).cells.to_vec();
    let pin = assembly.document.place_occurrence("Pin:1", "pin.opd", away);
    let chamfer = json!({"edges": edges(&[1], &corner_edge()), "distance": 0.5});
    let id = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_CHAMFER, chamfer);
    let with_pin = json!({"id": id, "participants": [1, pin.unwrap()]});
    let _: AssemblyFeatureResult =
        assembly.call(METHOD_ASSEMBLY_FEATURES_SET_PARTICIPANTS, with_pin);
    let reason = failure(&assembly, id).unwrap();
    assert!(reason.contains("component \"Pin:1\""), "{reason}");
}
