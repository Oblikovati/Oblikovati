// SPDX-License-Identifier: GPL-2.0-only
use super::{approx, part_with_4x2x3_cm_block, wire_call};
use oblikovati_api::{json::EmptyObject, wire::*};
use oblikovati_automation::FileHost;

#[test]
fn brep_transient_lifecycle_primitives_transform_and_booleans() {
    let (mut files, mut guids, mut replay, extrude) = part_with_4x2x3_cm_block();
    let host = FileHost::new(&mut files, &mut guids, "test")
        .with_extrusion(&extrude)
        .with_part_update(&mut replay);

    let empty: BrepListResult = wire_call(&host, METHOD_BREP_LIST, &EmptyObject {}).unwrap();
    assert!(empty.handles.is_none());

    // Create all 4 primitive kinds
    let block: BrepHandleResult = wire_call(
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
    assert_eq!(block.handle, 1);
    assert!(block.stats.solid);
    assert_eq!(block.stats.faces, 6);
    approx(block.stats.volume, 8.0, 1e-4);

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
    approx(cyl.stats.volume, 4.0 * std::f64::consts::PI, 1e-2);

    let cone: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_CREATE_PRIMITIVE,
        &CreatePrimitiveArgs {
            kind: "cylinderCone".into(),
            bottom: Some(vec![0.0, 0.0, 0.0]),
            top: Some(vec![0.0, 0.0, 3.0]),
            bottom_radius: 2.0,
            top_radius: 0.0,
            ..Default::default()
        },
    )
    .unwrap();
    approx(cone.stats.volume, 4.0 * std::f64::consts::PI, 1e-2);

    let sphere: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_CREATE_PRIMITIVE,
        &CreatePrimitiveArgs {
            kind: "sphere".into(),
            center: Some(vec![0.0, 0.0, 0.0]),
            radius: 1.0,
            ..Default::default()
        },
    )
    .unwrap();
    approx(sphere.stats.volume, 4.0 / 3.0 * std::f64::consts::PI, 1e-2);

    let torus: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_CREATE_PRIMITIVE,
        &CreatePrimitiveArgs {
            kind: "torus".into(),
            center: Some(vec![0.0, 0.0, 0.0]),
            axis: Some(vec![0.0, 0.0, 1.0]),
            major_radius: 3.0,
            minor_radius: 1.0,
            ..Default::default()
        },
    )
    .unwrap();
    approx(
        torus.stats.volume,
        2.0 * std::f64::consts::PI * std::f64::consts::PI * 3.0,
        5e-2,
    );

    // List & describe
    let list: BrepListResult = wire_call(&host, METHOD_BREP_LIST, &EmptyObject {}).unwrap();
    assert_eq!(list.handles, Some(vec![1, 2, 3, 4, 5]));
    let desc: BrepHandleResult =
        wire_call(&host, METHOD_BREP_DESCRIBE, &BrepHandleArgs { handle: 1 }).unwrap();
    approx(desc.stats.volume, 8.0, 1e-4);

    // Copy handle + transform (translate X +1) + booleans (union, difference, intersect)
    let shifted: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_COPY,
        &BrepCopyArgs {
            source: BrepBodyRef {
                handle: 1,
                body_index: None,
            },
        },
    )
    .unwrap();
    let moved: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_TRANSFORM,
        &BrepTransformArgs {
            handle: shifted.handle,
            matrix: Some(vec![
                1.0, 0.0, 0.0, 1.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
            ]),
        },
    )
    .unwrap();
    approx(moved.stats.volume, 8.0, 1e-4);

    let diff_blank: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_COPY,
        &BrepCopyArgs {
            source: BrepBodyRef {
                handle: 1,
                body_index: None,
            },
        },
    )
    .unwrap();
    let inter_blank: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_COPY,
        &BrepCopyArgs {
            source: BrepBodyRef {
                handle: 1,
                body_index: None,
            },
        },
    )
    .unwrap();

    let united: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_BOOLEAN,
        &BrepBooleanArgs {
            blank_handle: 1,
            tool: BrepBodyRef {
                handle: shifted.handle,
                body_index: None,
            },
            operation: "union".into(),
        },
    )
    .unwrap();
    approx(united.stats.volume, 12.0, 1e-3);

    let cut: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_BOOLEAN,
        &BrepBooleanArgs {
            blank_handle: diff_blank.handle,
            tool: BrepBodyRef {
                handle: shifted.handle,
                body_index: None,
            },
            operation: "difference".into(),
        },
    )
    .unwrap();
    approx(cut.stats.volume, 4.0, 1e-3);

    let inter: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_BOOLEAN,
        &BrepBooleanArgs {
            blank_handle: inter_blank.handle,
            tool: BrepBodyRef {
                handle: shifted.handle,
                body_index: None,
            },
            operation: "intersect".into(),
        },
    )
    .unwrap();
    approx(inter.stats.volume, 4.0, 1e-3);

    // Copy from active document bodyIndex: 0
    let doc_copy: BrepHandleResult = wire_call(
        &host,
        METHOD_BREP_COPY,
        &BrepCopyArgs {
            source: BrepBodyRef {
                handle: 0,
                body_index: Some(Box::new(0)),
            },
        },
    )
    .unwrap();
    approx(doc_copy.stats.volume, 24.0, 1e-3);

    // Delete handle
    let del: OKResult = wire_call(
        &host,
        METHOD_BREP_DELETE,
        &BrepHandleArgs {
            handle: torus.handle,
        },
    )
    .unwrap();
    assert!(del.ok);
    assert!(
        wire_call::<_, BrepHandleResult>(
            &host,
            METHOD_BREP_DESCRIBE,
            &BrepHandleArgs {
                handle: torus.handle,
            },
        )
        .is_err()
    );
}
