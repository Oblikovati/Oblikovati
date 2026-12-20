// SPDX-License-Identifier: GPL-2.0-only
//! Wave 4 regression tests for `freeform.*` cage/NURBS mutations, `body.{rename,setVisible,list}`,
//! multi-sample `analysis.measure` (`length`, `minDistance`, `angle`), and `analysis.continuity`.

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        non_parametric_base::{
            BrepBodyModel, NonParametricBaseDefinition, NonParametricBaseOutputType,
        },
        part::PartFeatureDefinition,
    },
    features::PartFeatureSlice,
};
use oblikovati_api::wire::{
    CreatePrimitiveArgs, METHOD_ANALYSIS_CONTINUITY, METHOD_ANALYSIS_MEASURE,
    METHOD_BODY_EDGE_GEOMETRY, METHOD_BODY_LIST, METHOD_BODY_RENAME, METHOD_BODY_SET_VISIBLE,
    METHOD_FEATURES_ADD, METHOD_FEATURES_RENAME, METHOD_FREEFORM_CONVERT_TO_NURBS,
    METHOD_FREEFORM_CREASE_EDGES, METHOD_FREEFORM_GET_CAGE, METHOD_FREEFORM_MOVE_VERTICES,
    METHOD_FREEFORM_SET_LEVEL, METHOD_MODEL_REFERENCE_KEYS, featureargs,
};
use oblikovati_foundation::DocumentId;
use serde_json::{Value, json};

fn call_part(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    args: Value,
) -> Value {
    let raw = PartFeatureSlice::dispatch_wire(doc, eval, method, &args.to_string())
        .unwrap_or_else(|e| panic!("{method}({args}) failed: {e}"));
    serde_json::from_str(&raw).expect("valid JSON wire reply")
}

fn new_part_with_two_boxes() -> (PartDocument, PartEvaluationService) {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Wave4TestPart");
    let eval = PartEvaluationService::new();
    append_primitive_box(&mut doc, "BoxA", [0.0, 0.0, 0.0], [2.0, 2.0, 2.0]);
    append_primitive_box(&mut doc, "BoxB", [5.0, 0.0, 0.0], [7.0, 2.0, 2.0]);
    (doc, eval)
}

fn append_primitive_box(doc: &mut PartDocument, name: &str, min: [f64; 3], max: [f64; 3]) {
    let model = transient_box_model(min, max);
    let npb = NonParametricBaseDefinition::new(model, NonParametricBaseOutputType::Solid).unwrap();
    let _ = doc
        .append_feature(
            name,
            PartFeatureDefinition::NonParametricBase(Box::new(npb)),
        )
        .unwrap();
}

fn transient_box_model(min: [f64; 3], max: [f64; 3]) -> BrepBodyModel {
    let mut tmp = PartEvaluationService::new();
    let args = CreatePrimitiveArgs {
        kind: "block".into(),
        min: Some(min.to_vec()),
        max: Some(max.to_vec()),
        ..Default::default()
    };
    let res = tmp.transient_brep_mut().create_primitive(&args).unwrap();
    let shape = tmp.transient_brep().shape_for_handle(res.handle).unwrap();
    crate::kernel::body_queries::shape_to_brep_model(shape, true, false).unwrap()
}

#[test]
fn freeform_wire_persists_level_vertex_moves_creases_and_converts_to_nurbs() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "FreeformPart");
    let mut eval = PartEvaluationService::new();
    let req = json!({ "kind": featureargs::KIND_FREEFORM_BOX, "args": { "sizeX": "4 cm" } });
    let fid = call_part(&mut doc, &mut eval, METHOD_FEATURES_ADD, req)["id"]
        .as_u64()
        .unwrap();
    let cage0 = call_part(
        &mut doc,
        &mut eval,
        METHOD_FREEFORM_GET_CAGE,
        json!({ "id": fid }),
    );
    let v0_z = cage0["vertices"][0][2].as_f64().unwrap();
    assert!(cage0["faces"].as_array().unwrap().len() >= 6);
    mutate_freeform_cage(&mut doc, &mut eval, fid);
    verify_mutated_cage(&mut doc, &mut eval, fid, v0_z);
    verify_converted_nurbs(&mut doc, &mut eval, fid);
}

fn mutate_freeform_cage(doc: &mut PartDocument, eval: &mut PartEvaluationService, fid: u64) {
    let _ = call_part(
        doc,
        eval,
        METHOD_FREEFORM_SET_LEVEL,
        json!({ "id": fid, "level": 2 }),
    );
    let mv = json!({ "id": fid, "vertices": [0], "translation": [0.0, 0.0, 1.25] });
    let _ = call_part(doc, eval, METHOD_FREEFORM_MOVE_VERTICES, mv);
    let cr = json!({ "id": fid, "edges": [[1, 0]], "sharpness": 0.8 });
    let _ = call_part(doc, eval, METHOD_FREEFORM_CREASE_EDGES, cr);
}

fn verify_mutated_cage(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    fid: u64,
    v0_z: f64,
) {
    let cage1 = call_part(doc, eval, METHOD_FREEFORM_GET_CAGE, json!({ "id": fid }));
    assert_eq!(cage1["level"].as_i64(), Some(2));
    assert!((cage1["vertices"][0][2].as_f64().unwrap() - (v0_z + 1.25)).abs() < 1.0e-6);
    assert_eq!(cage1["creasedEdges"][0]["sharpness"].as_f64(), Some(0.8));
}

fn verify_converted_nurbs(doc: &mut PartDocument, eval: &mut PartEvaluationService, fid: u64) {
    let req = json!({ "id": fid, "replace": true });
    let conv = call_part(doc, eval, METHOD_FREEFORM_CONVERT_TO_NURBS, req);
    let body_key = conv["outputs"]["bodyKey"].as_str().unwrap_or_default();
    assert!(!body_key.is_empty(), "expected non-empty NURBS bodyKey");
    assert!(
        !conv["outputs"]["supersededBodyKeys"]
            .as_array()
            .unwrap()
            .is_empty()
    );
}

#[test]
fn body_rename_and_set_visible_update_body_list() {
    let (mut doc, mut eval) = new_part_with_two_boxes();
    let ren = json!({ "bodyIndex": 0, "name": "OuterHousing" });
    let _ = call_part(&mut doc, &mut eval, METHOD_BODY_RENAME, ren);
    let vis = json!({ "bodyIndex": 0, "visible": false });
    let _ = call_part(&mut doc, &mut eval, METHOD_BODY_SET_VISIBLE, vis);
    let listed = call_part(&mut doc, &mut eval, METHOD_BODY_LIST, json!({}));
    assert_eq!(listed["bodies"][0]["name"].as_str(), Some("OuterHousing"));
    assert_eq!(listed["bodies"][0]["visible"].as_bool(), Some(false));
    assert_eq!(listed["bodies"][1]["visible"].as_bool(), Some(true));
}

#[test]
fn measure_and_continuity_report_true_distance_angle_and_sharp_crease() {
    let (mut doc, mut eval) = new_part_with_two_boxes();
    let bodies = call_part(&mut doc, &mut eval, METHOD_BODY_LIST, json!({}));
    let k0 = bodies["bodies"][0]["key"].as_str().unwrap().to_owned();
    let k1 = bodies["bodies"][1]["key"].as_str().unwrap().to_owned();
    let req = json!({ "bodyIndex": 0, "type": "minDistance", "keyA": k0, "keyB": k1 });
    let min_d = call_part(&mut doc, &mut eval, METHOD_ANALYSIS_MEASURE, req);
    assert!((min_d["value"].as_f64().unwrap() - 30.0).abs() < 1.0e-3);
    verify_sharp_box_angle_and_continuity(&mut doc, &mut eval);
}

fn verify_sharp_box_angle_and_continuity(doc: &mut PartDocument, eval: &mut PartEvaluationService) {
    let refs = call_part(doc, eval, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let e0 = refs["bodies"][0]["edges"][0]["key"].as_str().unwrap();
    let ang_req = json!({ "bodyIndex": 0, "type": "angle", "keyA": e0 });
    let ang = call_part(doc, eval, METHOD_ANALYSIS_MEASURE, ang_req);
    assert!((ang["value"].as_f64().unwrap() - 90.0).abs() < 1.0e-2);
    let c_req =
        json!({ "a": { "bodyIndex": 0, "edgeKey": e0 }, "b": { "bodyIndex": 0 }, "samples": 5 });
    let cont = call_part(doc, eval, METHOD_ANALYSIS_CONTINUITY, c_req);
    assert_eq!(cont["achieved"].as_str(), Some("G0"));
    assert_eq!(cont["passG1"].as_bool(), Some(false));
    assert!((cont["maxG1AngleDeg"].as_f64().unwrap() - 90.0).abs() < 1.0e-2);
}

#[test]
fn features_rename_updates_name_and_rejects_empty_or_duplicate_names() {
    let (mut doc, mut eval) = new_part_with_two_boxes();
    let id = doc.features().features()[0].id().0;
    let req = json!({ "id": id, "name": "  Housing " });
    let reply = call_part(&mut doc, &mut eval, METHOD_FEATURES_RENAME, req);
    assert_eq!(reply["feature"]["name"].as_str(), Some("Housing"));
    assert_eq!(doc.features().features()[0].name(), "Housing");
    let rename = |doc: &mut PartDocument, eval: &mut PartEvaluationService, name: &str| {
        let req = json!({ "id": id, "name": name }).to_string();
        PartFeatureSlice::dispatch_wire(doc, eval, METHOD_FEATURES_RENAME, &req)
            .unwrap_err()
            .to_string()
    };
    let empty = rename(&mut doc, &mut eval, "   ");
    assert!(
        empty.contains("\"   \"") && empty.contains("non-empty"),
        "{empty}"
    );
    let dup = rename(&mut doc, &mut eval, "BoxB");
    assert!(dup.contains("\"BoxB\"") && dup.contains("unique"), "{dup}");
    assert_eq!(doc.features().features()[0].name(), "Housing");
}

#[test]
fn partner_normal_flips_only_for_aligned_opposed_shells() {
    use super::wire_continuity::partner_normal_sign;
    let (up, down) = ([0.0, 0.0, 1.0], [0.0, 0.0, -1.0]);
    assert_eq!(partner_normal_sign(true, up, down), -1.0);
    assert_eq!(partner_normal_sign(true, up, up), 1.0);
    assert_eq!(partner_normal_sign(false, up, down), 1.0);
}

#[test]
fn oriented_tangent_reverses_only_when_sign_is_dropped() {
    use super::wire_continuity_curve::oriented_tangent;
    assert_eq!(oriented_tangent([1.0, 2.0, 3.0], true), [1.0, 2.0, 3.0]);
    assert_eq!(oriented_tangent([1.0, 2.0, 3.0], false), [-1.0, -2.0, -3.0]);
}

#[test]
fn first_curvature_reads_the_first_sample_or_zero_for_a_straight_edge() {
    use super::wire_continuity_curve::first_curvature;
    assert_eq!(first_curvature(Some(&[0.5, 0.25])), 0.5);
    assert_eq!(first_curvature(Some(&[])), 0.0);
    assert_eq!(first_curvature(None), 0.0);
}

/// Regression for PR #4372 review: `length` integrates the exact edge instead of summing a
/// 65-point polyline, which under-reads a 10 mm-radius circle by about 0.025 mm.
#[test]
fn measure_length_integrates_a_circular_edge_exactly() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "Wave4Cylinder");
    let mut eval = PartEvaluationService::new();
    let mut sk = oblikovati_sketch::Sketch2D::default();
    let center = oblikovati_sketch::SketchEntityId(1);
    sk.add_point(center, [0.0, 0.0]).unwrap();
    sk.add_circle(oblikovati_sketch::SketchEntityId(2), center, 1.0)
        .unwrap();
    let sk_id = doc
        .add_sketch("CylSketch", oblikovati_sketch::SketchPlane::xy(), sk)
        .unwrap();
    let profiles = doc
        .discover_sketch_profiles(sk_id, crate::eval::default_part_policy())
        .unwrap();
    let extrude =
        PartFeatureDefinition::extrude_new_body(sk_id, profiles[0].selection(), 2.0, 0.0).unwrap();
    let _ = doc.append_feature("Cyl", extrude).unwrap();
    let refs = call_part(&mut doc, &mut eval, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let circle_mm = 20.0 * std::f64::consts::PI;
    let lengths: Vec<f64> = refs["bodies"][0]["edges"]
        .as_array()
        .unwrap()
        .iter()
        .map(|e| {
            let req = json!({ "bodyIndex": 0, "type": "length", "keyA": e["key"] });
            call_part(&mut doc, &mut eval, METHOD_ANALYSIS_MEASURE, req)["value"]
                .as_f64()
                .unwrap()
        })
        .collect();
    let exact = lengths.iter().any(|l| (l - circle_mm).abs() < 1.0e-9);
    assert!(exact, "expected a {circle_mm} mm circle among {lengths:?}");
}

#[test]
fn measure_loop_length_uses_canonical_incident_face_on_rectangular_box() {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "RectBoxPart");
    let mut eval = PartEvaluationService::new();
    append_primitive_box(&mut doc, "RectBox", [0.0, 0.0, 0.0], [4.0, 2.0, 1.0]);
    let refs = call_part(&mut doc, &mut eval, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let faces = collect_ref_keys(&refs["bodies"][0]["faces"]);
    let perims: Vec<f64> = faces
        .iter()
        .map(|k| measure_val(&mut doc, &mut eval, "loopLength", k))
        .collect();
    for expected in [60.0, 100.0, 120.0] {
        assert!(perims.iter().any(|p| (p - expected).abs() < 1.0e-6));
    }
    assert_edge_loop_matches_canonical_face(&mut doc, &mut eval, &refs);
}

fn assert_edge_loop_matches_canonical_face(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    refs: &Value,
) {
    let evaluated = eval.evaluate(doc).unwrap();
    let (_, solid) = evaluated.evaluation().ordered_body_slots().next().unwrap();
    let checked: usize = collect_ref_keys(&refs["bodies"][0]["edges"])
        .into_iter()
        .filter(|ek| check_distinct_edge_loop(doc, eval, solid, &evaluated, ek))
        .count();
    assert!(checked > 0, "expected distinct-perimeter adjacent faces");
}

fn check_distinct_edge_loop(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    solid: &crate::kernel::NamedSolid,
    ev: &crate::eval::EvaluatedPart,
    ek: &str,
) -> bool {
    let inc = solid
        .incident_face_keys_for_edge(ev.scope(), ev.document_guid(), ek)
        .unwrap();
    let f0 = measure_val(doc, eval, "loopLength", &inc[0]);
    if (f0 - measure_val(doc, eval, "loopLength", &inc[1])).abs() <= 1.0 {
        return false;
    }
    let got = measure_val(doc, eval, "loopLength", ek);
    assert!((got - f0).abs() < 1.0e-6, "got {got}, want {f0}");
    true
}

#[test]
fn measure_loop_length_face_measures_only_outer_wire_excluding_inner_hole() {
    let (mut doc, mut eval) = new_holed_plate_part();
    let refs = call_part(&mut doc, &mut eval, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let face_loops: Vec<f64> = collect_ref_keys(&refs["bodies"][0]["faces"])
        .iter()
        .map(|k| measure_val(&mut doc, &mut eval, "loopLength", k))
        .collect();
    assert!(
        face_loops.iter().any(|p| (p - 160.0).abs() < 1.0e-4),
        "expected outer-wire-only 160 mm loop (not 160+10pi) among {face_loops:?}"
    );
}

fn new_holed_plate_part() -> (PartDocument, PartEvaluationService) {
    let mut doc = PartDocument::new(DocumentId::new(1).unwrap(), "HoledPlate");
    let mut sk = oblikovati_sketch::Sketch2D::default();
    add_rect_with_center_hole(&mut sk);
    let sk_id = doc
        .add_sketch("PlateSketch", oblikovati_sketch::SketchPlane::xy(), sk)
        .unwrap();
    let profiles = doc
        .discover_sketch_profiles(sk_id, crate::eval::default_part_policy())
        .unwrap();
    let holed = profiles
        .iter()
        .find(|p| !p.holes.is_empty())
        .expect("holed plate profile");
    let ext = PartFeatureDefinition::extrude_new_body(sk_id, holed.selection(), 1.0, 0.0).unwrap();
    let _ = doc.append_feature("Plate", ext).unwrap();
    (doc, PartEvaluationService::new())
}

fn add_rect_with_center_hole(sk: &mut oblikovati_sketch::Sketch2D) {
    use oblikovati_sketch::SketchEntityId as Id;
    let pts = [
        (1, [0.0, 0.0]),
        (2, [4.0, 0.0]),
        (3, [4.0, 4.0]),
        (4, [0.0, 4.0]),
    ];
    for (id, xy) in pts {
        sk.add_point(Id(id), xy).unwrap();
    }
    for (id, a, b) in [(5, 1, 2), (6, 2, 3), (7, 3, 4), (8, 4, 1)] {
        sk.add_line(Id(id), [Id(a), Id(b)]).unwrap();
    }
    sk.add_point(Id(9), [2.0, 2.0]).unwrap();
    sk.add_circle(Id(10), Id(9), 0.5).unwrap();
}

#[test]
fn edge_geometry_and_measure_reject_blank_and_invalid_keys() {
    let (mut doc, mut eval) = new_part_with_two_boxes();
    let refs = call_part(&mut doc, &mut eval, METHOD_MODEL_REFERENCE_KEYS, json!({}));
    let edge_key = refs["bodies"][0]["edges"][0]["key"].as_str().unwrap();
    let face_key = refs["bodies"][0]["faces"][0]["key"].as_str().unwrap();
    assert_measure_rejects_blank_keys(&mut doc, &mut eval, edge_key);
    assert_measure_area_and_angle_reject_bad_keys(&mut doc, &mut eval, face_key);
    assert_edge_geometry_rejects_bad_keys(&mut doc, &mut eval);
}

fn assert_measure_rejects_blank_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    edge_key: &str,
) {
    let cases = [
        ("distance", edge_key, "", "keyB"),
        ("length", "  ", "", "keyA"),
        ("loopLength", "", "", "keyA"),
    ];
    for (ty, key_a, key_b, expected) in cases {
        let req = json!({ "bodyIndex": 0, "type": ty, "keyA": key_a, "keyB": key_b });
        assert_wire_rejects(doc, eval, METHOD_ANALYSIS_MEASURE, req, expected);
    }
}

fn assert_measure_area_and_angle_reject_bad_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    face_key: &str,
) {
    let cases = [
        ("area", "", "", "keyA"),
        ("area", "bad-face", "", "bad-face"),
        ("angle", "", "", "keyA"),
        ("angle", face_key, "", "keyA"),
        ("angle", face_key, "bad", "bad"),
    ];
    for (ty, key_a, key_b, expected) in cases {
        let req = json!({ "bodyIndex": 0, "type": ty, "keyA": key_a, "keyB": key_b });
        assert_wire_rejects(doc, eval, METHOD_ANALYSIS_MEASURE, req, expected);
    }
}

fn assert_edge_geometry_rejects_bad_keys(doc: &mut PartDocument, eval: &mut PartEvaluationService) {
    let blank = json!({ "bodyIndex": 0, "edgeKey": "  ", "asNurbs": false });
    assert_wire_rejects(doc, eval, METHOD_BODY_EDGE_GEOMETRY, blank, "edgeKey");
    let invalid = json!({ "bodyIndex": 0, "edgeKey": "not-an-edge", "asNurbs": false });
    assert_wire_rejects(doc, eval, METHOD_BODY_EDGE_GEOMETRY, invalid, "not-an-edge");
}

fn assert_wire_rejects(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    req: Value,
    expected: &str,
) {
    let err = PartFeatureSlice::dispatch_wire(doc, eval, method, &req.to_string())
        .unwrap_err()
        .to_string();
    assert!(err.contains(expected), "expected {expected:?} in {err}");
}

fn collect_ref_keys(arr: &Value) -> Vec<String> {
    arr.as_array()
        .unwrap()
        .iter()
        .map(|item| item["key"].as_str().unwrap().to_owned())
        .collect()
}

fn measure_val(doc: &mut PartDocument, eval: &mut PartEvaluationService, ty: &str, k: &str) -> f64 {
    let req = json!({ "bodyIndex": 0, "type": ty, "keyA": k });
    call_part(doc, eval, METHOD_ANALYSIS_MEASURE, req)["value"]
        .as_f64()
        .unwrap()
}

#[test]
fn measure_angle_supports_three_vertex_key_c_and_rejects_sphere_seam_loop() {
    let (mut doc, mut eval) = new_part_with_two_boxes();
    let verts = first_body_vertex_keys(&mut doc, &mut eval);
    let req = json!({
        "bodyIndex": 0, "type": "angle",
        "keyA": verts[0], "keyB": verts[1], "keyC": verts[2]
    });
    let deg = call_part(&mut doc, &mut eval, METHOD_ANALYSIS_MEASURE, req)["value"]
        .as_f64()
        .unwrap();
    assert!(deg.is_finite() && deg > 0.0 && deg <= 180.0, "got {deg}");
    let dup = json!({
        "bodyIndex": 0, "type": "angle",
        "keyA": verts[0], "keyB": verts[0], "keyC": verts[2]
    });
    assert_wire_rejects(
        &mut doc,
        &mut eval,
        METHOD_ANALYSIS_MEASURE,
        dup,
        "coincident",
    );
    assert_closed_sphere_loop_length_errors();
}

fn first_body_vertex_keys(doc: &mut PartDocument, eval: &mut PartEvaluationService) -> Vec<String> {
    let ev = eval.evaluate(doc).unwrap();
    let (_, solid) = ev.evaluation().ordered_body_slots().next().unwrap();
    solid
        .subentity_reference_keys(ev.scope(), ev.document_guid())
        .unwrap()
        .into_iter()
        .filter(|raw| {
            oblikovati_foundation::ReferenceEnvelope::decode(raw).is_ok_and(|e| e.kind == 3)
        })
        .map(|raw| crate::kernel::body_queries::hex_key(&raw))
        .collect()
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
