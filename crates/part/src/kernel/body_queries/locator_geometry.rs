// SPDX-License-Identifier: GPL-2.0-only
//! Exact places on an edge or a face for the measurement locators (#4405).
//!
//! A place on an edge is a part of its parameter range, and a place on a face is a part of the two
//! ranges, thus an end stays an end when an edit makes the geometry larger.

use super::{
    curve_nearest::{nearest_on_curve, nearest_on_edge},
    differential::{curve_curvature_and_normal, edge_curve_and_range},
    differential_helpers::clamped_surface_bounds,
    spatial_helpers::{make_vertex_shape, nearest_places},
};
use crate::{
    tolerances::{CONFUSION_TOL, PICK_HIT_TOL_CM, SINGULARITY_TOL},
    vec3::{add, cross, dist, dot, norm, normalize, scale, sub},
};
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topods::{self, Shape},
};
use martensite_tkg3d::adaptor3d::{Adaptor3dCurve, Adaptor3dSurface};
use martensite_tkmath::gp::Point3;

type Vec3 = [f64; 3];

/// The places at which a curve must be on its circle; more than a rational spline can fake.
const INTERVALS: usize = 64;

/// The place at `part` (0 to 1) of the parameter range of an edge.
pub(crate) fn edge_place(edge: &Shape, part: f64) -> Result<Vec3, String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    value(&curve, start + (end - start) * part)
}

/// The part (0 to 1) of the parameter range of an edge that is nearest to `at`.
pub(crate) fn edge_part_near(edge: &Shape, at: Vec3) -> Result<f64, String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    let found = nearest_on_curve(&curve, at, [start, end])?.parameter;
    Ok(((found - start) / (end - start)).clamp(0.0, 1.0))
}

/// The curvature (1/cm) of an edge at `part` of its range. A straight line has zero.
pub(crate) fn edge_curvature(edge: &Shape, part: f64) -> Result<f64, String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    let (_, d1, d2) = curve.d2(start + (end - start) * part).map_err(text)?;
    let [d1, d2] = [d1, d2].map(|v| [v.x(), v.y(), v.z()]);
    Ok(curve_curvature_and_normal(d1, d2).0)
}

/// The center, the axis, and the radius in cm of a round edge; `None` for each other curve. A rational spline
/// can be an exact circle, thus its shape decides and not its type.
pub(crate) fn edge_circle(edge: &Shape) -> Result<Option<(Vec3, Vec3, f64)>, String> {
    let (curve, start, end) = edge_curve_and_range(edge)?;
    let (at, d1, d2) = curve.d2(0.5 * (start + end)).map_err(text)?;
    let [d1, d2] = [d1, d2].map(|v| [v.x(), v.y(), v.z()]);
    let (curvature, toward) = curve_curvature_and_normal(d1, d2);
    let Some(axis) = normalize(cross(d1, d2), SINGULARITY_TOL).filter(|_| curvature > 0.0) else {
        return Ok(None);
    };
    let radius = curvature.recip();
    let center = add(coordinates(&at), scale(toward, radius));
    for index in 0..=INTERVALS {
        let parameter = start + (end - start) * index as f64 / INTERVALS as f64;
        let from_center = sub(value(&curve, parameter)?, center);
        let error = (norm(from_center) - radius).hypot(dot(from_center, axis));
        if error > CONFUSION_TOL {
            return Ok(None);
        }
    }
    Ok(Some((center, axis, radius)))
}

/// The place at the parts `uv` (0 to 1) of the two parameter ranges of a face.
pub(crate) fn face_place(face: &Shape, uv: [f64; 2]) -> Result<Vec3, String> {
    let (surface, [u0, u1, v0, v1]) = surface_and_range(face)?;
    let (u, v) = (u0 + (u1 - u0) * uv[0], v0 + (v1 - v0) * uv[1]);
    surface.value(u, v).map(|p| coordinates(&p)).map_err(text)
}

/// The parts (0 to 1) of the two parameter ranges of a face that are nearest to `at`.
pub(crate) fn face_uv_near(face: &Shape, at: Vec3) -> Result<[f64; 2], String> {
    let (_, [u0, u1, v0, v1]) = surface_and_range(face)?;
    let (u, v) = super::face_curves::parameters_on_face(face, at)?;
    let part = |value: f64, [low, high]: [f64; 2]| ((value - low) / (high - low)).clamp(0.0, 1.0);
    Ok([part(u, [u0, u1]), part(v, [v0, v1])])
}

/// The nearest place of an edge or inside the borders of a face.
pub(crate) fn nearest_place(shape: &Shape, at: Vec3) -> Result<Vec3, String> {
    if topods::edge(shape).is_ok() {
        return nearest_on_edge(shape, at).map(|foot| foot.place);
    }
    places_near(shape, at).map(|(nearest, _)| nearest)
}

/// Whether `foot`, the place of `face` that is nearest to `at`, is on a border. A nearest place inside
/// the borders is square to `at`.
pub(crate) fn is_beyond_border(face: &Shape, at: Vec3, foot: Vec3) -> Result<bool, String> {
    let normal = face_normal_near(face, foot)?;
    Ok(normal.is_some_and(|normal| norm(cross(sub(at, foot), normal)) > PICK_HIT_TOL_CM))
}

/// The unit normal of the surface of a face at its place nearest to `at`; `None` where the surface
/// has no tangent plane, such as at the top of a cone.
pub(crate) fn face_normal_near(face: &Shape, at: Vec3) -> Result<Option<Vec3>, String> {
    let (u, v) = super::face_curves::parameters_on_face(face, at)?;
    let (surface, _) = surface_and_range(face)?;
    let (_, along_u, along_v) = super::evaluate_helpers::eval_d1(&surface, u, v)?;
    Ok(normalize(cross(along_u, along_v), SINGULARITY_TOL))
}

fn places_near(shape: &Shape, at: Vec3) -> Result<(Vec3, bool), String> {
    let nearest = nearest_places(&make_vertex_shape(at)?, shape)?;
    let (_, places) = nearest.ok_or("closest point: expected one place on the geometry")?;
    nearest_of(at, &places)
}

/// The nearest place of an edge or inside the borders of a face, and whether a different place is as
/// near.
pub(crate) fn nearest_on(shape: &Shape, at: Vec3) -> Result<(Vec3, bool), String> {
    let (_, is_tie) = places_near(shape, at)?;
    let nearest = nearest_place(shape, at)?;
    // On the axis of a circle all its places are as near, and the kernel can give only one.
    Ok((nearest, is_tie || is_on_axis(shape, at)?))
}

fn is_on_axis(shape: &Shape, at: Vec3) -> Result<bool, String> {
    if topods::edge(shape).is_err() {
        return Ok(false);
    }
    let circle = edge_circle(shape)?;
    Ok(circle.is_some_and(|(center, axis, _)| {
        let offset = sub(at, center);
        norm(sub(offset, scale(axis, dot(offset, axis)))) <= CONFUSION_TOL
    }))
}

fn nearest_of(at: Vec3, places: &[Vec3]) -> Result<(Vec3, bool), String> {
    let nearest = places
        .iter()
        .min_by(|a, b| dist(**a, at).total_cmp(&dist(**b, at)));
    let nearest = *nearest.ok_or("closest point: expected one place on the geometry")?;
    let least = dist(nearest, at);
    let is_other = |place: &&Vec3| {
        dist(**place, at) - least <= CONFUSION_TOL && dist(**place, nearest) > PICK_HIT_TOL_CM
    };
    Ok((nearest, places.iter().any(|place| is_other(&place))))
}

pub(super) fn surface_and_range(face: &Shape) -> Result<(BRepAdaptorSurface, [f64; 4]), String> {
    let face = topods::face(face).map_err(text)?;
    let surface = BRepAdaptorSurface::with_face(&face, true).map_err(text)?;
    let range = clamped_surface_bounds(&surface)?;
    let is_flat = |low: f64, high: f64| high - low <= SINGULARITY_TOL;
    if is_flat(range[0], range[1]) || is_flat(range[2], range[3]) {
        return Err(format!(
            "face with the ranges {range:?}: expected two ranges with a size"
        ));
    }
    Ok((surface, range))
}

fn value(curve: &BRepAdaptorCurve, parameter: f64) -> Result<Vec3, String> {
    curve
        .value(parameter)
        .map(|p| coordinates(&p))
        .map_err(text)
}

fn coordinates(point: &Point3) -> Vec3 {
    [point.x(), point.y(), point.z()]
}

pub(super) fn text(cause: impl std::fmt::Display) -> String {
    cause.to_string()
}
