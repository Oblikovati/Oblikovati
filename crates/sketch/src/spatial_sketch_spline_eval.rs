// SPDX-License-Identifier: GPL-2.0-only
//! Handle-aware cubic Hermite and B-spline evaluation helpers for 3D spatial splines.

use super::{SpatialSplineHandle, sample_bspline_curve};

pub(super) fn sample_interpolation_spline_with_handles(
    positions: &[[f64; 3]],
    handles: &[SpatialSplineHandle],
    segments: usize,
) -> Vec<[f64; 3]> {
    if positions.len() < 2 {
        return positions.to_vec();
    }
    let spans = positions.len() - 1;
    let per_span = (segments / spans).max(4);
    let mut out = Vec::with_capacity(spans * per_span + 1);
    for i in 0..spans {
        sample_hermite_span(positions, handles, i, per_span, &mut out);
    }
    out
}

fn sample_hermite_span(
    positions: &[[f64; 3]],
    handles: &[SpatialSplineHandle],
    i: usize,
    per_span: usize,
    out: &mut Vec<[f64; 3]>,
) {
    let m1 = interpolation_tangent(positions, handles, i);
    let m2 = interpolation_tangent(positions, handles, i + 1);
    for s in usize::from(i > 0)..=per_span {
        let t = s as f64 / per_span as f64;
        out.push(cubic_hermite(positions[i], positions[i + 1], m1, m2, t));
    }
}

fn interpolation_tangent(
    positions: &[[f64; 3]],
    handles: &[SpatialSplineHandle],
    index: usize,
) -> [f64; 3] {
    if let Some(handle) = handles.iter().find(|h| h.fit_point_index == index)
        && let Some(unit) = normalize_vec(handle.tangent)
    {
        let scale = handle.weight * local_chord_scale(positions, index);
        return [unit[0] * scale, unit[1] * scale, unit[2] * scale];
    }
    let prev = positions[index.saturating_sub(1)];
    let next = positions[(index + 1).min(positions.len() - 1)];
    [0, 1, 2].map(|c| 0.5 * (next[c] - prev[c]))
}

fn cubic_hermite(p0: [f64; 3], p1: [f64; 3], m0: [f64; 3], m1: [f64; 3], t: f64) -> [f64; 3] {
    let t2 = t * t;
    let t3 = t2 * t;
    let h00 = 2.0 * t3 - 3.0 * t2 + 1.0;
    let h10 = t3 - 2.0 * t2 + t;
    let h01 = -2.0 * t3 + 3.0 * t2;
    let h11 = t3 - t2;
    [0, 1, 2].map(|c| h00 * p0[c] + h10 * m0[c] + h01 * p1[c] + h11 * m1[c])
}

pub(super) fn sample_bspline_with_handles(
    positions: &[[f64; 3]],
    handles: &[SpatialSplineHandle],
    segments: usize,
) -> Vec<[f64; 3]> {
    if positions.len() < 3 {
        return sample_bspline_curve(positions, segments);
    }
    if let Some(bezier) = clamped_three_point_bezier(positions, handles) {
        return sample_bspline_curve(&bezier, segments);
    }
    let mut ctrl = positions.to_vec();
    for handle in handles {
        apply_bspline_handle(positions, handle, &mut ctrl);
    }
    sample_bspline_curve(&ctrl, segments)
}

fn clamped_three_point_bezier(
    positions: &[[f64; 3]],
    handles: &[SpatialSplineHandle],
) -> Option<[[f64; 3]; 4]> {
    if positions.len() != 3 {
        return None;
    }
    let h0 = handles.iter().find(|h| h.fit_point_index == 0)?;
    let h2 = handles.iter().find(|h| h.fit_point_index == 2)?;
    let (u0, u2) = (normalize_vec(h0.tangent)?, normalize_vec(h2.tangent)?);
    let d0 = h0.weight * dist3(positions[0], positions[1]);
    let d2 = h2.weight * dist3(positions[1], positions[2]);
    let c1 = shift_point(positions[0], u0, d0);
    let c2 = shift_point(positions[2], u2, -d2);
    Some([positions[0], c1, c2, positions[2]])
}

fn apply_bspline_handle(
    positions: &[[f64; 3]],
    handle: &SpatialSplineHandle,
    ctrl: &mut [[f64; 3]],
) {
    let Some(unit) = normalize_vec(handle.tangent) else {
        return;
    };
    let (n, idx) = (positions.len(), handle.fit_point_index);
    let scale = handle.weight * local_chord_scale(positions, idx);
    if idx == 0 {
        ctrl[1] = shift_point(positions[0], unit, scale);
    } else if idx == n - 1 {
        ctrl[n - 2] = shift_point(positions[n - 1], unit, -scale);
    } else if idx < n - 1 {
        ctrl[idx - 1] = shift_point(positions[idx], unit, -0.5 * scale);
        ctrl[idx + 1] = shift_point(positions[idx], unit, 0.5 * scale);
    }
}

fn shift_point(origin: [f64; 3], dir: [f64; 3], distance: f64) -> [f64; 3] {
    [0, 1, 2].map(|c| origin[c] + dir[c] * distance)
}

pub(super) fn normalize_vec(v: [f64; 3]) -> Option<[f64; 3]> {
    let len = (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt();
    (len > crate::tolerances::PARAMETRIC_TOL && len.is_finite()).then(|| v.map(|c| c / len))
}

fn dist3(a: [f64; 3], b: [f64; 3]) -> f64 {
    let d = ((b[0] - a[0]).powi(2) + (b[1] - a[1]).powi(2) + (b[2] - a[2]).powi(2)).sqrt();
    if d > crate::tolerances::PARAMETRIC_TOL {
        d
    } else {
        1.0
    }
}

fn local_chord_scale(positions: &[[f64; 3]], index: usize) -> f64 {
    let n = positions.len();
    if index == 0 {
        dist3(positions[0], positions[1])
    } else if index >= n - 1 {
        dist3(positions[n - 2], positions[n - 1])
    } else {
        0.5 * (dist3(positions[index - 1], positions[index])
            + dist3(positions[index], positions[index + 1]))
    }
}
