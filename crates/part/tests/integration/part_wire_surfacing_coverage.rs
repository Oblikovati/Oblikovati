// SPDX-License-Identifier: GPL-2.0-only
//! Tier-2 integration coverage for `PartFeatureSlice::dispatch_wire` across body display &
//! spatial/tessellation queries, surfacing inspection & precision locators, geometric measure &
//! continuity, Studio collections, and Freeform SubD cage editing (#4307).

use crate::support::{part_doc, rect_sketch, xy_at_z};
use oblikovati_api::wire::{
    AnalysisContinuityArgs, BodyEdgeEvaluateArgs, BodyEdgeGeometryArgs, BodyIndexArgs,
    BodyRangeBoxArgs, BodyRenameArgs, BodySetVisibleArgs, CalculateFacetsArgs,
    CalculateStrokesArgs, ContinuityEntityRef, ConvexityEdgesArgs, DeviationMapArgs,
    DiagnosticShadingArgs, FACE_EVAL_CURVATURE, FACE_EVAL_SECOND_DERIVATIVES, FaceEvaluateArgs,
    FaceFacetsArgs, FindUsingRayArgs, IsPointInsideArgs, LocateUsingPointArgs,
    METHOD_ANALYSIS_CONTINUITY, METHOD_ANALYSIS_MEASURE, METHOD_BODY_CALCULATE_FACETS,
    METHOD_BODY_CALCULATE_STROKES, METHOD_BODY_CONVEXITY_EDGES, METHOD_BODY_EDGE_EVALUATE,
    METHOD_BODY_EDGE_GEOMETRY, METHOD_BODY_FACE_EVALUATE, METHOD_BODY_FIND_USING_RAY,
    METHOD_BODY_IS_POINT_INSIDE, METHOD_BODY_LIST, METHOD_BODY_LOCATE_USING_POINT,
    METHOD_BODY_MINIMUM_DISTANCE, METHOD_BODY_RANGE_BOX, METHOD_BODY_RENAME,
    METHOD_BODY_SET_VISIBLE, METHOD_BODY_SHELLS, METHOD_BODY_VALIDATE, METHOD_BODY_WIRES,
    METHOD_FACE_CALCULATE_FACETS, METHOD_FACE_CALCULATE_STROKES, METHOD_INSPECT_DEVIATION_MAP,
    METHOD_INSPECT_SET_DIAGNOSTIC_SHADING, METHOD_MODEL_REFERENCE_KEYS, METHOD_WORK_SURFACES_LIST,
    MeasureArgs, MinimumDistanceArgs, ValidateBodyArgs,
};
use oblikovati_part::{
    PartDocument, PartEvaluationService, PartFeatureDefinition, PartFeatureSlice,
};
use serde::Serialize;
use serde_json::{Value, json};

fn wire_ok<T: Serialize>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    req: &T,
) -> Value {
    let raw = serde_json::to_string(req).unwrap();
    let reply = PartFeatureSlice::dispatch_wire(doc, eval, method, &raw)
        .unwrap_or_else(|e| panic!("wire {method} failed: {e}"));
    serde_json::from_str(&reply).unwrap()
}

fn wire_err_assert<T: Serialize>(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    method: &str,
    req: &T,
) {
    let raw = serde_json::to_string(req).unwrap();
    assert!(
        PartFeatureSlice::dispatch_wire(doc, eval, method, &raw).is_err(),
        "expected wire {method} to fail"
    );
}

fn two_box_fixture() -> (PartDocument, PartEvaluationService) {
    let mut doc = part_doc(910, "TwoBoxes");
    let (s1, sel1) = rect_sketch(0.0, 0.0, 4.0, 4.0);
    let sk1 = doc.add_sketch("S1", xy_at_z(0.0), s1).unwrap();
    doc.append_feature(
        "BoxA",
        PartFeatureDefinition::extrude_new_body(sk1, sel1, 3.0, 0.0).unwrap(),
    )
    .unwrap();
    let (s2, sel2) = rect_sketch(6.0, 0.0, 4.0, 4.0);
    let sk2 = doc.add_sketch("S2", xy_at_z(0.0), s2).unwrap();
    doc.append_feature(
        "BoxB",
        PartFeatureDefinition::extrude_new_body(sk2, sel2, 3.0, 0.0).unwrap(),
    )
    .unwrap();
    (doc, PartEvaluationService::new())
}

#[test]
fn wire_body_display_spatial_tessellation_and_reference_key_queries() {
    let (mut doc, mut eval) = two_box_fixture();
    let (body_key, face_a, face_b, edge_a) = verify_body_list_and_ref_keys(&mut doc, &mut eval);
    verify_body_display_and_spatial(&mut doc, &mut eval, &body_key, &edge_a);
    verify_body_and_face_tessellation(&mut doc, &mut eval, &face_a, &face_b);
}

fn verify_body_list_and_ref_keys(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
) -> (String, String, String, String) {
    let list = wire_ok(doc, eval, METHOD_BODY_LIST, &json!({}));
    let bodies = list["bodies"].as_array().unwrap();
    assert_eq!(bodies.len(), 2);
    let body_key = bodies[0]["key"].as_str().unwrap().to_owned();
    let _ = wire_ok(doc, eval, METHOD_WORK_SURFACES_LIST, &json!({}));
    let refs = wire_ok(doc, eval, METHOD_MODEL_REFERENCE_KEYS, &json!({}));
    let b0 = &refs["bodies"][0];
    let face_a = b0["faces"][0]["key"].as_str().unwrap().to_owned();
    let face_b = b0["faces"][1]["key"].as_str().unwrap().to_owned();
    let edge_a = b0["edges"][0]["key"].as_str().unwrap().to_owned();
    (body_key, face_a, face_b, edge_a)
}

fn verify_body_display_and_spatial(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    body_key: &str,
    edge_a: &str,
) {
    let renamed = wire_ok(
        doc,
        eval,
        METHOD_BODY_RENAME,
        &BodyRenameArgs {
            body_index: 0,
            name: "Housing".into(),
        },
    );
    assert_eq!(renamed["name"], "Housing");
    let reset = wire_ok(
        doc,
        eval,
        METHOD_BODY_RENAME,
        &BodyRenameArgs {
            body_index: 0,
            name: String::new(),
        },
    );
    assert_eq!(reset["name"], "Solid1");
    let vis = wire_ok(
        doc,
        eval,
        METHOD_BODY_SET_VISIBLE,
        &BodySetVisibleArgs {
            body_index: 0,
            visible: false,
        },
    );
    assert_eq!(vis["visible"], false);

    let rb = wire_ok(
        doc,
        eval,
        METHOD_BODY_RANGE_BOX,
        &BodyRangeBoxArgs {
            body_index: 0,
            body_key: body_key.into(),
            precise: true,
            oriented: true,
        },
    );
    assert!(rb.is_object());
    let inside = wire_ok(
        doc,
        eval,
        METHOD_BODY_IS_POINT_INSIDE,
        &IsPointInsideArgs {
            body_index: 0,
            point: Some(vec![2.0, 2.0, 1.5]),
            ..IsPointInsideArgs::default()
        },
    );
    assert_eq!(inside["containment"], "inside");
    let valid = wire_ok(
        doc,
        eval,
        METHOD_BODY_VALIDATE,
        &ValidateBodyArgs {
            body_index: 0,
            check_level: 1,
        },
    );
    assert_eq!(valid["valid"], true);
    let _ = wire_ok(
        doc,
        eval,
        METHOD_BODY_SHELLS,
        &BodyIndexArgs { body_index: 0 },
    );
    let _ = wire_ok(
        doc,
        eval,
        METHOD_BODY_WIRES,
        &BodyIndexArgs { body_index: 0 },
    );
    for col in ["allConvex", "allConcave", "tangentiallyConnected"] {
        let _ = wire_ok(
            doc,
            eval,
            METHOD_BODY_CONVEXITY_EDGES,
            &ConvexityEdgesArgs {
                body_index: 0,
                collection: col.into(),
            },
        );
    }
    let eg = wire_ok(
        doc,
        eval,
        METHOD_BODY_EDGE_GEOMETRY,
        &BodyEdgeGeometryArgs {
            body_index: 0,
            body_key: body_key.into(),
            edge_key: edge_a.into(),
            as_nurbs: true,
        },
    );
    assert!(eg.is_object());
    let ray = wire_ok(
        doc,
        eval,
        METHOD_BODY_FIND_USING_RAY,
        &FindUsingRayArgs {
            body_index: 0,
            origin: Some(vec![2.0, 2.0, 10.0]),
            direction: Some(vec![0.0, 0.0, -1.0]),
            radius: 0.05,
            find_first_only: true,
        },
    );
    assert!(ray.is_object());
}

fn verify_body_and_face_tessellation(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    face_a: &str,
    face_b: &str,
) {
    let bf = wire_ok(
        doc,
        eval,
        METHOD_BODY_CALCULATE_FACETS,
        &CalculateFacetsArgs {
            body_index: 0,
            tolerance: 0.05,
            include_texture_map: true,
        },
    );
    assert!(bf["vertexCount"].as_i64().unwrap() > 0);
    let _ = wire_ok(
        doc,
        eval,
        METHOD_BODY_CALCULATE_STROKES,
        &CalculateStrokesArgs {
            body_index: 0,
            tolerance: 0.05,
        },
    );
    let ff = wire_ok(
        doc,
        eval,
        METHOD_FACE_CALCULATE_FACETS,
        &FaceFacetsArgs {
            body_index: 0,
            face_key: face_a.into(),
            tolerance: 0.05,
        },
    );
    assert!(ff["vertexCount"].as_i64().unwrap() > 0);
    let _ = wire_ok(
        doc,
        eval,
        METHOD_FACE_CALCULATE_STROKES,
        &FaceFacetsArgs {
            body_index: 0,
            face_key: face_b.into(),
            tolerance: 0.05,
        },
    );
}

#[test]
fn wire_surfacing_inspect_locators_measure_and_continuity() {
    let (mut doc, mut eval) = two_box_fixture();
    let (body_key, face_a, face_b, edge_a) = verify_body_list_and_ref_keys(&mut doc, &mut eval);
    verify_diagnostic_shading_and_face_eval(&mut doc, &mut eval, &body_key, &face_a);
    verify_deviation_and_locators(&mut doc, &mut eval, &body_key, &face_a, &edge_a);
    verify_measure_and_continuity(&mut doc, &mut eval, &face_a, &face_b, &edge_a);
}

fn verify_diagnostic_shading_and_face_eval(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    body_key: &str,
    face_a: &str,
) {
    let zebra = wire_ok(
        doc,
        eval,
        METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
        &DiagnosticShadingArgs {
            mode: "zebra".into(),
            stripe_count: 16,
            ..DiagnosticShadingArgs::default()
        },
    );
    assert_eq!(zebra["active"], true);
    wire_err_assert(
        doc,
        eval,
        METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
        &DiagnosticShadingArgs {
            mode: "zebra".into(),
            stripe_direction: Some(vec![0.0, 0.0, 1.0]),
            ..DiagnosticShadingArgs::default()
        },
    );
    let off = wire_ok(
        doc,
        eval,
        METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
        &DiagnosticShadingArgs {
            mode: "off".into(),
            ..DiagnosticShadingArgs::default()
        },
    );
    assert_eq!(off["active"], false);
    wire_err_assert(
        doc,
        eval,
        METHOD_INSPECT_SET_DIAGNOSTIC_SHADING,
        &DiagnosticShadingArgs {
            mode: "bogus".into(),
            ..DiagnosticShadingArgs::default()
        },
    );

    for mode in ["", FACE_EVAL_CURVATURE, FACE_EVAL_SECOND_DERIVATIVES] {
        let fe = wire_ok(
            doc,
            eval,
            METHOD_BODY_FACE_EVALUATE,
            &FaceEvaluateArgs {
                body_index: 0,
                body_key: body_key.into(),
                face_key: face_a.into(),
                mode: mode.into(),
                inputs: Some(vec![0.5, 0.5]),
            },
        );
        assert!(fe["paramRange"].as_array().is_some());
    }
}

fn verify_deviation_and_locators(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    body_key: &str,
    face_a: &str,
    edge_a: &str,
) {
    let dev = wire_ok(
        doc,
        eval,
        METHOD_INSPECT_DEVIATION_MAP,
        &DeviationMapArgs {
            source_body_key: body_key.into(),
            source_face_keys: Some(vec![face_a.into()]),
            sample_density: 3,
            ..DeviationMapArgs::default()
        },
    );
    assert!(dev["sampleCount"].as_i64().unwrap() > 0);
    wire_err_assert(
        doc,
        eval,
        METHOD_INSPECT_DEVIATION_MAP,
        &DeviationMapArgs {
            sample_density: 99,
            ..DeviationMapArgs::default()
        },
    );

    let ee = wire_ok(
        doc,
        eval,
        METHOD_BODY_EDGE_EVALUATE,
        &BodyEdgeEvaluateArgs {
            body_index: 0,
            edge_key: edge_a.into(),
            ..BodyEdgeEvaluateArgs::default()
        },
    );
    assert!(ee["paramRange"].as_array().is_some());
    let _ = wire_ok(
        doc,
        eval,
        METHOD_BODY_LOCATE_USING_POINT,
        &LocateUsingPointArgs {
            body_index: 0,
            point: Some(vec![0.0, 0.0, 0.0]),
            entity_kind: "vertex".into(),
            proximity_tolerance: 0.1,
        },
    );
    let md = wire_ok(
        doc,
        eval,
        METHOD_BODY_MINIMUM_DISTANCE,
        &MinimumDistanceArgs {
            body_index: 0,
            points: Some(vec![10.0, 2.0, 1.5]),
            radius: 0.0,
        },
    );
    assert!(md["distance"].as_f64().unwrap() > 0.0);
}

fn verify_measure_and_continuity(
    doc: &mut PartDocument,
    eval: &mut PartEvaluationService,
    face_a: &str,
    face_b: &str,
    edge_a: &str,
) {
    for (mtype, ka, kb) in [
        ("area", face_a, ""),
        ("length", edge_a, ""),
        ("loopLength", face_a, ""),
        ("distance", face_a, face_b),
        ("minDistance", edge_a, face_b),
        ("angle", face_a, face_b),
    ] {
        let m = wire_ok(
            doc,
            eval,
            METHOD_ANALYSIS_MEASURE,
            &MeasureArgs {
                type_: mtype.into(),
                body_index: 0,
                key_a: ka.into(),
                key_b: kb.into(),
                ..MeasureArgs::default()
            },
        );
        assert!(m["value"].as_f64().unwrap().is_finite());
    }
    let cont = wire_ok(
        doc,
        eval,
        METHOD_ANALYSIS_CONTINUITY,
        &AnalysisContinuityArgs {
            a: ContinuityEntityRef {
                body_index: 0,
                edge_key: edge_a.into(),
                ..ContinuityEntityRef::default()
            },
            b: ContinuityEntityRef {
                body_index: 0,
                edge_key: edge_a.into(),
                ..ContinuityEntityRef::default()
            },
            samples: 5,
            ..AnalysisContinuityArgs::default()
        },
    );
    assert_eq!(cont["mode"], "surfaceEdge");
}
