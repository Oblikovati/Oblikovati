// SPDX-License-Identifier: GPL-2.0-only
//! The place of a point that is attached to a curve or a surface at fixed parameters (#4430).

use super::{
    curve_nearest::nearest_on_edge,
    differential::edge_curve_and_range,
    face_curves::{parameters_on_face, surface_of},
    face_region::FaceRegion,
    locator_geometry::{nearest_place, text},
};
use crate::{
    surfacing::primary_surfaces::orthogonal_unit,
    tolerances::{CURVE_PARAM_KNOT_TOL, DIRECTION_TOL, SINGULARITY_TOL},
    vec3::{cross, dot, norm, normalize, scale, sub},
};
use martensite_tkbrep::{
    brep::BRepTool,
    topods::{self, Shape},
};
use martensite_tkernel::precision::is_infinite;
use martensite_tkg3d::adaptor3d::{Adaptor3dCurve, Adaptor3dSurface};

type Vec3 = [f64; 3];
type Range = [f64; 2];

/// The unit directions of the parent at an attached point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum PlaceFrame {
    Curve {
        tangent: Vec3,
        normal: Vec3,
        binormal: Vec3,
    },
    Surface {
        tangent_u: Vec3,
        tangent_v: Vec3,
        normal: Vec3,
    },
}

/// Where an attached point is now.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AttachedPlace {
    pub position: Vec3,
    /// None where the parent has no tangent, as at the top of a cone.
    pub frame: Option<PlaceFrame>,
    /// The parameters are past the ends of the geometry, thus the point is at the nearest end.
    pub is_out_of_range: bool,
    /// The place is in a removed part of the geometry.
    pub is_outside_trim: bool,
}

/// The place of `edge` at `parameter`.
///
/// Example: `let place = place_on_edge(&edge, 0.5)?.position;`
pub(crate) fn place_on_edge(edge: &Shape, parameter: f64) -> Result<AttachedPlace, String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    // A line and a circle have no ends of their own, thus the edge gives them.
    let range = curve_ends(edge)?.unwrap_or([start, end]);
    let at = parameter.clamp(range[0], range[1]);
    let (place, d1, d2) = curve.d2(at).map_err(text)?;
    let [d1, d2] = [d1, d2].map(|it| [it.x(), it.y(), it.z()]);
    Ok(AttachedPlace {
        position: [place.x(), place.y(), place.z()],
        frame: curve_frame(d1, d2),
        is_out_of_range: is_past(parameter, range),
        is_outside_trim: is_past(at, [start, end]),
    })
}

/// The place of `face` at the parameters `uv`.
///
/// Example: `let place = place_on_face(&face, [0.25, 0.625])?.position;`
pub(crate) fn place_on_face(face: &Shape, uv: [f64; 2]) -> Result<AttachedPlace, String> {
    let region = FaceRegion::new(face)?;
    let ends = surface_ends(face)?;
    let at = [0, 1].map(|i| ends[i].map_or(uv[i], |[low, high]| uv[i].clamp(low, high)));
    Ok(AttachedPlace {
        position: region.place(at)?,
        frame: surface_frame(&region, at)?,
        is_out_of_range: [0, 1]
            .iter()
            .any(|i| ends[*i].is_some_and(|it| is_past(uv[*i], it))),
        is_outside_trim: !region.contains(at)?,
    })
}

/// The parameter of `edge` at its place that is nearest to `at`.
///
/// Example: `let parameter = parameter_near(&edge, [1.0, 2.0, 0.0])?;`
pub(crate) fn parameter_near(edge: &Shape, at: Vec3) -> Result<f64, String> {
    nearest_on_edge(edge, at).map(|foot| foot.parameter)
}

/// The parameters of `face` at the place inside its borders that is nearest to `at`.
///
/// Example: `let uv = parameters_near(&face, [1.0, 2.0, 0.0])?;`
pub(crate) fn parameters_near(face: &Shape, at: Vec3) -> Result<[f64; 2], String> {
    let inside = nearest_place(face, at)?;
    parameters_on_face(face, inside).map(|(u, v)| [u, v])
}

fn is_past(parameter: f64, [low, high]: Range) -> bool {
    parameter < low - CURVE_PARAM_KNOT_TOL || parameter > high + CURVE_PARAM_KNOT_TOL
}

/// None for a direction that is periodic or that has no end.
fn finite_ends(ends: Range, is_periodic: bool) -> Option<Range> {
    (!is_periodic && !ends.iter().any(|end| is_infinite(*end))).then_some(ends)
}

fn curve_ends(edge: &Shape) -> Result<Option<Range>, String> {
    let (curve, ..) = BRepTool::curve(&topods::edge(edge).map_err(text)?).map_err(text)?;
    Ok(curve.get().and_then(|curve| {
        let ends = [curve.first_parameter(), curve.last_parameter()];
        finite_ends(ends, curve.is_periodic())
    }))
}

fn surface_ends(face: &Shape) -> Result<[Option<Range>; 2], String> {
    let surface = surface_of(face)?;
    let (u0, u1, v0, v1) = surface.bounds();
    Ok([
        finite_ends([u0, u1], surface.is_u_periodic()),
        finite_ends([v0, v1], surface.is_v_periodic()),
    ])
}

/// The normal goes to the center of the curvature. A straight curve has no such side, thus any
/// direction that is square to it is correct.
fn curve_frame(d1: Vec3, d2: Vec3) -> Option<PlaceFrame> {
    let tangent = normalize(d1, SINGULARITY_TOL)?;
    let bend = sub(d2, scale(tangent, dot(d2, tangent)));
    let least = DIRECTION_TOL * norm(d2).max(dot(d1, d1));
    let normal = normalize(bend, least).unwrap_or_else(|| orthogonal_unit(tangent));
    Some(PlaceFrame::Curve {
        tangent,
        normal,
        binormal: cross(tangent, normal),
    })
}

fn surface_frame(region: &FaceRegion, at: [f64; 2]) -> Result<Option<PlaceFrame>, String> {
    let along = region.surface.d1(at[0], at[1]).map_err(text)?;
    let unit = |it: Vec3| normalize(it, SINGULARITY_TOL);
    let tangents = [along.d1u, along.d1v].map(|it| unit([it.x(), it.y(), it.z()]));
    let normal = region.normal(at)?;
    Ok(match (tangents, normal) {
        ([Some(tangent_u), Some(tangent_v)], Some(normal)) => Some(PlaceFrame::Surface {
            tangent_u,
            tangent_v,
            normal,
        }),
        _ => None,
    })
}

#[cfg(test)]
#[path = "attached_place_tests.rs"]
mod tests;
