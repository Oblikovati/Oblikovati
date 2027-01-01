// SPDX-License-Identifier: GPL-2.0-only
//! Cages whose smooth surface has the size of a round primitive (#4405).
//!
//! The smooth surface is inside of the points of a closed cage. Thus the cage of a cylinder of
//! 50 mm is larger than 50 mm, and its surface has this radius.
use super::{
    SubdCage, SubdError, catmull_clark_subdivide, patch_points::PatchPoints, subd_sphere_cage,
    subd_torus_cage,
};
use std::f64::consts::TAU;

/// The cage of a cylinder along z with `[around, along]` faces. A cap has one face.
///
/// The two ends have the first numbers of vertices, and the rings between them follow. Thus the
/// number of faces along the cylinder does not change the numbers of its ends.
///
/// Example: `let can = subd_cylinder_cage(5.0, [0.0, 5.0], [8, 1], true)?;`
pub(crate) fn subd_cylinder_cage(
    radius: f64,
    ends: [f64; 2],
    [around, along]: [usize; 2],
    has_caps: bool,
) -> Result<SubdCage, SubdError> {
    let height = |row: usize| ends[0] + (ends[1] - ends[0]) * row as f64 / along as f64;
    let rows = [0, along].into_iter().chain(1..along);
    let vertices = rows.flat_map(|row| ring([radius, height(row)], around));
    let mut faces = side_faces([around, along]);
    if has_caps {
        faces.push((0..around).rev().collect());
        faces.push((around..2 * around).collect());
    }
    let mut cage = SubdCage::new(vertices.collect(), faces)?;
    cage.fit_to_cylinder(radius, ends)?;
    Ok(cage)
}

/// The faces around the cylinder, from its low end to its high end.
fn side_faces([around, along]: [usize; 2]) -> Vec<Vec<usize>> {
    let rows = (0..along).flat_map(|row| (0..around).map(move |at| (row, at)));
    let face = |(row, at)| {
        let [low, high] = [row, row + 1].map(|row| ring_start(row, along) * around);
        let next = (at + 1) % around;
        vec![low + at, low + next, high + next, high + at]
    };
    rows.map(face).collect()
}

/// The place of a ring in the order of the vertices.
const fn ring_start(row: usize, along: usize) -> usize {
    match row {
        0 => 0,
        _ if row == along => 1,
        _ => row + 1,
    }
}

fn ring([radius, z]: [f64; 2], around: usize) -> impl Iterator<Item = [f64; 3]> {
    (0..around).map(move |at| {
        let angle = TAU * at as f64 / around as f64;
        [radius * angle.cos(), radius * angle.sin(), z]
    })
}

/// The cage of a sphere. The surface goes through the sphere at each vertex.
///
/// Example: `let ball = subd_round_sphere_cage(5.0, 2)?;`
pub(crate) fn subd_round_sphere_cage(radius: f64, faces: usize) -> Result<SubdCage, SubdError> {
    let mut cage = subd_sphere_cage(radius, faces)?;
    let on_sphere = cage.vertices.clone();
    cage.move_surface_to(&on_sphere)?;
    Ok(cage)
}

/// The cage of a torus with the radii `[major, minor]` and `[around, across]` faces. The surface
/// goes through the torus at each vertex.
///
/// Example: `let ring = subd_round_torus_cage([5.0, 1.2], [8, 4])?;`
pub(crate) fn subd_round_torus_cage(
    [major, minor]: [f64; 2],
    [around, across]: [usize; 2],
) -> Result<SubdCage, SubdError> {
    let mut cage = subd_torus_cage(major, minor, around, across)?;
    let [wide, tube] = [around, across].map(ring_share);
    for vertex in &mut cage.vertices {
        let distance = vertex[0].hypot(vertex[1]);
        let larger = (major + (distance - major) / tube) / wide / distance;
        *vertex = [vertex[0] * larger, vertex[1] * larger, vertex[2] / tube];
    }
    Ok(cage)
}

/// The radius of the smooth curve of a ring of points at the points, for a ring with the radius 1.
/// The curve is at (1, 4, 1) / 6 of three neighbors.
fn ring_share(count: usize) -> f64 {
    (2.0 + (TAU / count as f64).cos()) / 3.0
}

impl SubdCage {
    /// Scale a cage around z such that its surface has the radius and goes from end to end.
    fn fit_to_cylinder(&mut self, radius: f64, ends: [f64; 2]) -> Result<(), SubdError> {
        let fine = catmull_clark_subdivide(self, 1)?;
        let points = PatchPoints::new(&fine)?;
        let places = (0..fine.vertices.len()).map(|vertex| points.corner(vertex));
        let (mut widest, mut highest) = (0.0_f64, 0.0_f64);
        let middle = 0.5 * (ends[0] + ends[1]);
        for [x, y, z] in places {
            widest = widest.max(x.hypot(y));
            highest = highest.max((z - middle).abs());
        }
        let (wide, high) = (radius / widest, 0.5 * (ends[1] - ends[0]).abs() / highest);
        for vertex in &mut self.vertices {
            let [x, y, z] = *vertex;
            *vertex = [wide * x, wide * y, middle + high * (z - middle)];
        }
        Ok(())
    }
}

#[cfg(test)]
#[path = "round_primitives_tests.rs"]
mod tests;
