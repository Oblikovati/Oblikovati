// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkmath::gp::Point3;
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;

#[test]
fn square_prism_cut_proves_geometry_and_reports_tolerance_growth() {
    let target = BRepPrimAPIMakeBox::from_sizes(2., 2., 2.)
        .unwrap()
        .shape()
        .unwrap()
        .clone();
    let tool =
        BRepPrimAPIMakeBox::from_points(Point3::new(0.5, 0.5, -1.), Point3::new(1.5, 1.5, 3.))
            .unwrap()
            .shape()
            .unwrap()
            .clone();
    let resolution = PrismResolution {
        version: 1,
        weld: 1e-6,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 1e-3,
        display_angular: 0.1,
        maximum_tolerance: 1e-5,
    };
    let mut tools = [BooleanTool {
        shape: tool.to_shape(),
        sources: Vec::new(),
        resolution: None,
    }];
    let target_snapshot =
        incremental_check::TargetTopologySnapshot::capture(&target, "square prism").unwrap();
    let boolean = performed_boolean(&target, &tools, PrismBoolean::Cut).unwrap();
    let result = extract_boolean_solid(&target, boolean.shape(), true, "square prism").unwrap();
    crate::kernel::checked_shape::require_geometry(&result, "cut result").unwrap();
    let decline = checked_boolean(CheckedBooleanInput {
        target: &target,
        target_snapshot: &target_snapshot,
        boolean: &boolean,
        resolution: Some(resolution),
        tools: &tools,
        kind: PrismBoolean::Cut,
        operation: "square prism",
        cached_before: None,
        remapped_face_volumes: None,
        allow_split: true,
    })
    .unwrap_err();
    assert!(
        decline
            .to_string()
            .contains("square prism vertex tolerance"),
        "{decline}"
    );
    tools[0].resolution = Some(resolution);
    let checked = checked_boolean(CheckedBooleanInput {
        target: &target,
        target_snapshot: &target_snapshot,
        boolean: &boolean,
        resolution: Some(resolution),
        tools: &tools,
        kind: PrismBoolean::Cut,
        operation: "square prism",
        cached_before: None,
        remapped_face_volumes: None,
        allow_split: true,
    })
    .unwrap();
    assert!(checked.achieved_tolerance.vertex <= resolution.maximum_tolerance);
    tools[0].resolution = Some(PrismResolution {
        maximum_tolerance: 1e-7,
        ..resolution
    });
    assert!(
        checked_boolean(CheckedBooleanInput {
            target: &target,
            target_snapshot: &target_snapshot,
            boolean: &boolean,
            resolution: Some(resolution),
            tools: &tools,
            kind: PrismBoolean::Cut,
            operation: "square prism",
            cached_before: None,
            remapped_face_volumes: None,
            allow_split: true,
        })
        .is_err()
    );
    let properties =
        crate::kernel::checked_shape::analytic_properties(&result, "cut result").unwrap();
    assert!((properties.volume - 6.).abs() < 1e-10);
    assert_eq!(
        entities(&result, ShapeEnum::Face)
            .unwrap()
            .iter()
            .filter(|face| entities(face, ShapeEnum::Wire).unwrap().len() == 2)
            .count(),
        2
    );
    let original = crate::kernel::checked_shape::analytic_properties(&target, "target").unwrap();
    assert!((original.volume - 8.).abs() < 1e-10);
}

#[test]
fn small_tool_tolerance_cap_does_not_reject_untouched_target_vertex() {
    // Regression (#4234, Taglio-Estrusione7..9): a larger target solid with an untouched
    // 0.87 um (8.7e-5 cm) vertex cut far away by a small tool whose ModelRelative cap is
    // 0.5 um (5.0e-5 cm) must succeed, while a newly created cut entity exceeding the tool
    // cap must still be refused.
    let target = BRepPrimAPIMakeBox::from_sizes(10., 10., 10.)
        .unwrap()
        .shape()
        .unwrap()
        .clone();
    let far_vertex =
        martensite_tkbrep::topods::vertex(&entities(&target, ShapeEnum::Vertex).unwrap()[0])
            .unwrap();
    martensite_tkbrep::brep::BRepBuilder::default()
        .update_vertex_tolerance(&far_vertex, 8.7e-5)
        .unwrap();

    let tool = BRepPrimAPIMakeBox::from_points(Point3::new(4., 4., -1.), Point3::new(6., 6., 11.))
        .unwrap()
        .shape()
        .unwrap()
        .clone();
    let target_res = PrismResolution {
        version: 1,
        weld: 1e-6,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 1e-3,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    };
    let tool_res = PrismResolution {
        maximum_tolerance: 5e-5,
        ..target_res
    };
    let tools = [BooleanTool {
        shape: tool.to_shape(),
        sources: Vec::new(),
        resolution: Some(tool_res),
    }];
    let target_snapshot =
        incremental_check::TargetTopologySnapshot::capture(&target, "scoped tol cut").unwrap();
    let boolean = performed_boolean(&target, &tools, PrismBoolean::Cut).unwrap();

    let CheckedBooleanOutput {
        shape: result,
        achieved_tolerance: achieved,
        after: props,
        ..
    } = checked_boolean(CheckedBooleanInput {
        target: &target,
        target_snapshot: &target_snapshot,
        boolean: &boolean,
        resolution: Some(target_res),
        tools: &tools,
        kind: PrismBoolean::Cut,
        operation: "scoped tol cut",
        cached_before: None,
        remapped_face_volumes: None,
        allow_split: true,
    })
    .expect("untouched 0.87 um target vertex must not be rejected by 0.5 um tool cap");
    assert!((props.volume - 960.).abs() < 1e-6);
    assert!(
        achieved.vertex >= 8.7e-5 - 1e-12,
        "achieved tolerance must still report the true result maximum ({})",
        achieved.vertex
    );
    crate::kernel::checked_shape::require_geometry(&result, "scoped tol cut").unwrap();

    // A newly created cut vertex widened to 7e-5 cm (<= target_cap 1e-4, > tool_cap 5e-5)
    // must be refused by tolerances::check_boolean even while the untouched target vertex at
    // 8.7e-5 cm remains present and accepted.
    let cut_vertex = entities(&result, ShapeEnum::Vertex)
        .unwrap()
        .into_iter()
        .find(|v| !target_snapshot.is_unchanged_entity(ShapeEnum::Vertex, v, 0.))
        .expect("cut must produce at least one newly created vertex");
    martensite_tkbrep::brep::BRepBuilder::default()
        .update_vertex_tolerance(
            &martensite_tkbrep::topods::vertex(&cut_vertex).unwrap(),
            7e-5,
        )
        .unwrap();
    let err = tolerances::check_boolean(
        &target,
        &target_snapshot,
        std::iter::once((&tools[0].shape, tool_res)),
        &result,
        Some(target_res),
        "scoped tol cut",
    )
    .expect_err("newly created cut vertex exceeding tool cap must be refused");
    assert!(
        err.contains("vertex tolerance 0.00007") && err.contains("at most 0.00005"),
        "expected modified-cap vertex tolerance decline: {err}"
    );
}
