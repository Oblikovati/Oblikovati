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
    let ((ua, la), (ub, lb)) = corner_unit_rays(corner, other_a, other_b)?;
    let (theta, setback) = bend_angle_and_setback(ua, ub, la.min(lb), radius)?;
    build_computed_bend(corner, ua, ub, theta, setback, radius)
}

fn build_computed_bend(
    corner: [f64; 3],
    ua: [f64; 3],
    ub: [f64; 3],
    theta: f64,
    setback: f64,
    radius: f64,
) -> Result<ComputedBend, String> {
    let (tangent_a, tangent_b) = (
        add(corner, scale(ua, setback)),
        add(corner, scale(ub, setback)),
    );
    let (bisector, center, normal) =
        bend_center_and_normal(corner, ua, ub, tangent_a, tangent_b, theta, radius)?;
    let text_position = add(center, scale(scale(bisector, -1.0), radius + 1.15));
    let sweep_radians = std::f64::consts::PI - theta;
    Ok(ComputedBend {
        tangent_a,
        tangent_b,
        center,
        normal,
        sweep_radians,
        text_position,
    })
}

type UnitRay = ([f64; 3], f64);
type BendFrame = ([f64; 3], [f64; 3], [f64; 3]);

fn corner_unit_rays(
    corner: [f64; 3],
    other_a: [f64; 3],
    other_b: [f64; 3],
) -> Result<(UnitRay, UnitRay), String> {
    let (va, vb) = (sub(other_a, corner), sub(other_b, corner));
    let (la, lb) = (norm(va), norm(vb));
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    if la <= tol || lb <= tol {
        return Err("bend corner: adjoining segment is degenerate".into());
    }
    Ok(((scale(va, 1.0 / la), la), (scale(vb, 1.0 / lb), lb)))
}

fn bend_angle_and_setback(
    ua: [f64; 3],
    ub: [f64; 3],
    min_len: f64,
    radius: f64,
) -> Result<(f64, f64), String> {
    let theta = dot(ua, ub).clamp(-1.0, 1.0).acos();
    if theta <= 1e-4 || (std::f64::consts::PI - theta) <= 1e-4 {
        return Err("bend corner: adjoining segments are collinear".into());
    }
    let setback = radius / (theta * 0.5).tan();
    let tol = crate::tolerances::GEOMETRIC_COINCIDENCE_TOL;
    if !setback.is_finite() || setback <= tol {
        return Err("bend corner: invalid setback distance".into());
    }
    if setback >= min_len - tol {
        return Err("bend radius exceeds adjoining segment length".into());
    }
    Ok((theta, setback))
}

fn bend_center_and_normal(
    corner: [f64; 3],
    ua: [f64; 3],
    ub: [f64; 3],
    tangent_a: [f64; 3],
    tangent_b: [f64; 3],
    theta: f64,
    radius: f64,
) -> Result<BendFrame, String> {
    let bisector = unit_dir(add(ua, ub), "bend corner: degenerate bisector")?;
    let center = add(corner, scale(bisector, radius / (theta * 0.5).sin()));
    let normal_raw = cross(sub(tangent_a, center), sub(tangent_b, center));
    let normal = unit_dir(normal_raw, "bend corner: degenerate arc plane")?;
    Ok((bisector, center, normal))
}

fn unit_dir(v: [f64; 3], err: &str) -> Result<[f64; 3], String> {
    let len = norm(v);
    if len <= crate::tolerances::DIRECTION_TOL {
        return Err(err.into());
    }
    Ok(scale(v, 1.0 / len))
}

use crate::vec3::add;

use crate::vec3::sub;

use crate::vec3::scale;

use crate::vec3::dot;

use crate::vec3::cross;

use crate::vec3::norm;
