// SPDX-License-Identifier: GPL-2.0-only
//! Extended Wave 4 unit tests for 3-vertex `angle`, closed-sphere & open-wire `loopLength`
//! rejection, and multi-body edge-midpoint dihedral `angle` measurement (#4304).

use crate::{
    document::PartDocument,
    eval::{EvaluatedPart, PartEvaluationService},
    features::{PartFeatureSlice, wire_wave4_tests::new_part_with_two_boxes},
    kernel::NamedSolid,
    tolerances::{CONFUSION_TOL, PICK_HIT_TOL_CM},
};
use oblikovati_api::wire::{
    CreatePrimitiveArgs, METHOD_ANALYSIS_MEASURE, METHOD_FEATURES_ADD, METHOD_MODEL_REFERENCE_KEYS,
    featureargs,
};
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

fn call_part(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    req: Value,
) -> Value {
    let raw = PartFeatureSlice::dispatch_wire(doc, eval, method, &req.to_string()).unwrap();
    serde_json::from_str(&raw).unwrap()
}

fn assert_measure_err(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    req: Value,
    sub: &str,
) {
    let err = PartFeatureSlice::dispatch_wire(doc, eval, METHOD_ANALYSIS_MEASURE, &req.to_string())
        .unwrap_err()
        .to_string();
    assert!(err.contains(sub), "expected {sub:?} in {err}");
}

#[test]
fn measure_angle_supports_three_vertex_key_c_and_rejects_sphere_seam_loop() {
    let (mut doc, mut eval) = new_part_with_two_boxes();
    let (ka, kb, kc) = first_body_orthogonal_vertex_triple(&mut doc, &mut eval);
    let req = json!({ "bodyIndex": 0, "type": "angle", "keyA": ka, "keyB": kb, "keyC": kc });
    let deg = call_part(&mut doc, &mut eval, METHOD_ANALYSIS_MEASURE, req)["value"]
        .as_f64()
        .unwrap();
    assert!(
        (deg - 90.0).abs() < CONFUSION_TOL,
        "expected 90.0 deg, got {deg}"
    );
    let dup = json!({ "bodyIndex": 0, "type": "angle", "keyA": ka, "keyB": ka, "keyC": kc });
    assert_measure_err(&mut doc, &mut eval, dup, "coincident");
    assert_closed_sphere_loop_length_errors();
}

#[test]
fn loop_length_rejects_open_wire_cv_curve() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "OpenWire");
    let mut eval = PartEvaluationService::new();
    let cv = json!({
        "kind": featureargs::KIND_CV_CURVE,
        "args": { "points": [[0.0, 0.0, 0.0], [2.0, 1.0, 0.0], [4.0, 0.0, 0.0]] }
    });
    let _ = call_part(&mut doc, &mut eval, METHOD_FEATURES_ADD, cv);
    let refs = call_part(&mut doc, &mut eval, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let edge_key = refs["bodies"][0]["edges"][0]["key"].as_str().unwrap();
    let req = json!({ "bodyIndex": 0, "type": "loopLength", "keyA": edge_key });
    assert_measure_err(&mut doc, &mut eval, req, "closed wire loop");
}

#[test]
fn dihedral_angle_supports_multi_body_lookup_and_propagates_invalid_edge_error() {
    let (mut doc, mut eval) = new_part_with_two_boxes();
    let refs = call_part(&mut doc, &mut eval, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let body1_edge = refs["bodies"][1]["edges"][0]["key"].as_str().unwrap();
    let req = json!({ "bodyIndex": 0, "type": "angle", "keyA": body1_edge });
    let deg = call_part(&mut doc, &mut eval, METHOD_ANALYSIS_MEASURE, req)["value"]
        .as_f64()
        .unwrap();
    assert!(
        (deg - 90.0).abs() < CONFUSION_TOL,
        "expected 90.0 deg, got {deg}"
    );
    let bad = json!({ "bodyIndex": 0, "type": "angle", "keyA": "not-an-edge" });
    assert_measure_err(&mut doc, &mut eval, bad, "not-an-edge");
}

fn first_body_orthogonal_vertex_triple(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> (String, String, String) {
    let ev = eval.evaluate(doc).unwrap();
    let (_, solid) = ev.evaluation().ordered_body_slots().next().unwrap();
    let verts = collect_vertex_points(solid, &ev);
    let (kb, pb) = &verts[0];
    let ka = find_axis_neighbor(&verts, *pb, 0);
    let kc = find_axis_neighbor(&verts, *pb, 1);
    (ka, kb.clone(), kc)
}

fn collect_vertex_points(solid: &NamedSolid, ev: &EvaluatedPart) -> Vec<(String, [f64; 3])> {
    solid
        .subentity_reference_keys(ev.scope(), ev.document_guid())
        .unwrap()
        .into_iter()
        .filter(|raw| {
            oblikovati_foundation::ReferenceEnvelope::decode(raw).is_ok_and(|e| e.kind == 3)
        })
        .map(|raw| {
            let key = crate::kernel::body_queries::hex_key(&raw);
            let pt = solid
                .resolve_vertex_point_cm(ev.scope(), ev.document_guid(), &key)
                .unwrap();
            (key, pt)
        })
        .collect()
}

fn find_axis_neighbor(verts: &[(String, [f64; 3])], origin: [f64; 3], axis: usize) -> String {
    let other_a = (axis + 1) % 3;
    let other_b = (axis + 2) % 3;
    verts
        .iter()
        .find(|(_, p)| {
            (p[axis] - origin[axis]).abs() > PICK_HIT_TOL_CM
                && (p[other_a] - origin[other_a]).abs() < CONFUSION_TOL
                && (p[other_b] - origin[other_b]).abs() < CONFUSION_TOL
        })
        .expect("orthogonal box neighbor vertex")
        .0
        .clone()
}

fn assert_closed_sphere_loop_length_errors() {
    use martensite_tkbrep::topexp::Explorer;
    use martensite_tkg3d::top_abs::ShapeEnum;
    let mut tmp = PartEvaluationService::new();
    let args = CreatePrimitiveArgs {
        kind: "sphere".into(),
        center: Some(vec![0.0; 3]),
        radius: 2.0,
        ..Default::default()
    };
    let res = tmp.transient_brep_mut().create_primitive(&args).unwrap();
    let shape = tmp.transient_brep().shape_for_handle(res.handle).unwrap();
    let exp = Explorer::new(shape, ShapeEnum::Face, ShapeEnum::Shape).unwrap();
    let err = crate::kernel::body_queries::face_outer_loop_length_cm(exp.current()).unwrap_err();
    assert!(err.contains("no measurable"), "got {err}");
}

#[test]
fn face_normal_helpers_quote_offending_uv_and_reject_singular_normals() {
    use super::wire_measure::{extract_closest_uv, unit_normal};
    let e1 = extract_closest_uv("faceA", None).unwrap_err().to_string();
    assert!(
        e1.contains("faceA") && e1.contains("None") && e1.contains("[u, v]"),
        "{e1}"
    );
    let e2 = extract_closest_uv("faceB", Some(&[1.0]))
        .unwrap_err()
        .to_string();
    assert!(
        e2.contains("faceB") && e2.contains("[1.0]") && e2.contains("[u, v]"),
        "{e2}"
    );
    let e3 = extract_closest_uv("faceC", Some(&[f64::NAN, 0.5]))
        .unwrap_err()
        .to_string();
    assert!(e3.contains("NaN") && e3.contains("[u, v]"), "{e3}");
    let e4 = unit_normal("faceD", [0.0, 0.0, 0.0])
        .unwrap_err()
        .to_string();
    assert!(
        e4.contains("faceD") && e4.contains("[0.0, 0.0, 0.0]"),
        "{e4}"
    );
    assert_eq!(
        unit_normal("faceE", [0.0, 3.0, 4.0]).unwrap(),
        [0.0, 0.6, 0.8]
    );
}

#[test]
fn dihedral_angle_rejects_single_face_sheet_edge_with_incident_count() {
    let mut doc = PartDocument::new(DocumentId::new(2).unwrap(), "SheetEdge");
    let mut eval = PartEvaluationService::new();
    let plane = json!({
        "kind": featureargs::KIND_FREEFORM_PLANE,
        "args": { "sizeX": "4 cm", "sizeY": "4 cm" }
    });
    let _ = call_part(&mut doc, &mut eval, METHOD_FEATURES_ADD, plane);
    let refs = call_part(&mut doc, &mut eval, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let edge_key = refs["bodies"][0]["edges"][0]["key"].as_str().unwrap();
    let req = json!({ "bodyIndex": 0, "type": "angle", "keyA": edge_key });
    assert_measure_err(&mut doc, &mut eval, req, "1 incident face(s)");
}
