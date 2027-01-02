// SPDX-License-Identifier: GPL-2.0-only
//! The parameters of a face inside its borders, and the parts of a path that are there (#4405).

use super::{
    curvature_range::CurvatureType,
    differential_helpers::eval_face_curvature_at,
    locator_geometry::{surface_and_range, text},
};
use crate::{
    tolerances::{CONFUSION_TOL, SINGULARITY_TOL},
    vec3::{cross, normalize},
};
use martensite_tkbrep::{
    brep_adaptor::BRepAdaptorSurface,
    topods::{self, Shape},
};
use martensite_tkernel::ncollection::Array1;
use martensite_tkg3d::{adaptor3d::Adaptor3dSurface, top_abs::State};
use martensite_tkmath::{geom_abs::Shape as Continuity, gp::Point2};
use martensite_tktopalgo::brep_top_adaptor::BRepTopAdaptorFClass2d;

type Vec3 = [f64; 3];
type Uv = [f64; 2];

/// How many times the search for a border halves the step of a path. The end is then nearer to the
/// border than one part in a million of the step.
const HALVES: usize = 20;

/// The surface of a face, the range of its parameters, and its borders.
pub(crate) struct FaceRegion {
    pub(super) surface: BRepAdaptorSurface,
    /// The first and the last `u`, and then the ones of `v`.
    range: [f64; 4],
    borders: BRepTopAdaptorFClass2d,
}

impl FaceRegion {
    /// # Example
    /// `let region = FaceRegion::new(&face)?;`
    pub(crate) fn new(face: &Shape) -> Result<Self, String> {
        let (surface, range) = surface_and_range(face)?;
        let face = topods::face(face).map_err(text)?;
        let borders = BRepTopAdaptorFClass2d::new(&face, CONFUSION_TOL).map_err(text)?;
        Ok(Self {
            surface,
            range,
            borders,
        })
    }

    /// The parameters at the parts (0 to 1) of the two ranges.
    pub(crate) fn at_parts(&self, [s, t]: Uv) -> Uv {
        let [u0, u1, v0, v1] = self.range;
        [u0 + s * (u1 - u0), v0 + t * (v1 - v0)]
    }

    pub(crate) fn place(&self, [u, v]: Uv) -> Result<Vec3, String> {
        let at = self.surface.value(u, v).map_err(text)?;
        Ok([at.x(), at.y(), at.z()])
    }

    /// Whether the place is inside the borders or on one of them.
    pub(crate) fn contains(&self, [u, v]: Uv) -> Result<bool, String> {
        let state = self.borders.perform(Point2::new(u, v), true);
        Ok(state.map_err(text)? != State::Out)
    }

    /// The parts of `path` inside the borders, as places.
    ///
    /// # Example
    /// `let drawn = region.inside(&[[0.0, 0.5], [1.0, 0.5]])?;`
    pub(crate) fn inside(&self, path: &[Uv]) -> Result<Vec<Vec<Vec3>>, String> {
        let mut parts: Vec<Vec<Uv>> = vec![Vec::new()];
        for (at, is_inside) in self.with_borders(path)? {
            match parts.last_mut().filter(|_| is_inside) {
                Some(part) => part.push(at),
                None => parts.push(Vec::new()),
            }
        }
        let parts = parts.iter().filter(|part| part.len() > 1);
        parts.map(|part| self.places(part)).collect()
    }

    /// Each place of `path` with whether it is inside, and one more place at each border.
    fn with_borders(&self, path: &[Uv]) -> Result<Vec<(Uv, bool)>, String> {
        let mut found: Vec<(Uv, bool)> = Vec::new();
        for &at in path {
            let is_inside = self.contains(at)?;
            let last = found.last().copied();
            if let Some((before, _)) = last.filter(|(_, was_inside)| *was_inside != is_inside) {
                let ends = if is_inside {
                    [at, before]
                } else {
                    [before, at]
                };
                found.push((self.border_between(ends)?, true));
            }
            found.push((at, is_inside));
        }
        Ok(found)
    }

    /// The unit normal of the surface on its first side, as the parameters give it. A place without a
    /// tangent plane has none.
    pub(crate) fn normal(&self, [u, v]: Uv) -> Result<Option<Vec3>, String> {
        let at = self.surface.d1(u, v).map_err(text)?;
        let [along_u, along_v] = [at.d1u, at.d1v].map(|it| [it.x(), it.y(), it.z()]);
        Ok(normalize(cross(along_u, along_v), SINGULARITY_TOL))
    }

    /// The curvature of the `kind` toward the normal (1/cm, or 1/cm² for the Gaussian one). The normal
    /// of a reversed face is on the other side.
    pub(crate) fn curvature(
        &self,
        uv: Uv,
        kind: CurvatureType,
        is_reversed: bool,
    ) -> Result<Option<f64>, String> {
        if self.normal(uv)?.is_none() {
            return Ok(None);
        }
        let (_, _, sample) = eval_face_curvature_at(&self.surface, is_reversed, uv[0], uv[1])?;
        Ok(Some(kind.of(&sample)))
    }

    fn places(&self, path: &[Uv]) -> Result<Vec<Vec3>, String> {
        path.iter().map(|at| self.place(*at)).collect()
    }

    /// The last place inside the borders on the way from `inside` to `outside`.
    fn border_between(&self, [mut inside, mut outside]: [Uv; 2]) -> Result<Uv, String> {
        for _ in 0..HALVES {
            let middle = [0, 1].map(|axis| 0.5 * (inside[axis] + outside[axis]));
            if self.contains(middle)? {
                inside = middle;
            } else {
                outside = middle;
            }
        }
        Ok(inside)
    }

    /// The parameters along `u` and along `v` where a span starts, and the last one.
    pub(crate) fn knots(&self) -> Result<[Vec<f64>; 2], String> {
        let surface = &self.surface;
        let counts = [
            surface.nb_u_intervals(Continuity::CN).map_err(text)?,
            surface.nb_v_intervals(Continuity::CN).map_err(text)?,
        ];
        let [mut u, mut v] = [knot_list(counts[0])?, knot_list(counts[1])?];
        surface.u_intervals(&mut u, Continuity::CN).map_err(text)?;
        surface.v_intervals(&mut v, Continuity::CN).map_err(text)?;
        let [u0, u1, v0, v1] = self.range;
        Ok([clamped(u.iter(), [u0, u1]), clamped(v.iter(), [v0, v1])])
    }
}

fn knot_list(spans: i32) -> Result<Array1<'static, f64>, String> {
    Array1::with_bounds(1, spans + 1).map_err(text)
}

/// A plane has ranges without an end, and the face has the ends.
fn clamped<'a>(knots: impl Iterator<Item = &'a f64>, [low, high]: [f64; 2]) -> Vec<f64> {
    knots.map(|knot| knot.clamp(low, high)).collect()
}

#[cfg(test)]
#[path = "face_region_tests.rs"]
mod tests;
