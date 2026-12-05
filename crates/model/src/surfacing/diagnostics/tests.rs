// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for M49 P3 diagnostic shading, differential geometry, surface curvature,
//! curve curvature combs, Zebra continuity, Isophote bands, and Draft angle analysis (#4255).

use super::*;
use crate::surfacing::curves::NurbsCurve3D;
use crate::surfacing::keypoint_curves::keypoint_circle;
use crate::surfacing::primary_surfaces::{
    NurbsSurfacePatch, primitive_cylinder, primitive_plane, primitive_sphere,
};
use crate::vec3;
use std::f64::consts::FRAC_PI_4;

fn approx_eq(actual: f64, expected: f64, tol: f64, label: &str) {
    let err = (actual - expected).abs();
    assert!(
        err <= tol,
        "{label}: expected {expected:.9}, got {actual:.9} (err {err:.3e} > tol {tol:.3e})"
    );
}

#[test]
fn analytic_curvature_on_plane_cylinder_and_sphere() {
    // 1. Plane: K = 0, H = 0, kappa_1 = kappa_2 = 0, infinite radius (None).
    let plane =
        primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 8.0, 6.0).expect("plane");
    let ps = eval_surface_curvature(&plane, 0.4, 0.7).expect("plane curvature");
    approx_eq(ps.gaussian, 0.0, 1e-12, "plane K");
    approx_eq(ps.mean, 0.0, 1e-12, "plane H");
    approx_eq(ps.kappa_max, 0.0, 1e-12, "plane k_max");
    approx_eq(ps.kappa_min, 0.0, 1e-12, "plane k_min");
    assert_eq!(ps.radius_max, None);
    assert_eq!(ps.radius_min, None);
    approx_eq(vec3::dot(ps.dir_max, ps.dir_min), 0.0, 1e-12, "plane dirs");

    // 2. Cylinder(r = 2.5): K = 0, |H| = 1/(2r), |k_1| = 1/r, k_2 = 0.
    let r_cyl = 2.5;
    let cyl = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], r_cyl, 10.0).expect("cyl");
    for &u in &[0.1, 0.33, 0.61, 0.87] {
        for &v in &[0.2, 0.5, 0.85] {
            let cs = eval_surface_curvature(&cyl, u, v).expect("cylinder curvature");
            approx_eq(cs.gaussian, 0.0, 1e-10, "cyl K");
            approx_eq(cs.mean.abs(), 0.5 / r_cyl, 1e-10, "cyl |H|");
            let k_nonzero = cs.kappa_max.abs().max(cs.kappa_min.abs());
            let k_zero = cs.kappa_max.abs().min(cs.kappa_min.abs());
            approx_eq(k_nonzero, 1.0 / r_cyl, 1e-10, "cyl |k_nonzero|");
            approx_eq(k_zero, 0.0, 1e-10, "cyl |k_zero|");

            // Principal directions must be orthonormal and orthogonal to the surface normal.
            approx_eq(vec3::norm(cs.dir_max), 1.0, 1e-12, "cyl |dir_max|");
            approx_eq(vec3::norm(cs.dir_min), 1.0, 1e-12, "cyl |dir_min|");
            approx_eq(vec3::dot(cs.dir_max, cs.dir_min), 0.0, 1e-12, "cyl ortho");
            approx_eq(vec3::dot(cs.dir_max, cs.normal), 0.0, 1e-12, "cyl dmax.n");

            // The zero-curvature principal direction must align with the cylinder Z axis.
            let axial_dir = if cs.kappa_max.abs() < cs.kappa_min.abs() {
                cs.dir_max
            } else {
                cs.dir_min
            };
            approx_eq(axial_dir[2].abs(), 1.0, 1e-9, "cyl axial principal dir");
            let curved_radius = if cs.kappa_max.abs() > cs.kappa_min.abs() {
                cs.radius_max
            } else {
                cs.radius_min
            };
            approx_eq(curved_radius.expect("cyl R"), r_cyl, 1e-9, "cyl R");
        }
    }

    // 3. Sphere(r = 3.2): K = 1/r^2, |H| = 1/r, kappa_max == kappa_min.
    let r_sph = 3.2;
    let sphere = primitive_sphere([1.0, -0.5, 2.0], r_sph).expect("sphere");
    for &u in &[0.12, 0.37, 0.64, 0.89] {
        for &v in &[0.2, 0.45, 0.78] {
            let ss = eval_surface_curvature(&sphere, u, v).expect("sphere curvature");
            approx_eq(ss.gaussian, 1.0 / (r_sph * r_sph), 1e-10, "sphere K");
            approx_eq(ss.mean.abs(), 1.0 / r_sph, 1e-10, "sphere |H|");
            approx_eq(ss.kappa_max, ss.kappa_min, 1e-7, "sphere k1 == k2");
            approx_eq(ss.kappa_max.abs(), 1.0 / r_sph, 1e-7, "sphere |k1|");
            approx_eq(ss.radius_max.expect("sph R1"), r_sph, 1e-6, "sphere R1");
            approx_eq(ss.radius_min.expect("sph R2"), r_sph, 1e-6, "sphere R2");
        }
    }

    // Grid sampler produces exact dimensions.
    let grid = sample_surface_curvature_grid(&cyl, 4, 3);
    assert_eq!(grid.len(), 4);
    assert!(grid.iter().all(|row| row.len() == 3));
    assert!(grid.iter().flatten().all(Option::is_some));
}

#[test]
fn surface_second_derivatives_match_finite_differences_on_rational_sphere() {
    let sphere = primitive_sphere([0.0; 3], 4.0).expect("sphere");
    let (u, v) = (0.31, 0.42);
    let d = eval_surface_derivatives(&sphere, u, v);
    let h = 1e-5;

    let duu_fd = vec3::scale(
        vec3::sub(
            eval_surface_derivatives(&sphere, u + h, v).du,
            eval_surface_derivatives(&sphere, u - h, v).du,
        ),
        0.5 / h,
    );
    let duv_fd = vec3::scale(
        vec3::sub(
            eval_surface_derivatives(&sphere, u, v + h).du,
            eval_surface_derivatives(&sphere, u, v - h).du,
        ),
        0.5 / h,
    );
    let dvv_fd = vec3::scale(
        vec3::sub(
            eval_surface_derivatives(&sphere, u, v + h).dv,
            eval_surface_derivatives(&sphere, u, v - h).dv,
        ),
        0.5 / h,
    );

    assert!(vec3::dist(d.duu, duu_fd) < 1e-4, "duu mismatch");
    assert!(vec3::dist(d.duv, duv_fd) < 1e-4, "duv mismatch");
    assert!(vec3::dist(d.dvv, dvv_fd) < 1e-4, "dvv mismatch");
}

#[test]
fn curve_curvature_comb_on_circle_line_and_inflected_s_curve() {
    // 1. Exact rational circle of radius 4.0 -> constant curvature 0.25, 0 inflections.
    let circle = keypoint_circle([0.0; 3], [0.0, 0.0, 1.0], 4.0).expect("circle");
    let comb = sample_curve_curvature_comb(&circle, 25, 2.0);
    assert_eq!(comb.samples.len(), 25);
    assert!(comb.inflection_parameters.is_empty());
    approx_eq(comb.max_curvature, 0.25, 1e-9, "circle max k");
    approx_eq(comb.min_curvature, 0.25, 1e-9, "circle min k");
    for s in &comb.samples {
        approx_eq(s.curvature, 0.25, 1e-9, "circle k");
        approx_eq(s.radius.expect("circle R"), 4.0, 1e-9, "circle R");
        // Needle length must equal scale * kappa = 2.0 * 0.25 = 0.5.
        approx_eq(
            vec3::dist(s.point, s.needle_end),
            0.5,
            1e-9,
            "circle needle len",
        );
        // Needle must be orthogonal to tangent.
        let needle_vec = vec3::sub(s.needle_end, s.point);
        approx_eq(vec3::dot(needle_vec, s.tangent), 0.0, 1e-9, "needle.T");
    }

    // 2. Straight line -> zero curvature, no inflections, needle_end == point.
    let line = NurbsCurve3D::from_cvs(1, vec![[0.0, 0.0, 0.0], [10.0, 0.0, 0.0]], None).expect("l");
    let line_comb = sample_curve_curvature_comb(&line, 9, 5.0);
    assert!(line_comb.inflection_parameters.is_empty());
    approx_eq(line_comb.max_curvature, 0.0, 1e-12, "line max k");
    for s in &line_comb.samples {
        assert_eq!(s.radius, None);
        assert!(vec3::dist(s.point, s.needle_end) < 1e-12);
    }

    // 3. Symmetric cubic S-curve -> exactly 1 inflection at t = 0.5 for both odd & even samples.
    let s_curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [1.0, 2.0, 0.0],
            [2.0, -2.0, 0.0],
            [3.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("s_curve");
    for &n in &[20usize, 21usize] {
        let sc = sample_curve_curvature_comb(&s_curve, n, 1.0);
        assert_eq!(
            sc.inflection_parameters.len(),
            1,
            "expected 1 inflection for n={n}, got {:?}",
            sc.inflection_parameters
        );
        approx_eq(sc.inflection_parameters[0], 0.5, 1e-3, "s_curve inflection");
        assert!(sc.peak_index.is_some());
        assert!(sc.max_curvature > 0.5);
    }
}

fn make_cubic_patch(x_rows: [f64; 4], z_rows: [f64; 4]) -> NurbsSurfacePatch {
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let cv_grid: Vec<Vec<[f64; 3]>> = (0..4)
        .map(|iu| {
            (0..4)
                .map(|iv| {
                    let y = (iv as f64) * 2.0;
                    [x_rows[iu], y, z_rows[iu]]
                })
                .collect()
        })
        .collect();
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, cv_grid, None).expect("cubic patch")
}

#[test]
fn zebra_stripe_continuity_across_g1_vs_g0_surface_junction() {
    let view_dir = [0.0, 0.0, 1.0];
    let config = ZebraShaderConfig {
        repeats: 1.0,
        color_scheme: ZebraColorScheme::BlackWhite,
        direction: ZebraDirection::Vertical,
        thickness: 0.5,
        rotation_rad: 0.0,
    };

    // Patch A runs from x = 0..3 with slope dz/dx = 0.5 at the shared edge x = 3 (z = 1.0).
    let patch_a = make_cubic_patch([0.0, 1.0, 2.0, 3.0], [0.0, 0.0, 0.5, 1.0]);
    // G1 neighbor Patch B continues smoothly from x = 3..6 with identical slope dz/dx = 0.5.
    let patch_b_g1 = make_cubic_patch([3.0, 4.0, 5.0, 6.0], [1.0, 1.5, 1.5, 1.0]);
    // G0 kinked neighbor Patch B drops with slope dz/dx = -0.15 at x = 3 (normal kink ~35 deg).
    let patch_b_g0 = make_cubic_patch([3.0, 4.0, 5.0, 6.0], [1.0, 0.85, 0.4, 0.0]);

    let mut max_g1_jump = 0.0_f64;
    let mut min_g0_jump = f64::INFINITY;
    for &v in &[0.1, 0.35, 0.5, 0.75, 0.9] {
        let na = patch_a.normal(1.0, v).expect("na");
        let nb_g1 = patch_b_g1.normal(0.0, v).expect("nb_g1");
        let nb_g0 = patch_b_g0.normal(0.0, v).expect("nb_g0");

        let sa = eval_zebra_screen_coord(na, view_dir, [0.0, 1.0, 0.0], &config).expect("sa");
        let sb_g1 =
            eval_zebra_screen_coord(nb_g1, view_dir, [0.0, 1.0, 0.0], &config).expect("sb_g1");
        let sb_g0 =
            eval_zebra_screen_coord(nb_g0, view_dir, [0.0, 1.0, 0.0], &config).expect("sb_g0");

        max_g1_jump = max_g1_jump.max((sa - sb_g1).abs());
        min_g0_jump = min_g0_jump.min((sa - sb_g0).abs());
    }
    assert!(
        max_g1_jump < 1e-10,
        "G1 junction must have continuous zebra coordinate, jump = {max_g1_jump:.3e}"
    );
    assert!(
        min_g0_jump > 0.1,
        "G0 kink junction must show clear zebra discontinuity, jump = {min_g0_jump:.3e}"
    );

    // Rotation changes zebra pattern and grid evaluator covers full domain.
    let rotated = ZebraShaderConfig {
        rotation_rad: FRAC_PI_4,
        ..config
    };
    let grid = eval_zebra_grid(&patch_a, 4, 4, view_dir, &rotated);
    assert_eq!(grid.len(), 4);
    assert!(
        grid.iter()
            .flatten()
            .all(|cell| { cell.is_some_and(|val| (0.0..=1.0).contains(&val)) })
    );
}

#[test]
fn draft_angle_exact_values_classification_and_undercut_detection() {
    let config = DraftAngleConfig {
        pull_direction: [0.0, 0.0, 1.0],
        positive_threshold_deg: 3.0,
        negative_threshold_deg: -1.0,
        positive_tolerance_deg: 2.0,
        negative_tolerance_deg: 0.5,
    };

    // 1. Horizontal plane (+90 deg -> Positive).
    let flat = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 5.0, 5.0).expect("flat");
    let flat_grid = eval_draft_grid(&flat, 3, 3, &config);
    for cell in flat_grid.iter().flatten() {
        let s = cell.expect("draft sample");
        approx_eq(s.angle_deg, 90.0, 1e-9, "flat draft");
        assert_eq!(s.classification, DraftClassification::Positive);
    }

    // 2. Vertical cylinder along pull axis (0 deg -> ZeroBand).
    let cyl = primitive_cylinder([0.0; 3], [0.0, 0.0, 1.0], 2.0, 6.0).expect("cyl");
    let cyl_grid = eval_draft_grid(&cyl, 5, 3, &config);
    for cell in cyl_grid.iter().flatten() {
        let s = cell.expect("cyl draft");
        approx_eq(s.angle_deg, 0.0, 1e-9, "cyl draft");
        assert_eq!(s.classification, DraftClassification::ZeroBand);
    }

    // 3. Tilted planes across all 5 regions.
    let cases = [
        (5.0_f64, DraftClassification::Positive),
        (1.5_f64, DraftClassification::PositiveMarginal),
        (0.0_f64, DraftClassification::ZeroBand),
        (-0.75_f64, DraftClassification::NegativeMarginal),
        (-6.0_f64, DraftClassification::Undercut),
    ];
    for (draft_deg, expected_class) in cases {
        let rad = draft_deg.to_radians();
        let tilted = primitive_plane(
            [0.0; 3],
            [0.0, 1.0, 0.0],
            [-rad.sin(), 0.0, rad.cos()],
            4.0,
            4.0,
        )
        .expect("tilted plane");
        let n = tilted.normal(0.5, 0.5).expect("normal");
        let sample = eval_draft_angle(n, &config).expect("draft sample");
        approx_eq(sample.angle_deg, draft_deg, 1e-9, "tilted plane draft");
        assert_eq!(sample.classification, expected_class);
    }
}

#[test]
fn isophote_false_color_ramp_and_mode_dispatch() {
    let view_dir = [0.0, 0.0, 1.0];
    let iso_cfg = IsophoteConfig {
        light_direction: [0.0, 0.0, 1.0],
        use_camera_view_vector: false,
        count: 8,
        thickness: 0.3,
        sharpness: 0.5,
        ..IsophoteConfig::default()
    };
    let top = eval_isophote_intensity([0.0, 0.0, 1.0], view_dir, &iso_cfg).expect("top");
    approx_eq(top, 1.0, 1e-6, "isophote at light pole is base colour");

    let sphere = primitive_sphere([0.0; 3], 2.0).expect("sphere");
    let iso_grid = eval_isophote_grid(&sphere, 4, 5, view_dir, &iso_cfg);
    assert_eq!(iso_grid.len(), 4);
    for row in &iso_grid {
        for cell in &row[1..4] {
            let val = cell.expect("interior sphere isophote");
            assert!((0.0..=1.0).contains(&val));
        }
    }

    // 5-stop false-color ramp verification.
    assert_eq!(
        curvature_false_color_rgba(-2.0, -2.0, 2.0),
        [0.0, 0.0, 1.0, 1.0]
    );
    assert_eq!(
        curvature_false_color_rgba(-1.0, -2.0, 2.0),
        [0.0, 1.0, 1.0, 1.0]
    );
    assert_eq!(
        curvature_false_color_rgba(0.0, -2.0, 2.0),
        [0.0, 1.0, 0.0, 1.0]
    );
    assert_eq!(
        curvature_false_color_rgba(1.0, -2.0, 2.0),
        [1.0, 1.0, 0.0, 1.0]
    );
    assert_eq!(
        curvature_false_color_rgba(2.0, -2.0, 2.0),
        [1.0, 0.0, 0.0, 1.0]
    );
    assert_eq!(
        curvature_false_color_rgba(5.0, 1.0, 1.0),
        [0.0, 1.0, 0.0, 1.0]
    );

    // Mode scalar dispatch across all 11 DiagnosticShaderMode variants.
    let sample = eval_surface_curvature(&sphere, 0.25, 0.5).expect("sphere sample");
    let z_cfg = ZebraShaderConfig::default();
    let d_cfg = DraftAngleConfig::default();
    let modes = [
        DiagnosticShaderMode::Zebra,
        DiagnosticShaderMode::HighlightLines,
        DiagnosticShaderMode::LightTunnel,
        DiagnosticShaderMode::Isophote,
        DiagnosticShaderMode::GaussianCurvature,
        DiagnosticShaderMode::MeanCurvature,
        DiagnosticShaderMode::MinCurvature,
        DiagnosticShaderMode::MaxCurvature,
        DiagnosticShaderMode::DraftAngle,
        DiagnosticShaderMode::Orientation,
        DiagnosticShaderMode::ClayAo,
    ];
    for mode in modes {
        let v = eval_mode_scalar(&sample, mode, view_dir, &z_cfg, &iso_cfg, &d_cfg);
        assert!(
            v.is_some_and(f64::is_finite),
            "mode {mode:?} returned {v:?}"
        );
    }
}
