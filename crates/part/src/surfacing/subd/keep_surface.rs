// SPDX-License-Identifier: GPL-2.0-only
//! The vertices of a cage with more faces that keep the surface at its place (#4405).
//!
//! The surface goes through the same point as before at each vertex. Between the vertices it can be
//! at a small distance, because the vertices of this type of surface have equal intervals.
use super::{
    SubdCage, SubdError, catmull_clark_subdivide,
    patch_points::{BezierNet, PatchPoints},
    split::NewVertices,
};
use crate::{tolerances::GEOMETRIC_COINCIDENCE_TOL, vec3};

type Point = [f64; 3];

/// The share of an error that one step corrects. A regular surface passes on from 1/9 to all of
/// the movement of its vertices, and this value makes the slowest of these the fastest.
const STEP: f64 = 1.8;
/// More than the 90 steps that correct an error of 100 cm on a regular surface.
const MOST_STEPS: usize = 400;

impl SubdCage {
    /// Move the vertices such that the surface goes through the points that the surface of
    /// `before` has there. The old vertices have the same numbers in both cages.
    pub(super) fn move_to_surface_of(
        &mut self,
        before: &SubdCage,
        new: &NewVertices,
    ) -> Result<(), SubdError> {
        self.move_surface_to(&surface_points(before, new, self.vertices.len())?)
    }

    /// Move the vertices such that the surface goes through one target for each vertex.
    pub(super) fn move_surface_to(&mut self, targets: &[Point]) -> Result<(), SubdError> {
        let mut largest = f64::INFINITY;
        for _ in 0..MOST_STEPS {
            let errors = self.surface_errors(targets)?;
            largest = largest_of(&errors);
            if largest <= GEOMETRIC_COINCIDENCE_TOL {
                return Ok(());
            }
            let vertices = self.vertices.iter_mut().zip(errors);
            vertices.for_each(|(at, error)| *at = vec3::add(*at, vec3::scale(error, STEP)));
        }
        Err(SubdError::InvalidCage(format!(
            "the surface moves by {largest} cm, expected {GEOMETRIC_COINCIDENCE_TOL} cm or less"
        )))
    }

    /// From the surface at each vertex to its target.
    fn surface_errors(&self, targets: &[Point]) -> Result<Vec<Point>, SubdError> {
        let now = corners(&catmull_clark_subdivide(self, 1)?, targets.len())?;
        let errors = targets.iter().zip(now).map(|(to, at)| vec3::sub(*to, at));
        Ok(errors.collect())
    }
}

fn largest_of(errors: &[Point]) -> f64 {
    errors.iter().map(|by| vec3::norm(*by)).fold(0.0, f64::max)
}

/// The points of the surface at the first `count` vertices. One level keeps their numbers.
fn corners(fine: &SubdCage, count: usize) -> Result<Vec<Point>, SubdError> {
    let points = PatchPoints::new(fine)?;
    Ok((0..count).map(|vertex| points.corner(vertex)).collect())
}

/// The points at the old vertices and then at the new ones, `count` in total.
fn surface_points(
    before: &SubdCage,
    new: &NewVertices,
    count: usize,
) -> Result<Vec<Point>, SubdError> {
    let fine = catmull_clark_subdivide(before, 1)?;
    let points = PatchPoints::new(&fine)?;
    let old = (0..before.vertices.len()).map(|vertex| points.corner(vertex));
    let mut targets: Vec<Point> = old.collect();
    let nets: Vec<BezierNet> = points.nets().collect();
    let starts = first_parts(before);
    targets.resize(count, [0.0; 3]);
    for (vertex, place) in new {
        let (part, at) = part_of_face(place.at);
        targets[*vertex] = point_of(&nets[starts[place.face] + part], at);
    }
    Ok(targets)
}

/// The first face of the next level in each face. Each corner of a face makes one.
fn first_parts(cage: &SubdCage) -> Vec<usize> {
    let starts = cage.faces.iter().scan(0, |next, face| {
        *next += face.len();
        Some(*next - face.len())
    });
    starts.collect()
}

/// The part of a face with four corners that has the place, and the place in that part. A part
/// starts at its corner of the face and goes along the direction of the face.
fn part_of_face([u, v]: [f64; 2]) -> (usize, [f64; 2]) {
    let (low, high) = (|x: f64| 2.0 * x, |x: f64| 2.0 * (1.0 - x));
    match (u < 0.5, v < 0.5) {
        (true, true) => (0, [low(u), low(v)]),
        (false, true) => (1, [low(v), high(u)]),
        (false, false) => (2, [high(u), high(v)]),
        (true, false) => (3, [high(v), low(u)]),
    }
}

fn point_of(net: &BezierNet, [u, v]: [f64; 2]) -> Point {
    let (across, along) = (cubic_shares(u), cubic_shares(v));
    let row = |row: &[Point; 4]| weighted(row, along);
    weighted(&net.each_ref().map(row), across)
}

fn weighted(points: &[Point; 4], shares: [f64; 4]) -> Point {
    let terms = points.iter().zip(shares);
    terms.fold([0.0; 3], |sum, (point, share)| {
        vec3::add(sum, vec3::scale(*point, share))
    })
}

/// The shares of the four control points of a cubic curve at `t` from 0 to 1.
pub(super) fn cubic_shares(t: f64) -> [f64; 4] {
    let s = 1.0 - t;
    [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t]
}

#[cfg(test)]
#[path = "keep_surface_tests.rs"]
mod tests;
