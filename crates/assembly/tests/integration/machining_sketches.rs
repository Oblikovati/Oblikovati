// SPDX-License-Identifier: GPL-2.0-only
//! The sketches of an assembly machine its placed components (#4428).
use crate::{
    machining::{add, assert_volumes, evaluate, two_blocks},
    wire_fixture::WireAssembly,
};
use oblikovati_api::wire::*;
use oblikovati_assembly::AssemblyEvaluationService;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane};
use serde_json::{Value, json};
use std::f64::consts::{PI, TAU};

/// A rectangle whose points and lines have the 8 identities from `first`.
fn rectangle(first: u64, min: [f64; 2], max: [f64; 2]) -> Sketch2D {
    let mut outline = Sketch2D::default();
    let corners = [min, [max[0], min[1]], max, [min[0], max[1]]];
    for (id, at) in (first..).zip(corners) {
        outline.add_point(SketchEntityId(id), at).unwrap();
    }
    for (id, ends) in (first + 4..).zip([[0, 1], [1, 2], [2, 3], [3, 0]]) {
        let ends = ends.map(|corner| SketchEntityId(first + corner));
        outline.add_line(SketchEntityId(id), ends).unwrap();
    }
    outline
}

/// Two blocks, and a sketch with one rectangle from `min` to `max` on `plane`.
fn with_rectangle(plane: SketchPlane, min: [f64; 2], max: [f64; 2]) -> WireAssembly {
    let outline = rectangle(1, min, max);
    let mut assembly = two_blocks();
    let added = assembly.document.add_sketch("Sketch1", plane, outline);
    let _ = added.unwrap();
    assembly
}

fn profile(more: Value) -> Value {
    let mut request = json!({"sketchIndex": 0, "profileIndex": 0, "operation": "cut"});
    let fields = more.as_object().unwrap().clone();
    request.as_object_mut().unwrap().extend(fields);
    request
}

fn delete_first_sketch(assembly: &mut WireAssembly) {
    let (mut sketches, parameters, last_id) = assembly.document.lend_sketches();
    let first = sketches.at_wire_index(0).unwrap().id();
    let _ = sketches.remove(first).unwrap();
    assembly
        .document
        .return_sketches((sketches, parameters, last_id));
}

fn failure(assembly: &WireAssembly, feature: u64) -> Option<String> {
    let evaluated = evaluate(assembly, &mut AssemblyEvaluationService::new());
    evaluated.feature_failure(feature).map(str::to_owned)
}

#[test]
fn an_extrusion_cuts_each_component_and_follows_its_distance() {
    let mut assembly = with_rectangle(SketchPlane::xy(), [1.0, 0.0], [11.0, 1.0]);
    let cut = profile(json!({"distance": 1.5}));
    let id = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE, cut);
    assert_eq!(failure(&assembly, id), None);
    assert_volumes(&assembly, &[6.5, 6.5]);
    let shorter = json!({"id": id, "scalars": [{"index": 0, "value": "5 mm"}]});
    let _: AssemblyFeatureResult = assembly.call(METHOD_ASSEMBLY_FEATURES_EDIT, shorter);
    assert_volumes(&assembly, &[7.5, 7.5]);
}

#[test]
fn a_revolution_goes_around_an_axis_in_the_plane_of_the_sketch() {
    // On the XZ plane, around the vertical axis through the corner of the first block.
    let plane = SketchPlane::new(
        [0.0; 3],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        Default::default(),
    );
    let mut assembly = with_rectangle(plane.unwrap(), [0.5, 0.0], [1.0, 2.0]);
    let turn = |angle, origin: [f64; 3]| {
        profile(json!({"origin": origin, "axis": [0, 0, 1], "angle": angle}))
    };
    let method = METHOD_ASSEMBLY_FEATURES_ADD_REVOLVE;
    let ring = add(&mut assembly, method, turn(TAU, [0.0, 0.0, 5.0]));
    assert_eq!(failure(&assembly, ring), None);
    let quarter = PI * (1.0 - 0.25) * 2.0 / 4.0;
    assert_volumes(&assembly, &[8.0 - quarter, 8.0]);
    let beside = add(&mut assembly, method, turn(PI, [0.0, 1.0, 0.0]));
    let reason = failure(&assembly, beside).unwrap();
    assert!(reason.contains("in the plane of the sketch"), "{reason}");
}

#[test]
fn a_sweep_follows_a_path_with_a_corner() {
    let mut assembly = with_rectangle(SketchPlane::xy(), [0.5, 0.5], [1.5, 1.5]);
    // Up in the first block, and then along X through its side.
    let path = json!([[1, 1, 0], [1, 1, 1], [5, 1, 1]]);
    let method = METHOD_ASSEMBLY_FEATURES_ADD_SWEEP;
    let id = add(&mut assembly, method, profile(json!({"path": path})));
    assert_eq!(failure(&assembly, id), None);
    // Up to the mitre 1 cm x 1 cm x 1 cm in the middle, and then 1 cm x 1 cm x 1 cm to the side.
    assert_volumes(&assembly, &[8.0 - 2.0, 8.0]);
}

#[test]
fn a_profile_that_is_not_there_is_named() {
    let mut assembly = with_rectangle(SketchPlane::xy(), [0.0, 0.0], [1.0, 1.0]);
    let mut cut = profile(json!({"distance": 1}));
    cut["profileIndex"] = json!(4);
    let id = add(
        &mut assembly,
        METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE,
        cut.clone(),
    );
    let reason = failure(&assembly, id).unwrap();
    assert!(reason.contains('4'), "{reason}");
    cut["sketchIndex"] = json!(7);
    let refused = assembly.refusal(METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE, cut);
    assert!(
        refused.contains("sketchIndex 7: expected a position below 1"),
        "{refused}"
    );
}

/// The API gives a position, and the feature keeps the sketch itself (#4437).
#[test]
fn a_cut_keeps_its_sketch_when_an_earlier_sketch_is_deleted() {
    let mut assembly = with_rectangle(SketchPlane::xy(), [10.0, 10.0], [11.0, 11.0]);
    let geometry = rectangle(101, [1.0, 0.0], [11.0, 1.0]);
    let added = assembly
        .document
        .add_sketch("Sketch2", SketchPlane::xy(), geometry);
    let _ = added.unwrap();
    let mut cut = profile(json!({"distance": 1.5}));
    cut["sketchIndex"] = json!(1);
    let id = add(&mut assembly, METHOD_ASSEMBLY_FEATURES_ADD_EXTRUDE, cut);
    assert_volumes(&assembly, &[6.5, 6.5]);
    delete_first_sketch(&mut assembly);
    assert_eq!(failure(&assembly, id), None);
    assert_volumes(&assembly, &[6.5, 6.5]);
}
