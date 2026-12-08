// SPDX-License-Identifier: GPL-2.0-only
//! Cross-Tool Probe P8 (#4253, #4261): Stitch an Extrude surface (`OffsetSrf1`) and a `Surfacing`
//! (`Skin1`) surface sharing an edge, thicken the stitched L-shell to a solid, and fillet the
//! shared corner edge with a G1 rolling-ball fillet.

use super::{
    add_feature, assert_healthy, create_doc, extrude_centered_box, hex_decode, new_harness,
    thicken_inputs,
};
use crate::body_brep::{TestExtrudeAccess, wire_call};
use oblikovati_api::{json::EmptyObject, wire::*};
use oblikovati_automation::{
    FileHost, FilletEdgeSetInput, FilletV2Inputs, prepare_fillet_v2,
    prepare_thicken_offset_definition,
};
use oblikovati_model::{
    feature::{
        fillet_options::{FilletAdvancedOptions, FilletContinuity, FilletMode},
        thicken_offset::ThickenOutputMode,
    },
    surfacing::NurbsCurve3D,
};
use serde_json::json;

#[test]
fn probe_p8_fillet_across_extrude_surface_and_skin_surface() {
    let (mut files, mut guids, policy, mut replay, mut registry, mut factory) = new_harness(800);
    let extrude = TestExtrudeAccess(policy);

    let doc_id = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        let doc_id = create_doc(&host, "part", "probe-p8-fillet-across");

        extrude_centered_box(&host, "100 mm", "100 mm", "20 mm");
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let solid_key = hex_decode(&bodies.bodies.as_ref().unwrap()[0].key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let z2_face_key = hex_decode(
            &refs.bodies.as_ref().unwrap()[0]
                .faces
                .as_ref()
                .unwrap()
                .iter()
                .find(|f| (f.point.as_ref().unwrap()[2] - 2.0).abs() < 1e-4)
                .expect("z=2 face")
                .key,
        );
        drop(host);

        let inputs = thicken_inputs(
            solid_key,
            vec![z2_face_key],
            ThickenOutputMode::Surface,
            0.0,
        );
        let prepared = prepare_thicken_offset_definition(
            files.workspace().session(doc_id).unwrap().snapshot(),
            &inputs,
        )
        .expect("prepare OffsetSrf1");
        files
            .commands(doc_id)
            .unwrap()
            .run("Offset Surface", |snap, ids| prepared.create(snap, ids))
            .expect("commit OffsetSrf1");
        doc_id
    };

    let (stitched_key, stitched_faces) = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([10.0, 10.0, 2.0], [10.0, 0.0, 2.0]),
                    NurbsCurve3D::line([10.0, 10.0, 7.0], [10.0, 0.0, 7.0]),
                ]
            }),
        );
        add_feature(
            &host,
            featureargs::KIND_STITCH,
            json!({
                "surfaceRefs": ["OffsetSrf1", "Skin1"],
                "tolerance": "0.01 mm",
                "maintainAsSurface": true
            }),
        );
        assert_healthy(&host);

        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let stitched_key = hex_decode(&bodies.bodies.as_ref().unwrap().last().unwrap().key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let stitched_body = refs.bodies.as_ref().unwrap().last().expect("stitched body");
        let face_keys: Vec<Vec<u8>> = stitched_body
            .faces
            .as_ref()
            .unwrap()
            .iter()
            .map(|f| hex_decode(&f.key))
            .collect();
        assert_eq!(face_keys.len(), 2, "stitched L-shell must have 2 faces");
        (stitched_key, face_keys)
    };

    let inputs = thicken_inputs(stitched_key, stitched_faces, ThickenOutputMode::Solid, 0.5);
    let prepared = prepare_thicken_offset_definition(
        files.workspace().session(doc_id).unwrap().snapshot(),
        &inputs,
    )
    .expect("prepare thicken stitched");
    files
        .commands(doc_id)
        .unwrap()
        .run("Thicken Stitched", |snap, ids| prepared.create(snap, ids))
        .expect("commit thicken stitched");

    let (thick_key, shared_edge_key, before_faces) = {
        let host = FileHost::new(&mut files, &mut guids, "test")
            .with_observer_factory(&mut factory)
            .with_part_topology(&mut replay)
            .with_extrusion(&extrude)
            .with_transient_brep(&mut registry);
        assert_healthy(&host);

        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let thick_key = hex_decode(&bodies.bodies.as_ref().unwrap().last().unwrap().key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let thick_body = refs.bodies.as_ref().unwrap().last().expect("thick body");
        let before_faces = thick_body.faces.as_ref().unwrap().len();
        let shared_edge = thick_body
            .edges
            .as_ref()
            .unwrap()
            .iter()
            .find(|e| {
                let p = e.point.as_ref().unwrap();
                (p[0] - 10.0).abs() < 1e-2 && (p[1] - 5.0).abs() < 0.6 && (p[2] - 2.0).abs() < 1e-2
            })
            .expect("shared outer edge between OffsetSrf1 and Skin1");
        (thick_key, hex_decode(&shared_edge.key), before_faces)
    };

    let fillet_inputs = FilletV2Inputs {
        body: thick_key,
        mode: FilletMode::default(),
        continuity: FilletContinuity::Tangent,
        smooth_radius_transition: false,
        edge_sets: vec![FilletEdgeSetInput {
            edges: vec![shared_edge_key],
            radius: "1.5 mm".into(),
        }],
        variable_points: Vec::new(),
        corner_setback: None,
        advanced: FilletAdvancedOptions::default(),
    };
    let prepared_fillet = prepare_fillet_v2(
        files.workspace().session(doc_id).unwrap().snapshot(),
        &fillet_inputs,
    )
    .expect("prepare fillet across shared edge");
    files
        .commands(doc_id)
        .unwrap()
        .run("Fillet Shared Edge", |snap, ids| {
            prepared_fillet.create(snap, ids)
        })
        .expect("commit fillet");

    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_observer_factory(&mut factory)
        .with_part_topology(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut registry);
    assert_healthy(&host);

    let refs_after: ReferenceKeysResult =
        wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
    let after_faces = refs_after
        .bodies
        .as_ref()
        .unwrap()
        .last()
        .unwrap()
        .faces
        .as_ref()
        .unwrap()
        .len();
    assert!(
        after_faces > before_faces,
        "fillet should add G1 fillet face ({before_faces} -> {after_faces})"
    );
}
