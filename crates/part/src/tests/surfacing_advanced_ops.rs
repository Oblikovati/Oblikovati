// SPDX-License-Identifier: GPL-2.0-only
//! Martensite B-Rep certification tests for M49 Step 6B-1 Surface tools:
//! Set Planar and Constant Surface Offset (#4251, #4252, #4261).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::TransientBrepRegistry;
use crate::tests::harness::oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use crate::tests::harness::oblikovati_model::surfacing::{
    NurbsCurve3D,
    advanced_ops::{offset_surface, set_planar},
    keypoint_curves::keypoint_circle,
    primary_surfaces::NurbsSurfacePatch,
};
use martensite_tkbrep::topods::Shape;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{brep_check::BRepCheckAnalyzer, brep_gprop::BRepGProp};
use std::f64::consts::PI;

fn certify_body(
    reg: &mut TransientBrepRegistry,
    body: &BrepBodyModel,
    label: &str,
) -> (Shape, f64) {
    let res = reg
        .create_from_model_definition(body)
        .unwrap_or_else(|e| panic!("{label}: create_from_model_definition failed: {e}"));
    assert!(res.issues.is_none(), "{label}: issues: {:?}", res.issues);
    assert!(res.handle > 0, "{label}: expected positive handle");
    assert_eq!(res.stats.faces, 1, "{label}: expected 1 face");
    assert_eq!(res.stats.shells, 1, "{label}: expected 1 shell");
    reg.certify_handle(res.handle)
        .unwrap_or_else(|e| panic!("{label}: certify_handle failed: {e}"));
    let shape = reg.shape_for_handle(res.handle).expect("shape").clone();
    let valid = BRepCheckAnalyzer::new(&shape, true, false, false)
        .expect("BRepCheckAnalyzer")
        .is_valid()
        .expect("is_valid");
    assert!(valid, "{label}: BRepCheckAnalyzer reported invalid shape");
    let mut props = GProps::new();
    BRepGProp::surface_properties(&shape, &mut props, false, false).expect("surface_properties");
    let area = props.mass().abs();
    assert!(area > 1e-3, "{label}: expected positive area, got {area}");
    (shape, area)
}

fn certify_patch(reg: &mut TransientBrepRegistry, patch: &NurbsSurfacePatch, label: &str) -> f64 {
    certify_body(reg, &patch.to_brep_body_model(), label).1
}

fn curved_panel(x_offset: f64, z_sign: f64) -> NurbsSurfacePatch {
    let mut grid = vec![vec![[0.0; 3]; 4]; 4];
    for (iu, row) in grid.iter_mut().enumerate() {
        let s = iu as f64 / 3.0;
        let x = x_offset + 4.0 * s;
        let camber_x = z_sign * 0.45 * (s - 0.5) * (s - 0.5);
        for (iv, pt) in row.iter_mut().enumerate() {
            let t = iv as f64 / 3.0;
            let y = 6.0 * t;
            let camber_y = 0.3 * (t - 0.5) * (t - 0.5);
            *pt = [x, y, camber_x + camber_y];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("curved panel")
}

#[test]
fn m49_set_planar_certifies_circle_and_polygon_with_exact_analytic_area() {
    let mut reg = TransientBrepRegistry::new();

    let r = 3.0;
    let circle = keypoint_circle([1.0, -2.0, 0.5], [1.0, 1.0, 2.0], r).expect("circle");
    let circle_body = set_planar(&[circle], 1e-4).expect("set_planar circle");
    let (_, circle_area) = certify_body(&mut reg, &circle_body, "set_planar_circle");
    let expected_circle = PI * r * r;
    assert!(
        (circle_area - expected_circle).abs() / expected_circle < 1e-3,
        "circle area {circle_area:.6} != {expected_circle:.6}"
    );

    let rect = NurbsCurve3D::from_cvs(
        1,
        vec![
            [0.0, 0.0, 2.0],
            [6.0, 0.0, 2.0],
            [6.0, 4.0, 2.0],
            [0.0, 4.0, 2.0],
            [0.0, 0.0, 2.0],
        ],
        None,
    )
    .expect("rect");
    let rect_body = set_planar(&[rect], 1e-5).expect("set_planar rect");
    let (_, rect_area) = certify_body(&mut reg, &rect_body, "set_planar_rect");
    assert!(
        (rect_area - 24.0).abs() < 1e-4,
        "rect area {rect_area:.6} != 24.0"
    );
}

#[test]
fn m49_offset_surface_certifies_in_martensite() {
    let mut reg = TransientBrepRegistry::new();
    let base = curved_panel(0.0, 1.0);
    let dist = 1.25;
    let off = offset_surface(&base, dist).expect("offset_surface");
    assert_eq!(off.u_degree, base.u_degree);
    assert_eq!(off.v_degree, base.v_degree);
    assert_eq!(off.u_knots, base.u_knots);
    assert_eq!(off.v_knots, base.v_knots);
    let off_area = certify_patch(&mut reg, &off, "offset_surface_curved");
    assert!(off_area > 20.0, "unexpected offset area {off_area}");
}
