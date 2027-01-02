// SPDX-License-Identifier: GPL-2.0-only
//! Project Tangent: fit an end of a curve to a surface, or to the crossing of two curves (#4405).
use super::{contact::Contact, open_ends};
use crate::{
    surfacing::{
        align_rebuild::elevate_curve_degree, curve_tools::reverse_curve, curves::NurbsCurve3D,
        primary_surfaces::NurbsSurfacePatch,
    },
    vec3,
};
use serde::{Deserialize, Serialize};

/// The direction on a surface that the tangent gets.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum TangentAlign {
    /// The tangent of the curve without its part along the normal of the surface.
    #[default]
    Normal,
    U,
    V,
}

/// What the end of the curve touches.
pub(crate) enum ContactTarget<'a> {
    Surface(&'a NurbsSurfacePatch),
    Crossing([&'a NurbsCurve3D; 2]),
}

/// The options of Project Tangent. Lengths are in cm and angles in radians.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct TangentProjection {
    pub at_start: bool,
    pub match_position: bool,
    pub match_tangent: bool,
    pub match_curvature: bool,
    pub align: TangentAlign,
    /// The contact on the surface; none is the place nearest to the end.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub target_uv: Option<[f64; 2]>,
    /// The step along the target, as a part of its range.
    pub parameter: f64,
    /// A factor on the length of the tangent; 0 keeps the length.
    pub tangent_scale: f64,
    /// The user locked the length. The result is the same as for the scale 0.
    pub keep_tangent_length: bool,
    /// Turns of the tangent about world X, Y and Z.
    pub rotation: [f64; 3],
    pub reverse: bool,
    /// All control points move, less with their distance from the end; else only those at the end.
    pub is_global: bool,
    pub contact_tolerance: f64,
}

/// Change `curve` at one end for its `target`. The other end stays.
///
/// # Example
/// `let made = project_tangent(&curve, &ContactTarget::Surface(&patch), &options)?;`
pub(crate) fn project_tangent(
    curve: &NurbsCurve3D,
    target: &ContactTarget<'_>,
    options: &TangentProjection,
) -> Result<NurbsCurve3D, String> {
    open_ends(curve)?;
    let turned = |curve: NurbsCurve3D| match options.at_start {
        true => curve,
        false => reverse_curve(&curve),
    };
    let source = with_enough_points(&turned(curve.clone()), options)?;
    let contact = Contact::find(&source, target, options)?;
    fitted_start(source, &contact, options).map(turned)
}

/// The far end keeps its place and its tangent, and each match needs one more free point here.
fn with_enough_points(
    curve: &NurbsCurve3D,
    options: &TangentProjection,
) -> Result<NurbsCurve3D, String> {
    let (least, degree) = match (options.match_curvature, options.match_tangent) {
        (true, _) => (6, 5),
        (false, true) => (4, 3),
        (false, false) => (2, 1),
    };
    if curve.control_points.len() >= least {
        return Ok(curve.clone());
    }
    elevate_curve_degree(curve, curve.degree.max(degree))
}

/// Move the first points of `curve`: the end, its neighbor for the tangent, and the third one for
/// the curvature.
fn fitted_start(
    mut curve: NurbsCurve3D,
    contact: &Contact,
    options: &TangentProjection,
) -> Result<NurbsCurve3D, String> {
    let (start, _) = curve.domain();
    let speed = vec3::norm(curve.d1(start));
    if options.match_position {
        let step = vec3::sub(contact.at, curve.control_points[0]);
        move_points(&mut curve, 0, step, options.is_global);
    }
    if !options.match_tangent {
        return Ok(curve);
    }
    let arm = first_arm(&curve) * speed * contact.length_factor;
    bend_start(&mut curve, contact, arm, options);
    Ok(curve)
}

/// Put the second point at the distance `arm` along the tangent, and the third one for the curvature.
fn bend_start(curve: &mut NurbsCurve3D, contact: &Contact, arm: f64, options: &TangentProjection) {
    let second = vec3::add(curve.control_points[0], vec3::scale(contact.along, arm));
    let step = vec3::sub(second, curve.control_points[1]);
    move_points(curve, 1, step, options.is_global);
    if options.match_curvature {
        let third = bent_point(curve, contact, arm);
        let step = vec3::sub(third, curve.control_points[2]);
        move_points(curve, 2, step, options.is_global);
    }
}

/// Move the point `index`. A global move also takes the points after it, up to the far end, which
/// stays.
fn move_points(curve: &mut NurbsCurve3D, index: usize, step: [f64; 3], is_global: bool) {
    let last = curve.control_points.len() - 1;
    let reach = if is_global { last - index } else { 1 };
    for offset in 0..reach {
        let part = 1.0 - offset as f64 / reach as f64;
        let point = &mut curve.control_points[index + offset];
        *point = vec3::add(*point, vec3::scale(step, part));
    }
}

fn weight(curve: &NurbsCurve3D, index: usize) -> f64 {
    curve.weights.as_ref().map_or(1.0, |all| all[index])
}

/// The distance from the first to the second point for a tangent with the length 1.
fn first_arm(curve: &NurbsCurve3D) -> f64 {
    let span = curve.knots[curve.degree + 1] - curve.knots[0];
    span / curve.degree as f64 * weight(curve, 0) / weight(curve, 1)
}

/// The third point for the curvature of the contact. Its part along the tangent does not change
/// the curvature, thus it stays (Farin, "Curves and Surfaces for CAGD", section 11.4).
fn bent_point(curve: &NurbsCurve3D, contact: &Contact, arm: f64) -> [f64; 3] {
    let (degree, start) = (curve.degree as f64, curve.knots[0]);
    let spans = [1, 2].map(|i| curve.knots[curve.degree + i] - start);
    let weights = weight(curve, 1).powi(2) / (weight(curve, 0) * weight(curve, 2));
    let height = arm * arm * degree / (degree - 1.0) * spans[1] / spans[0] * weights;
    let first = curve.control_points[0];
    let reach = vec3::dot(vec3::sub(curve.control_points[2], first), contact.along);
    let foot = vec3::add(first, vec3::scale(contact.along, reach));
    vec3::add(foot, vec3::scale(contact.curvature, height))
}

#[cfg(test)]
#[path = "project_tangent_tests.rs"]
mod tests;
