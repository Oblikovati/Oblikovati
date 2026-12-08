// SPDX-License-Identifier: GPL-2.0-only
//! Martensite B-Rep certification tests for M49 Step 6B-1 missing high-priority Surface tools:
//! Set Planar, Constant & Variable Surface Offset, Multi-Surface Draft, Bridge Fillet,
//! Ball Corner, Planarize Hull, and exact NURBS-to-Bézier decomposition (#4251, #4252, #4261).

#[allow(unused_imports)]
use crate::tests::harness::TestSnapshotExt as _;
use crate::tests::harness::oblikovati_martensite::TransientBrepRegistry;
use crate::tests::harness::oblikovati_model::feature::non_parametric_base::BrepBodyModel;
use crate::tests::harness::oblikovati_model::surfacing::{
    ClassAContinuityTolerances, ContinuityOrder, NurbsCurve3D,
    advanced_ops::{
        ball_corner, bridge_fillet, multi_surface_draft, nurbs_to_bezier_patches, offset_surface,
        planarize_hull, set_planar, variable_offset_surface,
    },
    fillets_blends::{SurfaceEdgeSide, measure_surface_junction_continuity},
    keypoint_curves::keypoint_circle,
    primary_surfaces::{NurbsSurfacePatch, primitive_cylinder, primitive_plane},
};
use crate::tests::harness::oblikovati_model::vec3;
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

    // 1. Tilted circular boundary (radius 3.0 cm -> area = 9*pi cm^2).
    let r = 3.0;
    let circle = keypoint_circle([1.0, -2.0, 0.5], [1.0, 1.0, 2.0], r).expect("circle");
    let circle_body = set_planar(&circle, 1e-4).expect("set_planar circle");
    let (_, circle_area) = certify_body(&mut reg, &circle_body, "set_planar_circle");
    let expected_circle = PI * r * r;
    assert!(
        (circle_area - expected_circle).abs() / expected_circle < 1e-3,
        "circle area {circle_area:.6} != {expected_circle:.6}"
    );

    // 2. Closed rectangular polygon (6.0 x 4.0 cm -> area = 24.0 cm^2).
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
    let rect_body = set_planar(&rect, 1e-5).expect("set_planar rect");
    let (_, rect_area) = certify_body(&mut reg, &rect_body, "set_planar_rect");
    assert!(
        (rect_area - 24.0).abs() < 1e-4,
        "rect area {rect_area:.6} != 24.0"
    );
}

#[test]
fn m49_offset_and_variable_offset_surface_certify_in_martensite() {
    let mut reg = TransientBrepRegistry::new();

    // 1. Constant normal offset of a curved bicubic patch.
    let base = curved_panel(0.0, 1.0);
    let dist = 1.25;
    let off = offset_surface(&base, dist).expect("offset_surface");
    assert_eq!(off.u_degree, base.u_degree);
    assert_eq!(off.v_degree, base.v_degree);
    assert_eq!(off.u_knots, base.u_knots);
    assert_eq!(off.v_knots, base.v_knots);
    let off_area = certify_patch(&mut reg, &off, "offset_surface_curved");
    assert!(off_area > 20.0, "unexpected offset area {off_area}");

    // 2. Variable bilinear offset of a 6x4 planar patch.
    let plane =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 4.0).expect("plane");
    let var = variable_offset_surface(&plane, [[0.5, 1.5], [1.5, 2.5]]).expect("var_offset");
    let var_area = certify_patch(&mut reg, &var, "variable_offset_plane");
    assert!(var_area > 24.0, "tilted variable offset area {var_area}");
    assert!((var.eval(0.5, 0.5)[2] - 1.5).abs() < 1e-10);
}

#[test]
fn m49_multi_surface_draft_certifies_coordinated_chain() {
    let mut reg = TransientBrepRegistry::new();
    let p0 =
        primitive_plane([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 5.0, 3.0).expect("p0");
    let p1 =
        primitive_plane([5.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 4.0, 3.0).expect("p1");
    let flanges = multi_surface_draft(
        &[p0, p1],
        &[SurfaceEdgeSide::VMax, SurfaceEdgeSide::VMax],
        [0.0, 0.0, 1.0],
        7.0,
        2.0,
    )
    .expect("multi_surface_draft");
    assert_eq!(flanges.len(), 2);

    let a0 = certify_patch(&mut reg, &flanges[0], "multi_draft_0");
    let a1 = certify_patch(&mut reg, &flanges[1], "multi_draft_1");
    assert!(
        (a0 + a1 - 18.0).abs() < 1e-2,
        "total draft area {} != 18.0",
        a0 + a1
    );
}

#[test]
fn m49_bridge_fillet_and_ball_corner_certify_in_martensite() {
    let mut reg = TransientBrepRegistry::new();
    let tol = ClassAContinuityTolerances::default();

    // 1. Class-A Bridge Fillet with G2 continuity on both sides.
    let sa = curved_panel(-6.0, 1.0);
    let sb = curved_panel(2.0, -1.0);
    let bridge = bridge_fillet(
        &sa,
        SurfaceEdgeSide::UMax,
        &sb,
        SurfaceEdgeSide::UMin,
        ContinuityOrder::G2Curvature,
        ContinuityOrder::G2Curvature,
        1.0,
        1.0,
    )
    .expect("bridge_fillet");
    let j_a = measure_surface_junction_continuity(
        &sa,
        SurfaceEdgeSide::UMax,
        &bridge,
        SurfaceEdgeSide::VMin,
        false,
        10,
    )
    .expect("j_a");
    let j_b = measure_surface_junction_continuity(
        &sb,
        SurfaceEdgeSide::UMin,
        &bridge,
        SurfaceEdgeSide::VMax,
        false,
        10,
    )
    .expect("j_b");
    assert!(j_a.satisfies(ContinuityOrder::G2Curvature, tol));
    assert!(j_b.satisfies(ContinuityOrder::G2Curvature, tol));
    let bridge_area = certify_patch(&mut reg, &bridge, "bridge_fillet_g2");
    assert!(bridge_area > 20.0, "bridge area {bridge_area}");

    // 2. 3-sided Spherical Ball Corner meeting 3 orthogonal quarter-cylinder fillets (R = 2.0 cm).
    let r = 2.0;
    let make_fillet = |u0: [f64; 3], u1: [f64; 3], axis: [f64; 3]| {
        let w = std::f64::consts::FRAC_1_SQRT_2;
        let mid = vec3::add(u0, u1);
        let shift = vec3::scale(axis, 3.0);
        let grid = vec![
            vec![vec3::scale(u0, r), vec3::add(vec3::scale(u0, r), shift)],
            vec![vec3::scale(mid, r), vec3::add(vec3::scale(mid, r), shift)],
            vec![vec3::scale(u1, r), vec3::add(vec3::scale(u1, r), shift)],
        ];
        let weights = vec![vec![1.0, 1.0], vec![w, w], vec![1.0, 1.0]];
        NurbsSurfacePatch::new(
            2,
            1,
            vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0],
            vec![0.0, 0.0, 1.0, 1.0],
            grid,
            Some(weights),
        )
        .expect("quarter fillet")
    };
    let f_xy = make_fillet([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, -1.0]);
    let f_yz = make_fillet([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]);
    let f_zx = make_fillet([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, -1.0, 0.0]);

    let corner = ball_corner(&f_xy, &f_yz, &f_zx, [0.0, 0.0, 0.0], r).expect("ball_corner");
    let corner_area = certify_patch(&mut reg, &corner, "ball_corner_octant");
    let expected_octant_area = 0.5 * PI * r * r;
    assert!(
        (corner_area - expected_octant_area).abs() < 1e-2,
        "ball corner area {corner_area:.6} != {expected_octant_area:.6}"
    );
}

#[test]
fn m49_planarize_hull_and_nurbs_to_bezier_certify_in_martensite() {
    let mut reg = TransientBrepRegistry::new();

    // 1. Planarize Hull on a wobbled bicubic surface.
    let mut wobbled = curved_panel(0.0, 1.0);
    wobbled.cv_grid[1][1][0] += 0.3;
    wobbled.cv_grid[2][2][0] -= 0.25;
    let planarized = planarize_hull(&wobbled, true).expect("planarize_hull");
    certify_patch(&mut reg, &planarized, "planarize_hull_u_rows");

    // 2. Exact NURBS-to-Bézier decomposition of a 2x2-span bicubic patch.
    let mut grid = vec![vec![[0.0; 3]; 5]; 5];
    for (iu, row) in grid.iter_mut().enumerate() {
        for (iv, pt) in row.iter_mut().enumerate() {
            let x = iu as f64 * 1.5;
            let y = iv as f64 * 1.2;
            let z = 0.35 * (x * 0.6).sin() + 0.25 * (y * 0.8).cos();
            *pt = [x, y, z];
        }
    }
    let knots = vec![0.0, 0.0, 0.0, 0.0, 0.5, 1.0, 1.0, 1.0, 1.0];
    let multi = NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("multi-span");
    let orig_area = certify_patch(&mut reg, &multi, "nurbs_multi_span_orig");
    let beziers = nurbs_to_bezier_patches(&multi).expect("nurbs_to_bezier_patches");
    assert_eq!(beziers.len(), 4);

    let mut bez_area_sum = 0.0;
    for (idx, bez) in beziers.iter().enumerate() {
        bez_area_sum += certify_patch(&mut reg, bez, &format!("bezier_patch_{idx}"));
    }
    assert!(
        (bez_area_sum - orig_area).abs() < 1e-3,
        "sum of Bezier areas {bez_area_sum:.6} != original area {orig_area:.6}"
    );

    // 3. Rational multi-span cylinder -> 4 exact rational Bézier patches.
    let cyl = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 2.5, 4.0).expect("cylinder");
    let cyl_area = certify_patch(&mut reg, &cyl, "rational_cyl_orig");
    let cyl_beziers = nurbs_to_bezier_patches(&cyl).expect("cyl bezier patches");
    assert_eq!(cyl_beziers.len(), 4);
    let mut cyl_bez_sum = 0.0;
    for (idx, bez) in cyl_beziers.iter().enumerate() {
        cyl_bez_sum += certify_patch(&mut reg, bez, &format!("cyl_bezier_{idx}"));
    }
    assert!(
        (cyl_bez_sum - cyl_area).abs() < 1e-3,
        "sum of rational cylinder Bezier areas {cyl_bez_sum:.6} != {cyl_area:.6}"
    );
}
