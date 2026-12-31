// SPDX-License-Identifier: GPL-2.0-only
//! The plane that is normal to an edge through a point (#4425).
use super::*;
use crate::{
    kernel::body_queries::project_point_on_curve,
    sketch::{SketchPlane, SketchPlaneOptions},
    tolerances::{DIRECTION_TOL, GEOMETRIC_COINCIDENCE_TOL},
    vec3,
};
use martensite_tkbrep::{brep_adaptor::BRepAdaptorCurve, topods};
use martensite_tkg3d::adaptor3d::Adaptor3dCurve;
use martensite_tkmath::geom_abs::CurveType;

impl PartKernelEvaluator<'_> {
    /// Resolve the plane through `point`, normal to the named edge.
    ///
    /// A straight edge has one normal direction, thus the point can be at any place (the reference
    /// calls it "normal to a line and through a point"). A point must be on a curved edge (#4432).
    ///
    /// Example: `let plane = backend.resolve_edge_normal_plane(body, edge.key(), point)?;`
    pub(crate) fn resolve_edge_normal_plane(
        &self,
        body: &NamedSolid,
        key: &[u8],
        point: [f64; 3],
    ) -> Result<SketchPlane, String> {
        let shape = body.native_edge(self.history, self.document, key)?;
        normal_plane(shape, point)
    }
}

fn normal_plane(shape: &Shape, point: [f64; 3]) -> Result<SketchPlane, String> {
    let edge = topods::edge(shape).map_err(|cause| cause.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&edge).map_err(|cause| cause.to_string())?;
    let (parameter, nearest) = nearest_on_edge(&curve, point)?;
    let kind = curve.get_type().map_err(|cause| cause.to_string())?;
    let is_straight = kind == CurveType::Line;
    let distance = vec3::dist(nearest, point);
    if !is_straight && distance > GEOMETRIC_COINCIDENCE_TOL {
        return Err(format!(
            "point {point:?} at {distance} cm from the edge of kind {kind:?}: expected a point on the \
             edge"
        ));
    }
    let origin = if is_straight { point } else { nearest };
    plane_across(&curve, parameter, origin)
}

fn plane_across(
    curve: &BRepAdaptorCurve,
    parameter: f64,
    origin: [f64; 3],
) -> Result<SketchPlane, String> {
    let (_, tangent) = curve.d1(parameter).map_err(|cause| cause.to_string())?;
    let tangent = [tangent.x(), tangent.y(), tangent.z()];
    let speed = vec3::norm(tangent);
    if speed <= DIRECTION_TOL {
        return Err(format!("edge at {origin:?}: expected a tangent direction"));
    }
    let normal = vec3::scale(tangent, 1.0 / speed);
    SketchPlane::from_origin_normal(origin, normal, SketchPlaneOptions::default())
        .map_err(|cause| cause.to_string())
}

/// The parameter and the place of the nearest point of the edge.
pub(super) fn nearest_on_edge(
    curve: &BRepAdaptorCurve,
    point: [f64; 3],
) -> Result<(f64, [f64; 3]), String> {
    let first = curve.first_parameter().map_err(|cause| cause.to_string())?;
    let last = curve.last_parameter().map_err(|cause| cause.to_string())?;
    let mut near = project_point_on_curve(curve, point, first, last)?;
    // The search only comes near to an end, and most points are the vertex at an end.
    for parameter in [first, last] {
        let end = curve.value(parameter).map_err(|cause| cause.to_string())?;
        let end = [end.x(), end.y(), end.z()];
        if vec3::dist(end, point) <= vec3::dist(near.1, point) {
            near = (parameter, end);
        }
    }
    Ok(near)
}
