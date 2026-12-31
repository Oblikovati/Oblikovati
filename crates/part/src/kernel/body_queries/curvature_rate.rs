// SPDX-License-Identifier: GPL-2.0-only
//! How fast the curvature changes along a curve or across a face, in 1/cm² (the G3 value of
//! `analysis.continuity`, #4405). The values come from the exact third derivatives.

use super::differential::edge_curve_and_range;
use crate::{
    history::DocumentEditHistory,
    identity::DocumentGuid,
    kernel::NamedSolid,
    tolerances::{SINGULARITY_TOL, SQUARED_SOLVER_TOL},
    vec3::{add, cross, dot, norm, scale, sub},
};
use martensite_tkbrep::{brep_adaptor::BRepAdaptorSurface, topods};
use martensite_tkg3d::adaptor3d::{Adaptor3dCurve, Adaptor3dSurface};
use martensite_tkmath::gp::Vector3;

/// The derivatives of a surface at one point, by the number of steps in V: `second[1]` is the
/// mixed derivative, and `third[1]` is two times in U and one time in V.
pub(super) struct SurfaceJet {
    pub(super) first: [[f64; 3]; 2],
    pub(super) second: [[f64; 3]; 3],
    pub(super) third: [[f64; 3]; 4],
}

/// The change of the curvature vector for each centimeter of a curve with these derivatives.
/// It is the third derivative on the length of the curve, without its part along the curve, and
/// thus it also has a value where the curve is straight. `None` for a point without a direction.
///
/// Example: `curve_curvature_rate([[1.0, 0.0, 0.0], [0.0; 3], [0.0, 0.0, 6.0]])` is
/// `Some([0.0, 0.0, 6.0])`.
pub(super) fn curve_curvature_rate([d1, d2, d3]: [[f64; 3]; 3]) -> Option<[f64; 3]> {
    let speed = norm(d1);
    if !speed.is_finite() || speed <= SINGULARITY_TOL {
        return None;
    }
    let along = scale(d1, 1.0 / speed);
    let across = |v: [f64; 3]| sub(v, scale(along, dot(v, along)));
    let from_speed = scale(across(d2), 3.0 * dot(d2, along) / speed);
    let rate = scale(sub(across(d3), from_speed), speed.powi(3).recip());
    Some(rate)
}

/// The change of the normal curvature for each centimeter in `direction`, on the section of the
/// surface with the plane of `normal` and `direction`. Both are unit vectors. `None` for a point
/// where the surface has no tangent plane.
///
/// Example: `section_curvature_rate(&jet, [0.0, 0.0, 1.0], [1.0, 0.0, 0.0])`.
pub(super) fn section_curvature_rate(
    jet: &SurfaceJet,
    normal: [f64; 3],
    direction: [f64; 3],
) -> Option<f64> {
    let along = parameters_of(jet.first, direction)?;
    let bend = jet.second_along(along, along);
    // The section stays in its plane, thus the second derivative has no part in the surface.
    let turn = parameters_of(jet.first, scale(bend, -1.0))?;
    let mixed = scale(jet.second_along(along, turn), 3.0);
    Some(dot(normal, add(jet.third_along(along), mixed)))
}

impl SurfaceJet {
    /// The second derivative with one step in each of two directions of the parameters.
    fn second_along(&self, [a, b]: [f64; 2], [c, d]: [f64; 2]) -> [f64; 3] {
        let [uu, uv, vv] = self.second;
        sum([scale(uu, a * c), scale(uv, a * d + b * c), scale(vv, b * d)])
    }

    /// The third derivative with three steps in one direction of the parameters.
    fn third_along(&self, [a, b]: [f64; 2]) -> [f64; 3] {
        let [uuu, uuv, uvv, vvv] = self.third;
        sum([
            scale(uuu, a * a * a),
            scale(uuv, 3.0 * a * a * b),
            scale(uvv, 3.0 * a * b * b),
            scale(vvv, b * b * b),
        ])
    }
}

fn sum<const N: usize>(parts: [[f64; 3]; N]) -> [f64; 3] {
    parts.into_iter().fold([0.0; 3], add)
}

/// The steps in U and V that go along `v`, without its part away from the surface.
fn parameters_of([du, dv]: [[f64; 3]; 2], v: [f64; 3]) -> Option<[f64; 2]> {
    let normal = cross(du, dv);
    let area = dot(normal, normal);
    if !area.is_finite() || area <= SQUARED_SOLVER_TOL {
        return None;
    }
    let part = |first, second| dot(cross(first, second), normal) / area;
    Some([part(v, dv), part(du, v)])
}

fn parts(v: Vector3) -> [f64; 3] {
    [v.x(), v.y(), v.z()]
}

impl NamedSolid {
    /// The change of the curvature vector along the edge at parameter `at`, in 1/cm²; `None`
    /// where the edge has no direction.
    ///
    /// Example: `body.body_edge_curvature_rate(history, document, &key, 0.5)?`.
    pub(crate) fn body_edge_curvature_rate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        edge_key: &str,
        at: f64,
    ) -> Result<Option<[f64; 3]>, String> {
        let edge = self.resolve_edge_by_wire_key(history, document, edge_key)?;
        let (curve, _, _) = edge_curve_and_range(edge)?;
        let (_, d1, d2, d3) = curve.d3(at).map_err(|cause| cause.to_string())?;
        Ok(curve_curvature_rate([d1, d2, d3].map(parts)))
    }

    /// The change of the normal curvature of the face at `uv` in `direction`, in 1/cm²; `None`
    /// where the face has no tangent plane, such as the top of a cone.
    ///
    /// Example: `body.body_face_curvature_rate(history, document, &key, uv, (normal, across))?`.
    pub(crate) fn body_face_curvature_rate(
        &self,
        history: &DocumentEditHistory,
        document: DocumentGuid,
        face_key: &str,
        uv: [f64; 2],
        (normal, direction): ([f64; 3], [f64; 3]),
    ) -> Result<Option<f64>, String> {
        let face = self.resolve_face_by_wire_key(history, document, face_key)?;
        let face = topods::face(&face).map_err(|cause| cause.to_string())?;
        let surface =
            BRepAdaptorSurface::with_face(&face, true).map_err(|cause| cause.to_string())?;
        let jet = jet_at(&surface, uv)?;
        Ok(section_curvature_rate(&jet, normal, direction))
    }
}

fn jet_at(surface: &BRepAdaptorSurface, [u, v]: [f64; 2]) -> Result<SurfaceJet, String> {
    let at = surface.d3(u, v).map_err(|cause| cause.to_string())?;
    Ok(SurfaceJet {
        first: [at.d1u, at.d1v].map(parts),
        second: [at.d2u, at.d2uv, at.d2v].map(parts),
        third: [at.d3u, at.d3uuv, at.d3uvv, at.d3v].map(parts),
    })
}

#[cfg(test)]
#[path = "curvature_rate_tests.rs"]
mod tests;
