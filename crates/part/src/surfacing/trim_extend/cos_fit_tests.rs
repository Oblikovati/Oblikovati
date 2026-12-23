// SPDX-License-Identifier: GPL-2.0-only
//! A long curve, and a curve with corners, on a curved surface (#4426).

use super::project_curve_onto_surface;
use crate::surfacing::{curves::NurbsCurve3D, primary_surfaces::NurbsSurfacePatch};
use crate::vec3;

const LIMIT: f64 = 1.0e-5;
const DOWN: [f64; 3] = [0.0, 0.0, -1.0];

/// A crowned patch, 40 cm by 10 cm.
fn long_patch() -> NurbsSurfacePatch {
    let height = [0.0, 1.0, 1.5, 0.5];
    let row = |iu: usize| {
        let point = |iv: usize| {
            let (x, y) = (iu as f64 * 40.0 / 3.0, iv as f64 * 10.0 / 3.0);
            [x, y, height[iu] * height[iv]]
        };
        (0..4).map(point).collect()
    };
    let knots = vec![0.0, 0.0, 0.0, 0.0, 1.0, 1.0, 1.0, 1.0];
    let grid = (0..4).map(row).collect();
    NurbsSurfacePatch::new(3, 3, knots.clone(), knots, grid, None).expect("patch")
}

/// A wave of `count` poles along the patch.
fn wave(degree: usize, count: usize) -> NurbsCurve3D {
    let pole = |i: usize| {
        let x = 1.0 + 38.0 * i as f64 / (count - 1) as f64;
        let y = if i.is_multiple_of(2) { 2.0 } else { 8.0 };
        [x, y, 3.0]
    };
    NurbsCurve3D::from_cvs(degree, (0..count).map(pole).collect(), None).expect("wave")
}

/// Compare with the source at points that the fit did not use for its checks.
fn assert_on_curve(curve: &NurbsCurve3D, patch: &NurbsSurfacePatch, direction: Option<[f64; 3]>) {
    let cos = project_curve_onto_surface(curve, patch, direction).expect("projection");
    assert!(cos.max_3d_residual < LIMIT, "{}", cos.max_3d_residual);
    for i in 0..=997 {
        let alpha = f64::from(i) / 997.0;
        let [u, v] = cos.eval(alpha);
        let miss = vec3::sub(patch.eval(u, v), curve.eval(alpha));
        let error = match direction {
            Some(_) => miss[0].hypot(miss[1]),
            None => foot_error(miss, patch, [u, v]),
        };
        assert!(error < 2.0 * LIMIT, "alpha {alpha}: {error:.3e}");
    }
}

/// At the closest point, the connecting line has no part along the surface.
fn foot_error(miss: [f64; 3], patch: &NurbsSurfacePatch, [u, v]: [f64; 2]) -> f64 {
    let along = |tangent: [f64; 3]| {
        let unit = vec3::normalize(tangent, crate::tolerances::SINGULARITY_TOL).expect("tangent");
        vec3::dot(miss, unit).abs()
    };
    along(patch.du(u, v)).max(along(patch.dv(u, v)))
}

#[test]
fn a_long_smooth_curve_converges() {
    let (curve, patch) = (wave(3, 120), long_patch());
    assert_on_curve(&curve, &patch, Some(DOWN));
    assert_on_curve(&curve, &patch, None);
}

#[test]
fn a_curve_with_corners_converges() {
    let (curve, patch) = (wave(1, 9), long_patch());
    assert_on_curve(&curve, &patch, Some(DOWN));
    assert_on_curve(&curve, &patch, None);
}
