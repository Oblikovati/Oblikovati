// SPDX-License-Identifier: GPL-2.0-only
//! Offset a curve that lies on a surface, by a distance along the surface (#4405).
//!
//! From each place of the curve, a straight walk on the surface (a geodesic) goes away at a right
//! angle to the curve. The end of the walk is a place of the offset.
use super::cos::closest_point_on_patch;
use crate::{
    surfacing::{
        curve_tools::fit_through, curves::NurbsCurve3D, primary_surfaces::NurbsSurfacePatch,
    },
    tolerances::SINGULARITY_TOL,
    vec3,
};
use std::cell::Cell;

/// Steps of one walk. The error of its length falls with the square of this number.
const STEPS: usize = 32;
/// The largest distance in cm of the source from the surface.
const ON_SURFACE_TOL: f64 = 1e-3; // tol:sew
/// A step that the surface shortens by more than this part of its length went over a side.
const SIDE_RATIO: f64 = 1e-2; // tol:approx

/// The curve on `patch` at `distance` cm from `curve`, measured along the surface. A positive
/// distance is to the left of the curve, seen against the normal of the surface.
///
/// # Example
/// ```ignore
/// let beside = offset_curve_on_surface(&on_surface, &patch, 0.5)?;
/// ```
pub fn offset_curve_on_surface(
    curve: &NurbsCurve3D,
    patch: &NurbsSurfacePatch,
    distance: f64,
) -> Result<NurbsCurve3D, String> {
    if !distance.is_finite() {
        return Err(format!(
            "offset distance {distance}: expected a finite length"
        ));
    }
    let (start, end) = curve.domain();
    let seed = Cell::new(None);
    fit_through(|r| {
        let t = start + r * (end - start);
        let walk = SurfaceWalk::beside(patch, curve, t, seed.get())?;
        seed.set(Some(walk.uv));
        walk.end_after(distance)
    })
}

struct SurfaceWalk<'a> {
    patch: &'a NurbsSurfacePatch,
    uv: [f64; 2],
    point: [f64; 3],
    direction: [f64; 3],
}

impl<'a> SurfaceWalk<'a> {
    fn beside(
        patch: &'a NurbsSurfacePatch,
        curve: &NurbsCurve3D,
        t: f64,
        seed: Option<[f64; 2]>,
    ) -> Result<Self, String> {
        let at = curve.eval(t);
        let uv = closest_point_on_patch(patch, at, seed);
        let (point, normal) = place(patch, uv)?;
        check_on_surface(vec3::dist(at, point))?;
        let along = curve.unit_tangent(t);
        let side = along.and_then(|along| unit(vec3::cross(normal, along)));
        let direction = side.ok_or_else(|| format!("curve has no direction at parameter {t}"))?;
        Ok(Self {
            patch,
            uv,
            point,
            direction,
        })
    }

    /// The end of the walk; a negative distance goes to the other side.
    fn end_after(mut self, distance: f64) -> Result<[f64; 3], String> {
        if distance < 0.0 {
            self.direction = vec3::scale(self.direction, -1.0);
        }
        for _ in 0..STEPS {
            self.step(distance.abs() / STEPS as f64)?;
        }
        Ok(self.point)
    }

    /// Go straight on for `length`. The new direction is the old one, reflected about the chord:
    /// this is exact on a circle, thus the walk does not drift to one side.
    fn step(&mut self, length: f64) -> Result<(), String> {
        let ahead = vec3::add(self.point, vec3::scale(self.direction, length));
        let uv = closest_point_on_patch(self.patch, ahead, Some(self.uv));
        let (point, normal) = place(self.patch, uv)?;
        let missed = without(vec3::sub(ahead, point), normal);
        if vec3::norm(missed) > SIDE_RATIO * length {
            return Err(format!(
                "offset leaves the surface near {point:?} cm: expected a smaller distance"
            ));
        }
        if let Some(chord) = unit(vec3::sub(point, self.point)) {
            let twice = 2.0 * vec3::dot(self.direction, chord);
            let turned = vec3::sub(vec3::scale(chord, twice), self.direction);
            self.direction = unit(without(turned, normal)).unwrap_or(self.direction);
        }
        (self.uv, self.point) = (uv, point);
        Ok(())
    }
}

fn check_on_surface(gap: f64) -> Result<(), String> {
    match gap > ON_SURFACE_TOL {
        true => Err(format!(
            "curve is {gap:.3e} cm from the surface: expected a curve on it"
        )),
        false => Ok(()),
    }
}

fn place(patch: &NurbsSurfacePatch, [u, v]: [f64; 2]) -> Result<([f64; 3], [f64; 3]), String> {
    let (point, su, sv) = patch.eval_with_partials(u, v);
    let normal = unit(vec3::cross(su, sv));
    let normal = normal.ok_or_else(|| format!("surface has no normal at {point:?} cm"))?;
    Ok((point, normal))
}

fn unit(vector: [f64; 3]) -> Option<[f64; 3]> {
    vec3::normalize(vector, SINGULARITY_TOL)
}

/// `vector` without its part along the unit vector `normal`.
fn without(vector: [f64; 3], normal: [f64; 3]) -> [f64; 3] {
    vec3::sub(vector, vec3::scale(normal, vec3::dot(vector, normal)))
}
