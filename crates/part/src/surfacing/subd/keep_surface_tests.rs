// SPDX-License-Identifier: GPL-2.0-only
//! The surface of a cage with more faces (#4405).
use super::*;
use crate::surfacing::subd::split::FacePlace;

fn grid() -> SubdCage {
    let mut cage = SubdCage::plane_grid(4, 4, 4.0, 4.0).unwrap();
    for at in &mut cage.vertices {
        at[2] = 0.3 * at[0] * at[0] - 0.2 * at[1];
    }
    cage
}

/// Inside the grid the surface is a bicubic B-spline, thus x and y are linear in a face.
#[test]
fn a_place_in_a_face_is_a_point_of_the_surface() {
    let cage = grid();
    // Face 5 goes from (-1, -1) to (0, 0).
    for at in [[0.2, 0.3], [0.8, 0.1], [0.7, 0.9], [0.4, 0.6], [0.5, 0.5]] {
        let place = FacePlace { face: 5, at };
        let points = surface_points(&cage, &vec![(25, place)], 26).unwrap();
        let found = points[25];
        assert!((found[0] - (at[0] - 1.0)).abs() < 1e-12, "{found:?}");
        assert!((found[1] - (at[1] - 1.0)).abs() < 1e-12, "{found:?}");
    }
}

#[test]
fn moved_vertices_come_back_to_the_same_surface() {
    let before = grid();
    let mut moved = before.clone();
    moved.vertices[12][2] += 0.5;
    moved.vertices[7][0] -= 0.1;
    moved.move_to_surface_of(&before, &Vec::new()).unwrap();
    for (at, to) in moved.vertices.iter().zip(&before.vertices) {
        assert!(vec3::dist(*at, *to) < 1e-4, "{at:?} {to:?}");
    }
}
