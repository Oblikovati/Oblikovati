// SPDX-License-Identifier: GPL-2.0-only
//! API/UI parity tests for analytic Work Point intersections and Origin Center Point parity.
use super::*;

#[test]
fn analytic_work_point_intersections_create_evaluate_and_report_health() {
    let (mut files, _, mut source) = configured_files(DOCUMENT_PART, Default::default());
    let client = Client::new(FileHost::new(&mut files, &mut source, "test"));

    let two_lines = client
        .work_points()
        .create(&CreateWorkPointArgs {
            kind: WORK_POINT_TWO_LINES.0.into_owned(),
            refs: Some(vec![WORK_REF_X_AXIS.into(), WORK_REF_Y_AXIS.into()]),
            ..Default::default()
        })
        .unwrap();
    assert!(two_lines.healthy);

    let plane_line = client
        .work_points()
        .create(&CreateWorkPointArgs {
            kind: WORK_POINT_PLANE_AXIS_INTERSECTION.0.into_owned(),
            refs: Some(vec![WORK_REF_XY_PLANE.into(), WORK_REF_Z_AXIS.into()]),
            ..Default::default()
        })
        .unwrap();
    assert!(plane_line.healthy);

    let three_planes = client
        .work_points()
        .create(&CreateWorkPointArgs {
            kind: WORK_POINT_THREE_PLANES.0.into_owned(),
            refs: Some(vec![
                WORK_REF_YZ_PLANE.into(),
                WORK_REF_XZ_PLANE.into(),
                WORK_REF_XY_PLANE.into(),
            ]),
            ..Default::default()
        })
        .unwrap();
    assert!(three_planes.healthy);

    let parallel = client
        .work_points()
        .create(&CreateWorkPointArgs {
            kind: WORK_POINT_PLANE_AXIS_INTERSECTION.0.into_owned(),
            refs: Some(vec![WORK_REF_XY_PLANE.into(), WORK_REF_X_AXIS.into()]),
            ..Default::default()
        })
        .unwrap();
    assert!(!parallel.healthy);
    assert!(!parallel.reason.is_empty());

    drop(client);
    let rows = point_rows(&files, false);
    assert_eq!(rows.len(), 5);
    assert_eq!(rows[0].ref_, WORK_REF_CENTER);
    assert!(rows[0].is_origin);
    assert_eq!(rows[1].kind, WORK_POINT_TWO_LINES.0);
    assert_eq!(rows[1].position, Some(vec![0.0, 0.0, 0.0]));
    assert_eq!(rows[2].kind, WORK_POINT_PLANE_AXIS_INTERSECTION.0);
    assert_eq!(rows[2].position, Some(vec![0.0, 0.0, 0.0]));
    assert_eq!(rows[3].kind, WORK_POINT_THREE_PLANES.0);
    assert_eq!(rows[3].position, Some(vec![0.0, 0.0, 0.0]));
    assert!(!rows[4].healthy);
    assert_eq!(rows[4].position, None);
}

#[test]
fn work_point_intersection_validation_declines_wrong_reference_arity() {
    let (mut files, document, mut source) = configured_files(DOCUMENT_PART, Default::default());
    let before = owner_revision(&files, document);
    let client = Client::new(FileHost::new(&mut files, &mut source, "test"));

    assert_datum_decline(
        client.work_points().create(&CreateWorkPointArgs {
            kind: WORK_POINT_TWO_LINES.0.into_owned(),
            refs: Some(vec![WORK_REF_X_AXIS.into()]),
            ..Default::default()
        }),
        "two current axis references",
    );
    assert_datum_decline(
        client.work_points().create(&CreateWorkPointArgs {
            kind: WORK_POINT_PLANE_AXIS_INTERSECTION.0.into_owned(),
            refs: Some(vec![WORK_REF_XY_PLANE.into()]),
            ..Default::default()
        }),
        "[plane, axis]",
    );
    assert_datum_decline(
        client.work_points().create(&CreateWorkPointArgs {
            kind: WORK_POINT_THREE_PLANES.0.into_owned(),
            refs: Some(vec![WORK_REF_XY_PLANE.into(), WORK_REF_XZ_PLANE.into()]),
            ..Default::default()
        }),
        "three plane references",
    );
    drop(client);
    assert_eq!(owner_revision(&files, document), before);
}
