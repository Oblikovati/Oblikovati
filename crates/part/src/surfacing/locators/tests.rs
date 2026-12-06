// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for M49 P3 precision locators, deviation combs, section slicing,
//! and persistent `LocatorRegistry` (#4256).

use super::*;
use crate::surfacing::blend_curve::CurveEnd;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::keypoint_curves::{keypoint_circle, keypoint_line};
use crate::surfacing::primary_surfaces::{primitive_cylinder, primitive_plane};
use crate::surfacing::symmetry::SurfaceBoundaryEdge;
use crate::surfacing::tool_contract::{ClassAContinuityTolerances, ContinuityOrder};

#[test]
fn curve_to_curve_deviation_identical_and_concentric_circles() {
    let c_inner = keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.0).unwrap();
    let c_outer = keypoint_circle([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 3.75).unwrap();

    let self_rep = measure_curve_to_curve_deviation(&c_inner, &c_inner, 25, 1e-4).unwrap();
    assert_eq!(self_rep.needles.len(), 25);
    assert!(self_rep.max_distance < 1e-9);
    assert!(self_rep.rms_distance < 1e-9);
    assert_eq!(self_rep.out_of_tolerance_count, 0);

    let off_rep = measure_curve_to_curve_deviation(&c_outer, &c_inner, 29, 0.5).unwrap();
    assert!((off_rep.min_distance - 0.75).abs() < 1e-6);
    assert!((off_rep.max_distance - 0.75).abs() < 1e-6);
    assert!((off_rep.rms_distance - 0.75).abs() < 1e-6);
    assert_eq!(off_rep.out_of_tolerance_count, 29);
}

#[test]
fn curve_to_curve_deviation_stats_and_tolerance_count() {
    // Line A goes from (0, 0, 0) to (10, 0, 4); Line B lies on X-axis from (0, 0, 0) to (10, 0, 0).
    // At 5 uniform samples t = 0, 0.25, 0.5, 0.75, 1.0 -> distances are 0, 1, 2, 3, 4.
    let a = keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 4.0]).unwrap();
    let b = keypoint_line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]).unwrap();
    let rep = measure_curve_to_curve_deviation(&a, &b, 5, 2.0).unwrap();

    let expected_rms = ((0.0 + 1.0 + 4.0 + 9.0 + 16.0_f64) / 5.0).sqrt();
    assert!(rep.min_distance.abs() < 1e-9);
    assert!((rep.max_distance - 4.0).abs() < 1e-9);
    assert!((rep.rms_distance - expected_rms).abs() < 1e-9);
    assert_eq!(rep.out_of_tolerance_count, 2); // distances 3.0 and 4.0 exceed tol 2.0
    assert!((rep.max_point[0] - 10.0).abs() < 1e-9);
    assert!((rep.max_point[2] - 4.0).abs() < 1e-9);
}

#[test]
fn curve_to_surface_deviation_plane_and_cylinder() {
    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 10.0).unwrap();
    let line_offset = keypoint_line([1.0, 2.0, 1.25], [9.0, 8.0, 1.25]).unwrap();
    let plane_rep = measure_curve_to_surface_deviation(&line_offset, &plane, 17, 1.0).unwrap();
    assert!((plane_rep.min_distance - 1.25).abs() < 1e-6);
    assert!((plane_rep.max_distance - 1.25).abs() < 1e-6);
    assert!((plane_rep.rms_distance - 1.25).abs() < 1e-6);
    assert_eq!(plane_rep.out_of_tolerance_count, 17);

    // Circle of radius 3.5 at z=2.5 around cylinder of radius 2.0, height 5.0 -> exact gap 1.5.
    let cyl = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 2.0, 5.0).unwrap();
    let circle = keypoint_circle([0.0, 0.0, 2.5], [0.0, 0.0, 1.0], 3.5).unwrap();
    let cyl_rep = measure_curve_to_surface_deviation(&circle, &cyl, 25, 2.0).unwrap();
    assert!((cyl_rep.min_distance - 1.5).abs() < 1e-6);
    assert!((cyl_rep.max_distance - 1.5).abs() < 1e-6);
    assert!((cyl_rep.rms_distance - 1.5).abs() < 1e-6);
    assert_eq!(cyl_rep.out_of_tolerance_count, 0);
}

#[test]
fn surface_to_surface_deviation_offset_planes_and_cylinders() {
    let p0 = primitive_plane([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 6.0).unwrap();
    let p1 = primitive_plane([0.0, 0.0, 0.4], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 6.0).unwrap();
    let plane_rep = measure_surface_to_surface_deviation(&p1, &p0, 7, 7, 0.5).unwrap();
    assert_eq!(plane_rep.needles.len(), 49);
    assert!((plane_rep.min_distance - 0.4).abs() < 1e-6);
    assert!((plane_rep.max_distance - 0.4).abs() < 1e-6);
    assert!((plane_rep.rms_distance - 0.4).abs() < 1e-6);
    assert_eq!(plane_rep.out_of_tolerance_count, 0);

    let cyl_inner = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 2.0, 4.0).unwrap();
    let cyl_outer = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 2.6, 4.0).unwrap();
    let cyl_rep = measure_surface_to_surface_deviation(&cyl_outer, &cyl_inner, 13, 5, 0.5).unwrap();
    assert_eq!(cyl_rep.needles.len(), 65);
    assert!((cyl_rep.min_distance - 0.6).abs() < 1e-6);
    assert!((cyl_rep.max_distance - 0.6).abs() < 1e-6);
    assert!((cyl_rep.rms_distance - 0.6).abs() < 1e-6);
    assert_eq!(cyl_rep.out_of_tolerance_count, 65);
}

#[test]
fn direct_precision_measurements_distance_angle_radius_and_minmax() {
    let dist = measure_point_to_point([1.0, 2.0, 3.0], [4.0, 6.0, 3.0]).unwrap();
    assert!((dist - 5.0).abs() < 1e-12);
    assert!(measure_point_to_point([f64::NAN, 0.0, 0.0], [0.0; 3]).is_err());

    let deg_90 = measure_three_point_angle_deg([1.0, 0.0, 0.0], [0.0; 3], [0.0, 1.0, 0.0]).unwrap();
    assert!((deg_90 - 90.0).abs() < 1e-10);
    let deg_45 = measure_three_point_angle_deg([1.0, 0.0, 0.0], [0.0; 3], [1.0, 1.0, 0.0]).unwrap();
    assert!((deg_45 - 45.0).abs() < 1e-10);
    let deg_180 =
        measure_three_point_angle_deg([-2.0, 0.0, 0.0], [0.0; 3], [5.0, 0.0, 0.0]).unwrap();
    assert!((deg_180 - 180.0).abs() < 1e-10);
    assert!(measure_three_point_angle_deg([0.0; 3], [0.0; 3], [1.0, 0.0, 0.0]).is_err());

    let circle = keypoint_circle([1.0, -2.0, 0.5], [0.0, 0.0, 1.0], 4.0).unwrap();
    let rad = measure_curve_radius_at(&circle, 0.35).unwrap();
    assert!((rad.curvature - 0.25).abs() < 1e-6);
    assert!((rad.radius.unwrap() - 4.0).abs() < 1e-6);
    let center = rad.center.unwrap();
    assert!((center[0] - 1.0).abs() < 1e-6);
    assert!((center[1] + 2.0).abs() < 1e-6);
    assert!((center[2] - 0.5).abs() < 1e-6);

    let line = keypoint_line([0.0; 3], [5.0, 0.0, 0.0]).unwrap();
    let flat = measure_curve_radius_at(&line, 0.5).unwrap();
    assert!(flat.curvature < 1e-12);
    assert!(flat.radius.is_none());

    // Tilted plane from z=1 at x=0 to z=3 at x=4 over horizontal plane z=0.
    let base = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).unwrap();
    let tilted = crate::surfacing::primary_surfaces::NurbsSurfacePatch::new(
        1,
        1,
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![
            vec![[0.0, 0.0, 1.0], [0.0, 4.0, 1.0]],
            vec![[4.0, 0.0, 3.0], [4.0, 4.0, 3.0]],
        ],
        None,
    )
    .unwrap();
    let mm = measure_min_max_surface_distance(&tilted, &base, 9, 5).unwrap();
    assert!((mm.min_distance - 1.0).abs() < 1e-6);
    assert!((mm.max_distance - 3.0).abs() < 1e-6);
    assert!((mm.min_point_a[2] - 1.0).abs() < 1e-6);
    assert!((mm.max_point_a[2] - 3.0).abs() < 1e-6);
}

#[test]
fn parallel_section_slicing_cylinder_and_plane() {
    let radius = 2.5;
    let cyl = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], radius, 6.0).unwrap();
    let cfg = SectionSliceConfig {
        plane_origin: [0.0, 0.0, 1.0],
        plane_normal: [0.0, 0.0, 1.0],
        spacing: 1.5,
        count: 5, // z = 1.0, 2.5, 4.0, 5.5, 7.0 (z=7.0 misses the height=6.0 cylinder)
    };
    let slices = sample_surface_section_curves(&cyl, &cfg).unwrap();
    assert_eq!(slices.len(), 4);
    for (idx, slice) in slices.iter().enumerate() {
        assert_eq!(slice.slice_index, idx);
        let expected_z = 1.0 + idx as f64 * 1.5;
        assert!(slice.samples.len() >= 10);
        for s in &slice.samples {
            assert!((s.point[2] - expected_z).abs() < 1e-4);
            let r = s.point[0].hypot(s.point[1]);
            assert!((r - radius).abs() < 1e-4);
            assert!((s.curvature - 1.0 / radius).abs() < 2e-2);
        }
    }

    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 5.0, 5.0).unwrap();
    let plane_cfg = SectionSliceConfig {
        plane_origin: [1.0, 0.0, 0.0],
        plane_normal: [1.0, 0.0, 0.0],
        spacing: 2.0,
        count: 3, // x = 1, 3, 5 (x=5 may be on boundary)
    };
    let plane_slices = sample_surface_section_curves(&plane, &plane_cfg).unwrap();
    assert!(plane_slices.len() >= 2);
    for s in &plane_slices[0].samples {
        assert!((s.point[0] - 1.0).abs() < 1e-5);
        assert!(s.curvature < 1e-6);
    }
}

#[test]
fn locator_registry_crud_visibility_and_associative_reevaluation() {
    let mut reg = LocatorRegistry::new();
    let c_a = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [2.0, 0.0, 0.0]], None).unwrap();
    let c_b = NurbsCurve3D::from_cvs(1, vec![[2.0, 0.0, 0.0], [4.0, 0.0, 0.0]], None).unwrap();
    let circle_r2 = keypoint_circle([0.0; 3], [0.0, 0.0, 1.0], 2.0).unwrap();
    let circle_r5 = keypoint_circle([0.0; 3], [0.0, 0.0, 1.0], 5.0).unwrap();
    let p_a = primitive_plane([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).unwrap();
    let p_b = primitive_plane([4.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).unwrap();
    let p_off =
        primitive_plane([0.0, 0.0, 1.2], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 4.0).unwrap();
    let cyl = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 2.0, 4.0).unwrap();

    let id_dist = reg.add(
        "PtDist",
        LocatorDefinition::Distance {
            point_a: [0.0; 3],
            point_b: [0.0, 3.0, 4.0],
        },
    );
    let id_ang = reg.add(
        "CornerAngle",
        LocatorDefinition::Angle {
            point_a: [1.0, 0.0, 0.0],
            vertex: [0.0; 3],
            point_b: [0.0, 1.0, 0.0],
        },
    );
    let id_rad = reg.add(
        "CircleRadius",
        LocatorDefinition::Radius {
            curve_id: "circle".into(),
            parameter: 0.25,
        },
    );
    let id_mm = reg.add(
        "PatchGap",
        LocatorDefinition::MinMaxDistance {
            surface_a_id: "p_off".into(),
            surface_b_id: "p_a".into(),
            nu: 5,
            nv: 5,
        },
    );
    let id_cc = reg.add(
        "CurveG1",
        LocatorDefinition::CurveContinuity {
            curve_a_id: "c_a".into(),
            end_a: CurveEnd::End,
            curve_b_id: "c_b".into(),
            end_b: CurveEnd::Start,
            order: ContinuityOrder::G1Tangent,
            tolerances: ClassAContinuityTolerances::default(),
        },
    );
    let id_sc = reg.add(
        "SurfG1",
        LocatorDefinition::SurfaceContinuity {
            master_id: "p_a".into(),
            master_edge: SurfaceBoundaryEdge::UMax,
            slave_id: "p_b".into(),
            slave_edge: SurfaceBoundaryEdge::UMin,
            samples: 5,
            order: ContinuityOrder::G1Tangent,
            tolerances: ClassAContinuityTolerances::default(),
        },
    );
    let id_sec = reg.add(
        "CylSections",
        LocatorDefinition::SectionCurvature {
            surface_id: "cyl".into(),
            config: SectionSliceConfig {
                plane_origin: [0.0, 0.0, 1.0],
                plane_normal: [0.0, 0.0, 1.0],
                spacing: 1.0,
                count: 2,
            },
        },
    );
    assert_eq!(reg.entries().len(), 7);
    assert_eq!(reg.get(&id_dist).unwrap().kind, LocatorKind::Distance);
    assert_eq!(reg.get(&id_ang).unwrap().kind, LocatorKind::Angle);
    assert_eq!(reg.get(&id_rad).unwrap().kind, LocatorKind::Radius);
    assert_eq!(reg.get(&id_mm).unwrap().kind, LocatorKind::MinMaxDistance);
    assert_eq!(reg.get(&id_cc).unwrap().kind, LocatorKind::CurveContinuity);
    assert_eq!(
        reg.get(&id_sc).unwrap().kind,
        LocatorKind::SurfaceContinuity
    );
    assert_eq!(
        reg.get(&id_sec).unwrap().kind,
        LocatorKind::SectionCurvature
    );

    // Visibility toggle + explicit set
    assert!(!reg.toggle_visibility(&id_dist).unwrap());
    assert!(!reg.get(&id_dist).unwrap().visible);
    reg.set_visibility(&id_dist, true).unwrap();
    assert!(reg.get(&id_dist).unwrap().visible);

    // Initial evaluation
    let mut ctx = LocatorGeometryContext::new();
    ctx.insert_curve("c_a", &c_a);
    ctx.insert_curve("c_b", &c_b);
    ctx.insert_curve("circle", &circle_r2);
    ctx.insert_surface("p_a", &p_a);
    ctx.insert_surface("p_b", &p_b);
    ctx.insert_surface("p_off", &p_off);
    ctx.insert_surface("cyl", &cyl);

    assert_eq!(reg.reevaluate_all(&ctx), 7);
    assert_eq!(
        reg.get(&id_dist).unwrap().last_value,
        Some(LocatorValue::Distance(5.0))
    );
    match &reg.get(&id_rad).unwrap().last_value {
        Some(LocatorValue::Radius(m)) => assert!((m.radius.unwrap() - 2.0).abs() < 1e-6),
        other => panic!("unexpected radius value: {other:?}"),
    }
    match &reg.get(&id_cc).unwrap().last_value {
        Some(LocatorValue::CurveContinuity { passes, .. }) => assert!(*passes),
        other => panic!("unexpected curve continuity: {other:?}"),
    }
    match &reg.get(&id_sc).unwrap().last_value {
        Some(LocatorValue::SurfaceContinuity { passes, .. }) => assert!(*passes),
        other => panic!("unexpected surface continuity: {other:?}"),
    }

    // Associative re-evaluation after geometry edit (circle radius 2 -> 5)
    ctx.insert_curve("circle", &circle_r5);
    assert_eq!(reg.reevaluate_all(&ctx), 7);
    match &reg.get(&id_rad).unwrap().last_value {
        Some(LocatorValue::Radius(m)) => assert!((m.radius.unwrap() - 5.0).abs() < 1e-6),
        other => panic!("unexpected updated radius value: {other:?}"),
    }

    // JSON persistence round-trip
    let json = serde_json::to_string(&reg).unwrap();
    let decoded: LocatorRegistry = serde_json::from_str(&json).unwrap();
    assert_eq!(decoded, reg);

    // Removal
    let removed = reg.remove(&id_ang).unwrap();
    assert_eq!(removed.name, "CornerAngle");
    assert_eq!(reg.entries().len(), 6);
    assert!(reg.get(&id_ang).is_none());
}
