// SPDX-License-Identifier: GPL-2.0-only
//! Focused wire tests for 3D sketch silhouette host-body context, plane-ref validation,
//! and `onFace` constraint persistence.
#![allow(unused_crate_dependencies)]

use oblikovati_api::wire::*;
use oblikovati_foundation::{RecipeIdAllocator, UnitsOfMeasure};
use oblikovati_parameters::ParameterSheet;
use oblikovati_sketch::{DocumentSketches, Sketch3D};
use serde_json::json;

fn call_cmd(
    sketches: &mut DocumentSketches,
    params: &ParameterSheet,
    ids: &mut RecipeIdAllocator,
    method: &str,
    body: serde_json::Value,
) -> serde_json::Value {
    let raw = serde_json::to_vec(&body).expect("encode");
    let reply = Sketch3D::dispatch_wire_command(sketches, params, ids, method, &raw)
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_slice(&reply).expect("decode")
}

#[test]
fn sketch3d_silhouette_uses_host_body_and_declines_missing_body_or_unknown_plane() {
    let mut sketches = DocumentSketches::default();
    let params = ParameterSheet::new(UnitsOfMeasure::default());
    let mut ids = RecipeIdAllocator::default();

    let _ = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_CREATE,
        json!({}),
    );
    let pt = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_ENTITY,
        json!({"sketchIndex": 0, "kind": "point", "points": [[1.0, 2.0, 3.0]]}),
    );
    let pt_id = pt["entityId"].as_u64().expect("pt");

    let bodies = vec![(
        "BoxBody".into(),
        vec![
            (
                b"top".to_vec(),
                [0.0, 0.0, 1.0],
                vec![
                    [[0.0, 0.0, 1.0], [2.0, 0.0, 1.0]],
                    [[2.0, 0.0, 1.0], [2.0, 2.0, 1.0]],
                    [[2.0, 2.0, 1.0], [0.0, 2.0, 1.0]],
                    [[0.0, 2.0, 1.0], [0.0, 0.0, 1.0]],
                ],
            ),
            (
                b"side".to_vec(),
                [0.0, -1.0, 0.0],
                vec![
                    [[0.0, 0.0, 1.0], [2.0, 0.0, 1.0]],
                    [[2.0, 0.0, 1.0], [2.0, 0.0, 0.0]],
                    [[2.0, 0.0, 0.0], [0.0, 0.0, 0.0]],
                    [[0.0, 0.0, 0.0], [0.0, 0.0, 1.0]],
                ],
            ),
        ],
    )];
    let sil_raw = serde_json::to_vec(&json!({
        "sketchIndex": 0, "kind": "silhouette", "faceRefs": ["BoxBody"], "viewDir": [0.0, 0.0, 1.0]
    }))
    .expect("encode");
    let sil_reply = Sketch3D::dispatch_wire_command_with_context(
        &mut sketches,
        &params,
        &mut ids,
        &bodies,
        &[],
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        &sil_raw,
    )
    .expect("silhouette with evaluated body");
    let sil_json: serde_json::Value = serde_json::from_slice(&sil_reply).expect("decode");
    assert_eq!(sil_json["healthy"], true);
    assert_eq!(
        sketches.spatial_sketches()[0].silhouette_curves()[0].body_name,
        "BoxBody"
    );

    let missing_sil = Sketch3D::dispatch_wire_command(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        &sil_raw,
    )
    .expect_err("silhouette without body must fail");
    assert!(missing_sil.0.contains("BoxBody"));

    let bad_plane = serde_json::to_vec(&json!({
        "sketchIndex": 0, "kind": "onFace", "faceRefs": ["WorkPlaneMissing"], "uv": [0.0, 0.0, 1.0, 1.0]
    }))
    .expect("encode");
    let plane_err = Sketch3D::dispatch_wire_command(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_SURFACE_CURVE,
        &bad_plane,
    )
    .expect_err("unknown plane ref must fail");
    assert!(plane_err.0.contains("WorkPlaneMissing"));

    let on_face = call_cmd(
        &mut sketches,
        &params,
        &mut ids,
        METHOD_SKETCH3_D_ADD_CONSTRAINT,
        json!({"sketchIndex": 0, "kind": "onFace", "entities": [pt_id], "faceRef": "xy"}),
    );
    assert_eq!(on_face["kind"], "onFace");
    assert_eq!(
        sketches.spatial_sketches()[0].on_face_constraints().len(),
        1
    );
}
