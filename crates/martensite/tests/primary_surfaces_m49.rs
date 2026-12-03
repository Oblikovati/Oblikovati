// SPDX-License-Identifier: GPL-2.0-only
//! Martensite B-Rep integration tests for M49 P1 primary Class-A NURBS surfaces (#4251):
//! Skin, Square (Coons), Monorail/Birail, Revolve, and NURBS Primitives.

use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Face, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkgeombase::gprop::GProps;
use martensite_tktopalgo::{brep_check::BRepCheckAnalyzer, brep_gprop::BRepGProp};
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_model::surfacing::primary_surfaces::{
    NurbsCurve3d, NurbsSurfacePatch, primitive_cylinder, primitive_plane, primitive_sphere,
    rail_surface, revolve_nurbs_surface, skin_surface, square_coons_patch,
};
use std::f64::consts::{FRAC_PI_2, PI};

fn build_and_certify_patch(
    reg: &mut TransientBrepRegistry,
    patch: &NurbsSurfacePatch,
    label: &str,
) -> (Shape, Face) {
    let body = patch.to_brep_body_model();
    let res = reg
        .create_from_model_definition(&body)
        .unwrap_or_else(|e| panic!("{label}: create_from_model_definition failed: {e}"));
    assert!(
        res.issues.is_none(),
        "{label}: unexpected validation issues: {:?}",
        res.issues
    );
    assert!(res.handle > 0, "{label}: expected positive handle");
    assert_eq!(res.stats.faces, 1, "{label}: expected 1 face");

    let shape = reg
        .shape_for_handle(res.handle)
        .unwrap_or_else(|e| panic!("{label}: shape_for_handle failed: {e}"))
        .clone();
    let valid = BRepCheckAnalyzer::new(&shape, true, false, false)
        .unwrap_or_else(|e| panic!("{label}: BRepCheckAnalyzer init failed: {e}"))
        .is_valid()
        .unwrap_or_else(|e| panic!("{label}: BRepCheckAnalyzer is_valid failed: {e}"));
    assert!(valid, "{label}: BRepCheckAnalyzer reported invalid shape");

    let mut exp = Explorer::new(&shape, ShapeEnum::Face, ShapeEnum::Shape)
        .unwrap_or_else(|e| panic!("{label}: Explorer::new failed: {e}"));
    let first = Iterator::next(&mut exp)
        .unwrap_or_else(|| panic!("{label}: expected at least 1 face in shape"));
    let face = topods::face(&first).expect("cast face").to_face();
    (shape, face)
}

fn surface_area(shape: &Shape, label: &str) -> f64 {
    let mut props = GProps::new();
    BRepGProp::surface_properties(shape, &mut props, false, false)
        .unwrap_or_else(|e| panic!("{label}: surface_properties failed: {e}"));
    props.mass().abs()
}

fn assert_boundary_agreement(face: &Face, patch: &NurbsSurfacePatch, label: &str) {
    let surf = BRepTool::surface(face)
        .unwrap_or_else(|e| panic!("{label}: BRepTool::surface failed: {e}"));
    let geom = surf.get().expect("GeomSurface handle");
    let samples = [0.0, 0.25, 0.5, 0.75, 1.0];
    for &t in &samples {
        for &(u, v) in &[(t, 0.0), (t, 1.0), (0.0, t), (1.0, t)] {
            let expected = patch.eval(u, v);
            let actual = geom
                .d0(u, v)
                .unwrap_or_else(|e| panic!("{label}: d0({u}, {v}) failed: {e}"));
            let dx = actual.x() - expected[0];
            let dy = actual.y() - expected[1];
            let dz = actual.z() - expected[2];
            let dist = (dx * dx + dy * dy + dz * dz).sqrt();
            assert!(
                dist < 1e-6,
                "{label}: boundary mismatch at ({u},{v}): dist={dist:.3e}"
            );
        }
    }
}

#[test]
fn m49_nurbs_primitives_pass_brep_check_and_match_analytic_area() {
    let mut reg = TransientBrepRegistry::new();

    // Plane: 10 cm x 4 cm -> area = 40.0 cm^2
    let plane = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0)
        .expect("plane patch");
    let (plane_shape, plane_face) = build_and_certify_patch(&mut reg, &plane, "primitive_plane");
    assert_boundary_agreement(&plane_face, &plane, "primitive_plane");
    let plane_area = surface_area(&plane_shape, "primitive_plane");
    assert!(
        (plane_area - 40.0).abs() < 1e-5,
        "plane area {plane_area} != 40.0"
    );

    // Cylinder: r = 3.0 cm, h = 7.0 cm -> area = 2 * pi * 3 * 7
    let cyl = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 3.0, 7.0).expect("cylinder patch");
    let (cyl_shape, cyl_face) = build_and_certify_patch(&mut reg, &cyl, "primitive_cylinder");
    assert_boundary_agreement(&cyl_face, &cyl, "primitive_cylinder");
    let expected_cyl_area = 2.0 * PI * 3.0 * 7.0;
    let cyl_area = surface_area(&cyl_shape, "primitive_cylinder");
    assert!(
        (cyl_area - expected_cyl_area).abs() / expected_cyl_area < 1e-4,
        "cylinder area {cyl_area} != {expected_cyl_area}"
    );

    // Sphere: r = 2.5 cm -> area = 4 * pi * r^2
    let sphere = primitive_sphere([0.0; 3], 2.5).expect("sphere patch");
    let (sphere_shape, sphere_face) =
        build_and_certify_patch(&mut reg, &sphere, "primitive_sphere");
    assert_boundary_agreement(&sphere_face, &sphere, "primitive_sphere");
    let expected_sphere_area = 4.0 * PI * 2.5 * 2.5;
    let sphere_area = surface_area(&sphere_shape, "primitive_sphere");
    assert!(
        (sphere_area - expected_sphere_area).abs() / expected_sphere_area < 1e-3,
        "sphere area {sphere_area} != {expected_sphere_area}"
    );
}

#[test]
fn m49_skin_square_rail_and_revolve_pass_brep_check_and_boundary_agreement() {
    let mut reg = TransientBrepRegistry::new();

    // 1. Multi-section Skin (3 curved sections).
    let s0 = NurbsCurve3d::from_bezier(vec![[0.0, 0.0, 0.0], [5.0, 0.0, 0.5], [10.0, 0.0, 0.0]])
        .expect("s0");
    let s1 = NurbsCurve3d::from_bezier(vec![[0.0, 5.0, 0.2], [5.0, 5.0, 1.6], [10.0, 5.0, 0.2]])
        .expect("s1");
    let s2 = NurbsCurve3d::from_bezier(vec![[0.0, 10.0, 0.0], [5.0, 10.0, 0.7], [10.0, 10.0, 0.0]])
        .expect("s2");
    let skin = skin_surface(&[s0, s1, s2]).expect("skin");
    let (skin_shape, skin_face) = build_and_certify_patch(&mut reg, &skin, "skin_surface");
    assert_boundary_agreement(&skin_face, &skin, "skin_surface");
    assert!(surface_area(&skin_shape, "skin_surface") > 100.0);

    // 2. Square Coons patch from 4 closed boundaries.
    let c0 = NurbsCurve3d::from_bezier(vec![
        [0.0, 0.0, 0.0],
        [3.333, 0.0, 0.5],
        [6.667, 0.0, 0.5],
        [10.0, 0.0, 0.0],
    ])
    .expect("c0");
    let c1 = NurbsCurve3d::from_bezier(vec![
        [0.0, 10.0, 0.0],
        [3.333, 10.0, 0.4],
        [6.667, 10.0, 0.4],
        [10.0, 10.0, 0.0],
    ])
    .expect("c1");
    let d0 = NurbsCurve3d::from_bezier(vec![[0.0, 0.0, 0.0], [0.0, 5.0, 0.9], [0.0, 10.0, 0.0]])
        .expect("d0");
    let d1 = NurbsCurve3d::from_bezier(vec![[10.0, 0.0, 0.0], [10.0, 5.0, 0.6], [10.0, 10.0, 0.0]])
        .expect("d1");
    let coons = square_coons_patch(&c0, &c1, &d0, &d1).expect("coons");
    let (coons_shape, coons_face) = build_and_certify_patch(&mut reg, &coons, "square_coons_patch");
    assert_boundary_agreement(&coons_face, &coons, "square_coons_patch");
    assert!(surface_area(&coons_shape, "square_coons_patch") > 100.0);

    // 3. Monorail & Birail swept surfaces.
    let prof = NurbsCurve3d::from_bezier(vec![[0.0, 0.0, 0.0], [2.5, 0.0, 1.0], [5.0, 0.0, 0.0]])
        .expect("prof");
    let r1 = NurbsCurve3d::from_bezier(vec![[0.0, 0.0, 0.0], [0.0, 5.0, 0.8], [0.0, 10.0, 0.0]])
        .expect("r1");
    let r2 = NurbsCurve3d::from_bezier(vec![[5.0, 0.0, 0.0], [6.5, 5.0, 0.8], [8.0, 10.0, 0.0]])
        .expect("r2");

    let mono = rail_surface(&prof, &r1, None).expect("monorail");
    let (_, mono_face) = build_and_certify_patch(&mut reg, &mono, "monorail");
    assert_boundary_agreement(&mono_face, &mono, "monorail");

    let bi = rail_surface(&prof, &r1, Some(&r2)).expect("birail");
    let (_, bi_face) = build_and_certify_patch(&mut reg, &bi, "birail");
    assert_boundary_agreement(&bi_face, &bi, "birail");

    // 4. Quarter-turn Revolve (90 degrees): area of quarter cylinder r=4, h=6 is (pi/2)*4*6.
    let line = NurbsCurve3d::line([4.0, 0.0, 0.0], [4.0, 0.0, 6.0]);
    let rev = revolve_nurbs_surface(&line, [0.0; 3], [0.0, 0.0, 1.0], FRAC_PI_2).expect("revolve");
    let (rev_shape, rev_face) = build_and_certify_patch(&mut reg, &rev, "revolve_90deg");
    assert_boundary_agreement(&rev_face, &rev, "revolve_90deg");
    let expected_rev_area = FRAC_PI_2 * 4.0 * 6.0;
    let rev_area = surface_area(&rev_shape, "revolve_90deg");
    assert!(
        (rev_area - expected_rev_area).abs() / expected_rev_area < 1e-4,
        "quarter-cylinder revolve area {rev_area} != {expected_rev_area}"
    );
}
