// SPDX-License-Identifier: GPL-2.0-only
//! Continuation of Wave 4A end-to-end integration tests.

use super::*;

#[test]
fn w4a_freeform_get_cage_and_convert_to_nurbs() {
    let (mut files, doc_id, mut guids, mut replay, mut brep) = fresh_part();
    let freeform_id = {
        let prepared = {
            let snapshot = files.workspace().session(doc_id).unwrap().snapshot();
            let spec = FreeformBoxSpec {
                length_cm: 6.0,
                width_cm: 4.0,
                height_cm: 2.0,
                ..FreeformBoxSpec::default()
            };
            prepare_freeform_box(snapshot, spec, true).expect("prepare freeform box")
        };
        files
            .commands(doc_id)
            .unwrap()
            .run("Add Freeform Box", |snapshot, ids| {
                prepared.create(snapshot, ids)
            })
            .expect("create freeform box")
            .0
    };

    let host = FileHost::new(&mut files, &mut guids, "w4a")
        .with_part_topology(&mut replay)
        .with_transient_brep(&mut brep);
    let client = Client::new(host);

    let _ = client
        .freeform()
        .set_level(&SetFreeformLevelArgs {
            id: freeform_id,
            level: 2,
        })
        .expect("setLevel");
    let _ = client
        .freeform()
        .move_vertices(&MoveFreeformVerticesArgs {
            id: freeform_id,
            vertices: Some(vec![0]),
            translation: [1.0, 0.0, 0.0],
        })
        .expect("moveVertices");
    let _ = client
        .freeform()
        .crease_edges(&CreaseFreeformEdgesArgs {
            id: freeform_id,
            edges: Some(vec![[0, 1]]),
            sharpness: 1.0,
        })
        .expect("creaseEdges");

    let cage = client
        .freeform()
        .get_cage(&FreeformGetCageArgs { id: freeform_id })
        .expect("freeform.getCage");
    assert_eq!(cage.id, freeform_id);
    assert_eq!(cage.level, 2);
    let verts = cage.vertices.expect("cage vertices");
    assert_eq!(verts.len(), 8);
    approx(verts[0][0], -2.0, 1e-6);
    assert_eq!(cage.faces.as_ref().map(Vec::len), Some(6));
    let creases = cage.creased_edges.expect("creased edges");
    assert_eq!(creases.len(), 1);
    assert_eq!((creases[0].a, creases[0].b), (0, 1));
    approx(creases[0].sharpness, 1.0, 1e-6);

    let converted = client
        .freeform()
        .convert_to_nurbs(&FreeformConvertToNurbsArgs {
            id: freeform_id,
            replace: true,
            name: "SubdAsNurbs".into(),
        })
        .expect("freeform.convertToNurbs");
    assert_eq!(converted.feature.feature_info.name, "SubdAsNurbs");
    assert!(!converted.outputs.body_key.is_empty());
    let face_keys = converted.outputs.face_keys.expect("nurbs faceKeys");
    assert!(!face_keys.is_empty());

    let fg = client
        .body()
        .face_geometry(&BodyFaceGeometryArgs {
            body_index: 0,
            body_key: converted.outputs.body_key.clone(),
            face_key: face_keys[0].clone(),
            as_nurbs: true,
        })
        .expect("body.faceGeometry on converted NURBS");
    assert_eq!(fg.surface.kind, "bspline");
    assert!(fg.surface.b_spline.is_some());
}

#[test]
fn w4a_typed_client_v0169_wave2a_endpoints_round_trip() {
    let (mut files, mut guids, mut replay, extrude) = part_with_4x2x3_cm_block();
    let mut brep = TransientBrepRegistry::new();
    let host = FileHost::new(&mut files, &mut guids, "w4a")
        .with_part_topology(&mut replay)
        .with_extrusion(&extrude)
        .with_transient_brep(&mut brep);
    let client = Client::new(host);

    let bodies = client
        .body()
        .list(&EmptyObject {})
        .expect("body.list")
        .bodies
        .unwrap();
    assert_eq!(bodies.len(), 1);
    assert_eq!(bodies[0].kind, "solid");
    assert!(bodies[0].solid);
    let bkey = bodies[0].key.clone();
    let fkey = bodies[0].face_keys.as_ref().unwrap()[0].clone();
    let ekey = bodies[0].edge_keys.as_ref().unwrap()[0].clone();

    let eg = client
        .body()
        .edge_geometry(&BodyEdgeGeometryArgs {
            body_index: 0,
            body_key: bkey.clone(),
            edge_key: ekey.clone(),
            as_nurbs: true,
        })
        .expect("body.edgeGeometry");
    assert_eq!(eg.curve.kind, "bspline");
    assert!(eg.curve.b_spline.is_some());

    let fg = client
        .body()
        .face_geometry(&BodyFaceGeometryArgs {
            body_index: 0,
            body_key: bkey.clone(),
            face_key: fkey.clone(),
            as_nurbs: true,
        })
        .expect("body.faceGeometry");
    assert_eq!(fg.surface.kind, "bspline");

    let def = client
        .transient_b_rep()
        .to_definition(&BrepToDefinitionArgs {
            body_index: 0,
            body_key: bkey.clone(),
            as_nurbs: true,
        })
        .expect("brep.toDefinition");
    assert_eq!(def.definition.faces.as_ref().map(Vec::len), Some(6));

    let ee = client
        .body()
        .edge_evaluate(&BodyEdgeEvaluateArgs {
            body_index: 0,
            body_key: bkey.clone(),
            edge_key: ekey,
            mode: EDGE_EVAL_CURVATURE.into(),
            inputs: Some(vec![0.5]),
        })
        .expect("body.edgeEvaluate");
    assert_eq!(ee.curvatures.as_ref().map(Vec::len), Some(1));

    let fe = client
        .body()
        .face_evaluate(&FaceEvaluateArgs {
            body_index: 0,
            body_key: bkey,
            face_key: fkey,
            mode: FACE_EVAL_CURVATURE.into(),
            inputs: Some(vec![0.5, 0.5]),
        })
        .expect("body.faceEvaluate curvature");
    assert_eq!(fe.curvature.as_ref().map(Vec::len), Some(1));
}
