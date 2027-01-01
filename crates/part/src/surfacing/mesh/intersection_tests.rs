// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::vec3;

/// A sheet of `cells` x `cells` cells of 1 cm with its corner at `origin`.
fn sheet(origin: Vec3, [u, v]: [Vec3; 2], cells: usize) -> TriangleMesh {
    let count = cells + 1;
    let place = |index: usize| {
        let [i, j] = [index / count, index % count].map(|step| step as f64);
        vec3::add(origin, vec3::add(vec3::scale(u, i), vec3::scale(v, j)))
    };
    let corners = (0..cells * cells).map(|cell| (cell / cells) * count + cell % cells);
    let triangles =
        corners.flat_map(|a| [[a, a + count, a + count + 1], [a, a + count + 1, a + 1]]);
    TriangleMesh {
        vertices: (0..count * count).map(place).collect(),
        triangles: triangles.collect(),
    }
}

const X: Vec3 = [1.0, 0.0, 0.0];
const Y: Vec3 = [0.0, 1.0, 0.0];
const Z: Vec3 = [0.0, 0.0, 1.0];

fn length(path: &[Vec3]) -> f64 {
    path.windows(2)
        .map(|ends| vec3::dist(ends[0], ends[1]))
        .sum()
}

/// The plane goes through cells, and then exactly through a row of vertices.
#[test]
fn two_sheets_cross_in_one_curve_with_the_full_length() {
    let floor = sheet([0.0; 3], [X, Y], 4);
    for x in [1.3, 2.0] {
        let wall = sheet([x, -0.5, -2.0], [Y, Z], 5);
        let curves = mesh_intersection(&floor, &wall);
        assert_eq!(curves.len(), 1, "{curves:?}");
        assert!((length(&curves[0]) - 4.0).abs() < 1e-9, "{curves:?}");
        assert!(
            curves[0]
                .iter()
                .all(|at| (at[0] - x).abs() + at[2].abs() < 1e-9)
        );
    }
}

#[test]
fn a_closed_curve_ends_at_its_start() {
    let floor = sheet([-2.0, -2.0, 0.0], [X, Y], 4);
    let peak = TriangleMesh {
        vertices: vec![
            [1.1, 0.0, -1.0],
            [-1.1, 1.1, -1.0],
            [-1.1, -1.1, -1.0],
            [0.1, 0.0, 1.0],
        ],
        triangles: vec![[0, 1, 3], [1, 2, 3], [2, 0, 3]],
    };
    let curves = mesh_intersection(&floor, &peak);
    assert_eq!(curves.len(), 1, "{curves:?}");
    assert_eq!(curves[0].first(), curves[0].last());
}

#[test]
fn meshes_that_do_not_touch_or_that_are_in_one_plane_have_no_curve() {
    let floor = sheet([0.0; 3], [X, Y], 2);
    for origin in [[0.0, 0.0, 1.0], [0.5, 0.0, 0.0], [9.0, 0.0, 0.0]] {
        let other = sheet(origin, [X, Y], 2);
        assert!(mesh_intersection(&floor, &other).is_empty(), "{origin:?}");
    }
}
