// SPDX-License-Identifier: GPL-2.0-only
//! The isoparametric curves of a spline face (#4405).
//!
//! A fraction of the parameter range is the same place on the face and on the patch of its feature
//! only when the face has the spline itself, thus a cylinder or a plane has no such curves here.

use super::face_curves::{surface_of, value};
use crate::{surfacing::iso_curve::IsoCurve, vec3};
use martensite_tkbrep::topods::Shape;
use martensite_tkernel::standard::Handle;
use martensite_tkg3d::geom::{GeomBSplineSurface, GeomSurface};

type Vec3 = [f64; 3];

/// Lines in the drawing of a curve.
const DRAWN_LINES: usize = 64;

/// The constant parameter (true for V) and its fraction, for the curve that is nearest to the
/// place `at`, which has the parameters `uv`. `None` for a face that has no spline.
///
/// # Example
/// `let curve = nearest_iso(&face, hit.uv, hit.point)?;`
pub(crate) fn nearest_iso(
    face: &Shape,
    uv: [f64; 2],
    at: Vec3,
) -> Result<Option<(bool, f64)>, String> {
    let surface = surface_of(face)?;
    if !is_spline(&surface) {
        return Ok(None);
    }
    let (u0, u1, v0, v1) = surface.bounds();
    let steps = [(uv[0] - u0) / (u1 - u0), (uv[1] - v0) / (v1 - v0)].map(IsoCurve::nearest_step);
    let on_u = value(&surface, u0 + steps[0] * (u1 - u0), uv[1])?;
    let on_v = value(&surface, uv[0], v0 + steps[1] * (v1 - v0))?;
    let is_v = vec3::dist(on_v, at) < vec3::dist(on_u, at);
    Ok(Some((is_v, steps[usize::from(is_v)])))
}

/// Points along a curve of a face, for its drawing.
///
/// # Example
/// `let path = iso_path(&face, false, 0.5)?;`
pub(crate) fn iso_path(face: &Shape, constant_v: bool, at: f64) -> Result<Vec<Vec3>, String> {
    let surface = surface_of(face)?;
    let (u0, u1, v0, v1) = surface.bounds();
    let place = |step: usize| {
        let along = step as f64 / DRAWN_LINES as f64;
        let [s, t] = if constant_v { [along, at] } else { [at, along] };
        value(&surface, u0 + s * (u1 - u0), v0 + t * (v1 - v0))
    };
    (0..=DRAWN_LINES).map(place).collect()
}

fn is_spline(surface: &Handle<dyn GeomSurface>) -> bool {
    let spline = surface.downcast::<GeomBSplineSurface>();
    spline.get().is_some()
}
