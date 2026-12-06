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
    let result = single_solid(boolean.shape(), "square prism").unwrap();
    crate::kernel::checked_shape::require_geometry(&result, "cut result").unwrap();
    let decline = checked_boolean(
        &target,
        &target_snapshot,
        &boolean,
        Some(resolution),
        &tools,
        PrismBoolean::Cut,
        "square prism",
        None,
        None,
    )
    .unwrap_err();
    assert!(
        decline
            .to_string()
            .contains("square prism vertex tolerance"),
        "{decline}"
    );
    tools[0].resolution = Some(resolution);
    let (_, tolerance, _, _) = checked_boolean(
        &target,
        &target_snapshot,
        &boolean,
        Some(resolution),
        &tools,
        PrismBoolean::Cut,
        "square prism",
        None,
        None,
    )
    .unwrap();
    assert!(tolerance.vertex <= resolution.maximum_tolerance);
    tools[0].resolution = Some(PrismResolution {
        maximum_tolerance: 1e-7,
        ..resolution
    });
    assert!(
        checked_boolean(
            &target,
            &target_snapshot,
            &boolean,
            Some(resolution),
            &tools,
            PrismBoolean::Cut,
            "square prism",
            None,
            None,
        )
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
