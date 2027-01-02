// SPDX-License-Identifier: GPL-2.0-only
//! The size of the smooth surface of the round primitives (#4405).
use super::*;
use crate::{tolerances::GEOMETRIC_COINCIDENCE_TOL as NEAR, vec3};

/// The points of the surface at the vertices, and at the middle of each edge and face.
fn surface_points(cage: &SubdCage) -> Vec<[f64; 3]> {
    let fine = catmull_clark_subdivide(cage, 1).unwrap();
    let points = PatchPoints::new(&fine).unwrap();
    (0..fine.vertices.len())
        .map(|vertex| points.corner(vertex))
        .collect()
}

fn largest(values: impl Iterator<Item = f64>) -> f64 {
    values.fold(f64::NEG_INFINITY, f64::max)
}

#[test]
fn the_surface_of_a_cylinder_has_its_radius_and_its_height() {
    for faces in [[3, 1], [4, 2], [8, 1], [12, 5]] {
        for has_caps in [true, false] {
            let cage = subd_cylinder_cage(5.0, [1.0, 9.0], faces, has_caps).unwrap();
            let points = surface_points(&cage);
            let radius = largest(points.iter().map(|at| at[0].hypot(at[1])));
            let top = largest(points.iter().map(|at| at[2]));
            let bottom = -largest(points.iter().map(|at| -at[2]));
            let found = [radius, bottom, top];
            let is_near = |(a, b): (f64, f64)| (a - b).abs() <= NEAR;
            let same = found.into_iter().zip([5.0, 1.0, 9.0]).all(is_near);
            assert!(same, "{faces:?} {has_caps}: {found:?}");
        }
    }
}

#[test]
fn a_cap_closes_the_cylinder_and_the_ends_keep_their_numbers() {
    let open = subd_cylinder_cage(5.0, [0.0, 4.0], [6, 1], false).unwrap();
    let closed = subd_cylinder_cage(5.0, [0.0, 4.0], [6, 3], true).unwrap();
    assert_eq!((open.vertices.len(), open.faces.len()), (12, 6));
    assert_eq!((closed.vertices.len(), closed.faces.len()), (24, 20));
    let level = |cage: &SubdCage, vertex: usize| (cage.vertices[vertex][2] / 4.0).round();
    for vertex in 0..12 {
        assert_eq!(level(&open, vertex), level(&closed, vertex), "{vertex}");
    }
    let border = crate::surfacing::subd::borders::border_edges(closed.faces.iter());
    assert!(border.is_empty(), "{border:?}");
}

#[test]
fn the_surface_of_a_sphere_goes_through_the_sphere_at_each_vertex() {
    for faces in [1, 2, 3, 5] {
        let cage = subd_round_sphere_cage(5.0, faces).unwrap();
        let points = &surface_points(&cage)[..cage.vertices.len()];
        for at in points {
            assert!((vec3::norm(*at) - 5.0).abs() <= NEAR, "{faces}: {at:?}");
        }
    }
}

#[test]
fn the_surface_of_a_torus_goes_through_the_torus_at_each_vertex() {
    for faces in [[3, 3], [6, 4], [8, 8]] {
        let cage = subd_round_torus_cage([5.0, 1.2], faces).unwrap();
        for [x, y, z] in &surface_points(&cage)[..cage.vertices.len()] {
            let tube = (x.hypot(*y) - 5.0).hypot(*z);
            assert!((tube - 1.2).abs() <= NEAR, "{faces:?}: {tube}");
        }
    }
}
