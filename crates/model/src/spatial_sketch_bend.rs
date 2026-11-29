// SPDX-License-Identifier: GPL-2.0-only
//! Pure 3D geometry helpers for 3D Sketch Bend corner fillets and axis inference.
use super::SpatialAxis;

/// Computed tangent fillet arc and radius callout anchor for a 3D line corner.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ComputedBend {
    pub tangent_a: [f64; 3],
    pub tangent_b: [f64; 3],
    pub center: [f64; 3],
    pub normal: [f64; 3],
    pub sweep_radians: f64,
    pub text_position: [f64; 3],
}

/// Compute a 3D tangent corner fillet of `radius` (in working length units) at `corner`
/// between segments `(other_a -> corner)` and `(corner -> other_b)`.
pub fn compute_corner_bend(
    corner: [f64; 3],
    other_a: [f64; 3],
    other_b: [f64; 3],
    radius: f64,
) -> Result<ComputedBend, String> {
    if !radius.is_finite() || radius <= 1e-6 {
        return Err(format!("bend radius {radius}: expected finite positive"));
    }
    let va = sub(other_a, corner);
    let vb = sub(other_b, corner);
    let la = norm(va);
    let lb = norm(vb);
    if la <= 1e-6 || lb <= 1e-6 {
        return Err("bend corner: adjoining segment is degenerate".into());
    }
    let ua = scale(va, 1.0 / la);
    let ub = scale(vb, 1.0 / lb);
    let cos_theta = dot(ua, ub).clamp(-1.0, 1.0);
    let theta = cos_theta.acos();
    if theta <= 1e-4 || (std::f64::consts::PI - theta) <= 1e-4 {
        return Err("bend corner: adjoining segments are collinear".into());
    }
    let half = theta * 0.5;
    let setback = radius / half.tan();
    if !setback.is_finite() || setback <= 1e-6 {
        return Err("bend corner: invalid setback distance".into());
    }
    if setback >= la - 1e-6 || setback >= lb - 1e-6 {
        return Err("bend radius exceeds adjoining segment length".into());
    }
    let tangent_a = add(corner, scale(ua, setback));
    let tangent_b = add(corner, scale(ub, setback));
    let bisector_raw = add(ua, ub);
    let bisector_len = norm(bisector_raw);
    if bisector_len <= 1e-9 {
        return Err("bend corner: degenerate bisector".into());
    }
    let bisector = scale(bisector_raw, 1.0 / bisector_len);
    let center_dist = radius / half.sin();
    let center = add(corner, scale(bisector, center_dist));
    let ra = sub(tangent_a, center);
    let rb = sub(tangent_b, center);
    let normal_raw = cross(ra, rb);
    let normal_len = norm(normal_raw);
    if normal_len <= 1e-9 {
        return Err("bend corner: degenerate arc plane".into());
    }
    let normal = scale(normal_raw, 1.0 / normal_len);
    let sweep_radians = std::f64::consts::PI - theta;
    // Place the radius annotation text cleanly outside the bend along the corner bisector
    // away from center so it never overlaps the bend curve or adjoining segments.
    let outward = scale(bisector, -1.0);
    let text_position = add(center, scale(outward, radius + 1.15));
    Ok(ComputedBend {
        tangent_a,
        tangent_b,
        center,
        normal,
        sweep_radians,
        text_position,
    })
}

/// Infer whether a 3D line segment is aligned with a principal coordinate axis.
pub fn infer_line_axis(a: [f64; 3], b: [f64; 3]) -> Option<SpatialAxis> {
    let dx = (b[0] - a[0]).abs();
    let dy = (b[1] - a[1]).abs();
    let dz = (b[2] - a[2]).abs();
    let tol = 1e-4;
    if dx > tol && dy <= tol && dz <= tol {
        Some(SpatialAxis::X)
    } else if dy > tol && dx <= tol && dz <= tol {
        Some(SpatialAxis::Y)
    } else if dz > tol && dx <= tol && dy <= tol {
        Some(SpatialAxis::Z)
    } else {
        None
    }
}

fn add(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn sub(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn scale(v: [f64; 3], s: f64) -> [f64; 3] {
    [v[0] * s, v[1] * s, v[2] * s]
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn norm(v: [f64; 3]) -> f64 {
    dot(v, v).sqrt()
}
