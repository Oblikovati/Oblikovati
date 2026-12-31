// SPDX-License-Identifier: GPL-2.0-only
//! The size that a surface fillet keeps along its length: the radius, or a distance that the ball
//! must give, for example the contact width (#4405).

use super::fillet_ball::{BallProblem, solve_ball_station};
use super::fillet_solver::{FilletStation, eval_signed_normal};
use super::surface_fillet::{SurfaceFilletMode, SurfaceFilletSpec};
use crate::tolerances::{FINE_NUMERIC_TOL, SINGULARITY_TOL};
use crate::{surfacing::primary_surfaces::NurbsSurfacePatch, vec3};
use serde::{Deserialize, Serialize};

const SIZE_STEPS: usize = 24;
const INTERSECTION_STEPS: usize = 24;

/// What the size value of a fillet measures.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum FilletSize {
    /// The radius of the ball.
    #[default]
    Radius,
    /// The distance between the two contact points.
    ChordalDistance,
    /// The distance from a contact point to the place where the two section tangents meet.
    TangentLength,
    /// The distance from the contact lines to the intersection of the two surfaces. The two
    /// distances can differ on curved surfaces; their mean value is then the width.
    ContactWidth,
}

impl SurfaceFilletSpec {
    /// The size that the fillet keeps. The chordal section is a circular section with a chord.
    pub(crate) fn kept_size(&self) -> FilletSize {
        match self.mode {
            SurfaceFilletMode::Chordal => FilletSize::ChordalDistance,
            _ => self.size,
        }
    }

    /// The radius for the first attempt: the correct one where the surfaces make a right angle.
    pub(crate) fn initial_radius(&self) -> f64 {
        let size = self.effective_radius_at(0.5);
        match self.kept_size() {
            FilletSize::ChordalDistance => size / std::f64::consts::SQRT_2,
            _ => size,
        }
    }

    /// The size of a station in cm. A station without a result gives a number that is not finite.
    fn size_of(&self, station: &FilletStation) -> f64 {
        match self.kept_size() {
            FilletSize::Radius => station.radius,
            FilletSize::ChordalDistance => vec3::dist(station.pa, station.pb),
            FilletSize::TangentLength => vec3::dist(station.pa, station.apex()),
            FilletSize::ContactWidth => {
                let edge = true_intersection((&self.surface_a, &self.surface_b), station);
                let width =
                    |edge| 0.5 * (vec3::dist(station.pa, edge) + vec3::dist(station.pb, edge));
                edge.map_or(f64::NAN, width)
            }
        }
    }

    fn no_size(&self, target: f64) -> String {
        let size = self.kept_size();
        format!("surface fillet: no ball gives a {size:?} of {target} cm")
    }

    /// Find the ball that gives the size `target`: the size grows with the radius, and between two
    /// planes it is proportional to the radius.
    pub(super) fn solve_sized_station<'a>(
        &self,
        make: impl Fn(f64) -> BallProblem<'a>,
        target: f64,
        mut radius: f64,
        mut x: [f64; 3],
    ) -> Result<([f64; 3], FilletStation), String> {
        for _ in 0..SIZE_STEPS {
            let (next, station) = solve_ball_station(&make(radius), x)?;
            let size = self.size_of(&station);
            if (size - target).abs() < FINE_NUMERIC_TOL {
                return Ok((next, station));
            }
            if !size.is_finite() || size <= SINGULARITY_TOL {
                break;
            }
            (x, radius) = (next, radius * target / size);
        }
        Err(self.no_size(target))
    }
}

/// The intersection of the two surfaces in the plane of the section. Each step intersects the
/// tangent planes at the nearest places of the two surfaces.
fn true_intersection(
    (first, second): (&NurbsSurfacePatch, &NurbsSurfacePatch),
    station: &FilletStation,
) -> Option<[f64; 3]> {
    let section = section_plane(station)?;
    let mut at = station.apex();
    for _ in 0..INTERSECTION_STEPS {
        let (on_first, on_second) = (tangent_plane(first, at)?, tangent_plane(second, at)?);
        let next = common_point([on_first, on_second, section])?;
        let step = vec3::dist(next, at);
        at = next;
        if step < FINE_NUMERIC_TOL {
            return Some(at);
        }
    }
    None
}

/// A point of a plane, and its normal.
type Plane = ([f64; 3], [f64; 3]);

fn section_plane(station: &FilletStation) -> Option<Plane> {
    let [to_a, to_b] = [station.pa, station.pb].map(|at| vec3::sub(at, station.center));
    let normal = vec3::normalize(vec3::cross(to_a, to_b), SINGULARITY_TOL)?;
    Some((station.center, normal))
}

fn tangent_plane(surface: &NurbsSurfacePatch, near: [f64; 3]) -> Option<Plane> {
    let ([u, v], at, _) = surface.closest_point_uv(near);
    Some((at, eval_signed_normal(surface, u, v, 1.0)?))
}

fn common_point([a, b, c]: [Plane; 3]) -> Option<[f64; 3]> {
    let parts = [(a, b.1, c.1), (b, c.1, a.1), (c, a.1, b.1)];
    let volume = vec3::dot(a.1, vec3::cross(b.1, c.1));
    if volume.abs() < SINGULARITY_TOL {
        return None;
    }
    let sum = parts
        .iter()
        .fold([0.0; 3], |sum, ((at, normal), left, right)| {
            let offset = vec3::dot(*at, *normal);
            vec3::add(sum, vec3::scale(vec3::cross(*left, *right), offset))
        });
    Some(vec3::scale(sum, 1.0 / volume))
}
