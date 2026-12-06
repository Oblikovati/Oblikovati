// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn keypoint_circle_has_exact_radius_and_curvature() {
    let center = [1.5, -2.0, 3.25];
    let normal = [1.0, 2.0, 3.0];
    let radius = 4.5;
    let circle = keypoint_circle(center, normal, radius).expect("circle");
    let n_hat = vec3::normalize(normal, 1e-12).expect("normal");

    for i in 0..=40 {
        let t = i as f64 / 40.0;
        let p = circle.eval(t);
        let r_err = (vec3::dist(p, center) - radius).abs();
        assert!(r_err < 1e-12, "circle radius error {r_err} at t={t}");
        let plane_err = vec3::dot(vec3::sub(p, center), n_hat).abs();
        assert!(plane_err < 1e-12, "circle plane error {plane_err} at t={t}");
        let k_err = (circle.curvature(t) - 1.0 / radius).abs();
        assert!(k_err < 1e-10, "circle curvature error {k_err} at t={t}");
    }
    let len_err = (circle.arc_length(32) - TAU * radius).abs();
    assert!(len_err < 1e-9, "circle circumference error {len_err}");
}

#[test]
fn keypoint_arc_three_point_hits_all_points_and_exact_radius() {
    let radius = 5.0;
    let p0 = [radius, 0.0, 2.0];
    let mid = [0.0, radius, 2.0];
    let p1 = [-radius * 0.5_f64.sqrt(), -radius * 0.5_f64.sqrt(), 2.0];
    let arc = keypoint_arc_three_point(p0, mid, p1).expect("3-point arc");

    assert!(vec3::dist(arc.eval(0.0), p0) < 1e-12);
    assert!(vec3::dist(arc.eval(1.0), p1) < 1e-12);

    let center = [0.0, 0.0, 2.0];
    for i in 0..=64 {
        let t = i as f64 / 64.0;
        let p = arc.eval(t);
        let r_err = (vec3::dist(p, center) - radius).abs();
        assert!(r_err < 1e-12, "arc radius error {r_err} at t={t}");
    }
    // Bisect along the monotonic arc angle to verify exact passage through `mid`.
    let mut lo = 0.0_f64;
    let mut hi = 1.0_f64;
    for _ in 0..60 {
        let tm = 0.5 * (lo + hi);
        let d = vec3::sub(arc.eval(tm), center);
        let mut ang = d[1].atan2(d[0]);
        if ang < 0.0 {
            ang += TAU;
        }
        if ang < FRAC_PI_2 {
            lo = tm;
        } else {
            hi = tm;
        }
    }
    let mid_err = vec3::dist(arc.eval(0.5 * (lo + hi)), mid);
    assert!(mid_err < 1e-12, "arc missed mid point: {mid_err}");
}

#[test]
fn keypoint_ellipse_satisfies_exact_conic_equation() {
    let center = [2.0, -1.0, 0.5];
    let a = 6.0;
    let b = 2.5;
    let major = [a, 0.0, 0.0];
    let minor = [0.0, b, 0.0];
    let ellipse = keypoint_ellipse(center, major, minor).expect("ellipse");

    for i in 0..=48 {
        let t = i as f64 / 48.0;
        let d = vec3::sub(ellipse.eval(t), center);
        let conic = (d[0] / a).powi(2) + (d[1] / b).powi(2);
        let err = (conic - 1.0).abs();
        assert!(err < 1e-12, "ellipse conic error {err} at t={t}");
        assert!(d[2].abs() < 1e-12);
    }
}

#[test]
fn keypoint_line_is_exact_linear_interpolation() {
    let line = keypoint_line([1.0, 2.0, 3.0], [5.0, -2.0, 7.0]).expect("line");
    assert!(vec3::dist(line.eval(0.5), [3.0, 0.0, 5.0]) < 1e-12);
    assert!(line.curvature(0.5) < 1e-12);
}
