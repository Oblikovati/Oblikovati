// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end integration tests for the 8 advanced `brep.*` operations (#4217).
use super::{approx, part_with_4x2x3_cm_block, wire_call};
use oblikovati_api::{types::*, wire::*};
use oblikovati_automation::FileHost;

#[test]
fn brep_section_delete_faces_silhouette_offset_ruled_imprint_identical_and_definition() {
    let (mut files, mut guids, mut replay, extrude) = part_with_4x2x3_cm_block();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_update(&mut replay);

    // Create a 2x2x2 block at [0..2]^3
    let box1: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_CREATE_PRIMITIVE,
        &CreatePrimitiveArgs {
            kind: "block".into(),
            min: Some(vec![0.0, 0.0, 0.0]),
            max: Some(vec![2.0, 2.0, 2.0]),
            ..Default::default()
        },
    )
    .unwrap();

    // 1. brep.sectionWithPlane at z = 1.0
    let sec: BrepWiresResult = wire_call(
        &host,
        METHOD_BREP_SECTION_WITH_PLANE,
        &BrepSectionArgs {
            source: BrepBodyRef {
                handle: box1.handle,
                body_index: None,
            },
            plane_origin: Some(vec![0.0, 0.0, 1.0]),
            plane_normal: Some(vec![0.0, 0.0, 1.0]),
        },
    )
    .unwrap();
    assert!(sec.handle > 0);
    let sec_wires = sec.wires.as_ref().unwrap();
    assert!(!sec_wires.is_empty());
    for w in sec_wires {
        let pts = w.points.as_ref().unwrap();
        for triple in pts.as_chunks::<3>().0 {
            approx(triple[2], 1.0, 1e-4);
        }
    }

    // 2. brep.deleteFaces (drop 1 face -> 5 faces; keepInstead -> 2 faces)
    let copy_del: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_COPY,
        &BrepCopyArgs {
            source: BrepBodyRef {
                handle: box1.handle,
                body_index: None,
            },
        },
    )
    .unwrap();
    let after_drop: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_DELETE_FACES,
        &BrepDeleteFacesArgs {
            handle: copy_del.handle,
            face_keys: Some(vec!["face:0".into()]),
            keep_instead: false,
        },
    )
    .unwrap();
    assert_eq!(after_drop.stats.faces, 5);
    assert!(!after_drop.stats.solid);

    let after_keep: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_DELETE_FACES,
        &BrepDeleteFacesArgs {
            handle: copy_del.handle,
            face_keys: Some(vec!["face:1".into(), "face:2".into()]),
            keep_instead: true,
        },
    )
    .unwrap();
    assert_eq!(after_keep.stats.faces, 2);

    // 3. brep.silhouette on a cylinder (side face -> 2 silhouette generator edges)
    let cyl: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_CREATE_PRIMITIVE,
        &CreatePrimitiveArgs {
            kind: "cylinderCone".into(),
            bottom: Some(vec![0.0, 0.0, 0.0]),
            top: Some(vec![0.0, 0.0, 4.0]),
            bottom_radius: 1.0,
            top_radius: 1.0,
            ..Default::default()
        },
    )
    .unwrap();
    let sil: BrepWiresResult = wire_call(
        &host,
        METHOD_BREP_SILHOUETTE,
        &BrepSilhouetteArgs {
            source: BrepBodyRef {
                handle: cyl.handle,
                body_index: None,
            },
            face_key: "face:0".into(),
            view_direction: Some(vec![1.0, 0.0, 0.0]),
            include_boundary: true,
        },
    )
    .unwrap();
    assert!(sil.handle > 0);
    assert!(!sil.wires.as_ref().unwrap().is_empty());

    // 4. brep.offsetFaces on one face of box1
    let off: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_OFFSET_FACES,
        &BrepOffsetFacesArgs {
            source: BrepBodyRef {
                handle: box1.handle,
                body_index: None,
            },
            face_keys: Some(vec!["face:0".into()]),
            distance: 0.5,
            reverse: false,
            tolerance: 0.0,
        },
    )
    .unwrap();
    assert!(off.handle > 0);
    assert_eq!(off.stats.faces, 1);

    // 5. brep.createFromDefinition: invalid graph returns issues & handle 0
    let bad_def: BrepCreateFromDefinitionResult = wire_call(
        &host,
        METHOD_BREP_CREATE_FROM_DEFINITION,
        &BrepCreateFromDefinitionArgs {
            definition: BrepBodyDefinition {
                solid: false,
                vertices: Some(vec![BrepVertexDef {
                    position: Some(vec![0.0, 0.0]), // invalid: only 2 coords
                    associative_id: 0,
                }]),
                edges: None,
                faces: None,
                lumps: None,
            },
        },
    )
    .unwrap();
    assert_eq!(bad_def.handle, 0);
    assert!(!bad_def.issues.as_ref().unwrap().is_empty());

    // 6. brep.createFromDefinition: two free square wires at z = 0 and z = 2 -> brep.ruledSurface
    let w1_def = free_line_wire_definition(0.0);
    let w2_def = free_line_wire_definition(2.0);
    let w1: BrepCreateFromDefinitionResult = wire_call(
        &host,
        METHOD_BREP_CREATE_FROM_DEFINITION,
        &BrepCreateFromDefinitionArgs { definition: w1_def },
    )
    .unwrap();
    assert!(w1.issues.is_none());
    assert!(w1.handle > 0);
    let w2: BrepCreateFromDefinitionResult = wire_call(
        &host,
        METHOD_BREP_CREATE_FROM_DEFINITION,
        &BrepCreateFromDefinitionArgs { definition: w2_def },
    )
    .unwrap();
    assert!(w2.issues.is_none());
    assert!(w2.handle > 0);

    let ruled: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_RULED_SURFACE,
        &BrepRuledSurfaceArgs {
            section_one: BrepWireRef {
                body: BrepBodyRef {
                    handle: w1.handle,
                    body_index: None,
                },
                wire_index: 0,
            },
            section_two: BrepWireRef {
                body: BrepBodyRef {
                    handle: w2.handle,
                    body_index: None,
                },
                wire_index: 0,
            },
        },
    )
    .unwrap();
    assert!(ruled.handle > 0);
    assert!(ruled.stats.faces >= 1);

    // 7. brep.imprint on two overlapping blocks
    let box_shifted: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_CREATE_PRIMITIVE,
        &CreatePrimitiveArgs {
            kind: "block".into(),
            min: Some(vec![1.0, 0.0, 0.0]),
            max: Some(vec![3.0, 2.0, 2.0]),
            ..Default::default()
        },
    )
    .unwrap();
    let imp: BrepImprintResult = wire_call(
        &host,
        METHOD_BREP_IMPRINT,
        &BrepImprintArgs {
            body_one: BrepBodyRef {
                handle: box1.handle,
                body_index: None,
            },
            body_two: BrepBodyRef {
                handle: box_shifted.handle,
                body_index: None,
            },
            imprint_coincident_edges: true,
        },
    )
    .unwrap();
    assert!(imp.handle_one > 0);
    assert!(imp.handle_two > 0);
    assert!(imp.one_imprinted_edge_keys.is_some());

    // 8. brep.identicalBodies: box1 and box_shifted (both 2x2x2) match; doc block (4x2x3) is separate
    let identical: BrepIdenticalBodiesResult = wire_call(
        &host,
        METHOD_BREP_IDENTICAL_BODIES,
        &BrepIdenticalBodiesArgs {
            sources: Some(vec![
                BrepBodyRef {
                    handle: box1.handle,
                    body_index: None,
                },
                BrepBodyRef {
                    handle: box_shifted.handle,
                    body_index: None,
                },
                BrepBodyRef {
                    handle: 0,
                    body_index: Some(std::boxed::Box::new(0)),
                },
            ]),
            tolerance: 1e-4,
            match_topology: true,
            match_reflection: None,
        },
    )
    .unwrap();
    let groups = identical.groups.unwrap();
    assert_eq!(groups.len(), 2);
    assert_eq!(groups[0], Some(vec![0, 1]));
    assert_eq!(groups[1], Some(vec![2]));
}

fn free_line_wire_definition(z: f64) -> BrepBodyDefinition {
    BrepBodyDefinition {
        solid: false,
        vertices: Some(vec![
            BrepVertexDef {
                position: Some(vec![0.0, 0.0, z]),
                associative_id: 1,
            },
            BrepVertexDef {
                position: Some(vec![2.0, 0.0, z]),
                associative_id: 2,
            },
        ]),
        edges: Some(vec![BrepEdgeDef {
            curve: BrepCurveDef {
                kind: "lineSegment".into(),
                points: Some(vec![0.0, 0.0, z, 2.0, 0.0, z]),
                ..Default::default()
            },
            start_vertex: 0,
            end_vertex: 1,
            associative_id: 1,
        }]),
        faces: None,
        lumps: Some(vec![BrepLumpDef {
            shells: None,
            wires: Some(vec![BrepWireDef {
                edges: Some(vec![0]),
            }]),
        }]),
    }
}
