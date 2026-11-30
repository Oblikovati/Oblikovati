// SPDX-License-Identifier: GPL-2.0-only
//! Low-level 2D analytic distance and intersection helpers for Sketch Offset.

const MIN_OFFSET_CM: f64 = 1e-6;

pub(crate) fn unit_tangent_normal(a: [f64; 2], b: [f64; 2]) -> Option<([f64; 2], [f64; 2])> {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len = dx.hypot(dy);
    if !len.is_finite() || len <= MIN_OFFSET_CM {
        return None;
    }
    let t = [dx / len, dy / len];
    Some((t, [-t[1], t[0]]))
}

pub(crate) fn intersect_lines(
    p1: [f64; 2],
    d1: [f64; 2],
    p2: [f64; 2],
    d2: [f64; 2],
) -> Option<[f64; 2]> {
    let det = d1[0] * d2[1] - d1[1] * d2[0];
    if det.abs() < 1e-9 {
        return None;
    }
    let rhs = [p2[0] - p1[0], p2[1] - p1[1]];
    let t = (rhs[0] * d2[1] - rhs[1] * d2[0]) / det;
    let pt = [p1[0] + t * d1[0], p1[1] + t * d1[1]];
    (pt[0].is_finite() && pt[1].is_finite()).then_some(pt)
}

pub(crate) fn segments_intersect(a0: [f64; 2], a1: [f64; 2], b0: [f64; 2], b1: [f64; 2]) -> bool {
    let da = [a1[0] - a0[0], a1[1] - a0[1]];
    let db = [b1[0] - b0[0], b1[1] - b0[1]];
    let det = da[0] * db[1] - da[1] * db[0];
    if det.abs() < 1e-12 {
        return false;
    }
    let rhs = [b0[0] - a0[0], b0[1] - a0[1]];
    let t = (rhs[0] * db[1] - rhs[1] * db[0]) / det;
    let u = (rhs[0] * da[1] - rhs[1] * da[0]) / det;
    (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u)
}

pub(crate) fn point_to_segment_distance(p: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let len_sq = dx * dx + dy * dy;
    if len_sq <= 1e-18 {
        return (p[0] - a[0]).hypot(p[1] - a[1]);
    }
    let t = (((p[0] - a[0]) * dx + (p[1] - a[1]) * dy) / len_sq).clamp(0.0, 1.0);
    (p[0] - (a[0] + t * dx)).hypot(p[1] - (a[1] + t * dy))
}

pub(crate) fn distance_to_ellipse(
    p: [f64; 2],
    center: [f64; 2],
    major_axis: [f64; 2],
    [a, b]: [f64; 2],
) -> f64 {
    let dx = p[0] - center[0];
    let dy = p[1] - center[1];
    let px = dx * major_axis[0] + dy * major_axis[1];
    let py = -dx * major_axis[1] + dy * major_axis[0];
    let mut best_t = 0.0_f64;
    let mut best_sq = f64::INFINITY;
    let samples = 128;
    for i in 0..samples {
        let t = (i as f64 / samples as f64) * std::f64::consts::TAU;
        let ex = a * t.cos() - px;
        let ey = b * t.sin() - py;
        let sq = ex * ex + ey * ey;
        if sq < best_sq {
            best_sq = sq;
            best_t = t;
        }
    }
    let mut t = best_t;
    for _ in 0..8 {
        let (st, ct) = t.sin_cos();
        let ex = a * ct - px;
        let ey = b * st - py;
        let d1 = -a * st * ex + b * ct * ey;
        let d2 = a * a * st * st - a * ct * ex + b * b * ct * ct - b * st * ey;
        if d2.abs() < 1e-12 {
            break;
        }
        t -= d1 / d2;
    }
    let ex = a * t.cos() - px;
    let ey = b * t.sin() - py;
    ex.hypot(ey)
}
