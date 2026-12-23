// SPDX-License-Identifier: GPL-2.0-only
//! Pure 3D geometry helpers for 3D Sketch Bend corner fillets and axis inference.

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
    if !radius.is_finite() || radius <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err(format!("bend radius {radius}: expected finite positive"));
    }
    let va = sub(other_a, corner);
    let vb = sub(other_b, corner);
    let la = norm(va);
    let lb = norm(vb);
    if la <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
        || lb <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
    {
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
    if !setback.is_finite() || setback <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL {
        return Err("bend corner: invalid setback distance".into());
    }
    if setback >= la - crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
        || setback >= lb - crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
    {
        return Err("bend radius exceeds adjoining segment length".into());
    }
    let tangent_a = add(corner, scale(ua, setback));
    let tangent_b = add(corner, scale(ub, setback));
    let bisector_raw = add(ua, ub);
    let bisector_len = norm(bisector_raw);
    if bisector_len <= crate::tolerances::DIRECTION_TOL {
        return Err("bend corner: degenerate bisector".into());
    }
    let bisector = scale(bisector_raw, 1.0 / bisector_len);
    let center_dist = radius / half.sin();
    let center = add(corner, scale(bisector, center_dist));
    let ra = sub(tangent_a, center);
    let rb = sub(tangent_b, center);
    let normal_raw = cross(ra, rb);
    let normal_len = norm(normal_raw);
    if normal_len <= crate::tolerances::DIRECTION_TOL {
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

use crate::vec3::add;

use crate::vec3::sub;

use crate::vec3::scale;

use crate::vec3::dot;

use crate::vec3::cross;

use crate::vec3::norm;
