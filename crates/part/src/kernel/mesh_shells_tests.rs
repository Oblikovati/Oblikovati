// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use martensite_tkmath::{gp::Point3, poly::Triangle};

/// The outward sides of a tetrahedron with the nodes `base + 1..=base + 4`.
fn tetrahedron(base: i32) -> [Corners; 4] {
    [[1, 3, 2], [1, 2, 4], [1, 4, 3], [2, 3, 4]].map(|corners| corners.map(|node| node + base))
}

fn corner_points(offset: f64) -> [[f64; 3]; 4] {
    [[0., 0., 0.], [1., 0., 0.], [0., 1., 0.], [0., 0., 1.]].map(|p| p.map(|at| at + offset))
}

fn mesh(points: &[[f64; 3]], triangles: &[Corners]) -> Triangulation {
    let sizes = [points.len(), triangles.len()].map(|count| i32::try_from(count).unwrap());
    let mesh = Triangulation::with_sizes(sizes[0], sizes[1], false, false).unwrap();
    for (index, [x, y, z]) in (1..).zip(points) {
        mesh.set_node(index, Point3::new(*x, *y, *z)).unwrap();
    }
    for (index, [a, b, c]) in (1..).zip(triangles) {
        mesh.set_triangle(index, Triangle::new(*a, *b, *c)).unwrap();
    }
    mesh
}

#[test]
fn two_bodies_give_two_outward_shells() {
    let points = [corner_points(0.0), corner_points(5.0)].concat();
    let [mut one, mut two] = [tetrahedron(0), tetrahedron(4)];
    // The first body has one wrong triangle, and the second body is completely inside out.
    one[2] = flipped(one[2]);
    two = two.map(flipped);
    let shells = closed_shells(&mesh(&points, &[one, two].concat()))
        .unwrap()
        .unwrap();
    assert_eq!(shells, [tetrahedron(0).to_vec(), tetrahedron(4).to_vec()]);
}

#[test]
fn bodies_that_touch_at_an_edge_stay_apart() {
    let mut points = corner_points(0.0).to_vec();
    points.extend([[0., -1., 0.], [0., 0., -1.]]);
    // The second body uses the common edge from node 1 to node 2 again.
    let second = [[1, 2, 5], [1, 6, 2], [1, 5, 6], [2, 6, 5]];
    let both = [tetrahedron(0), second].concat();
    let shells = closed_shells(&mesh(&points, &both)).unwrap().unwrap();
    assert_eq!(shells.len(), 2);
    assert!(shells.iter().all(|shell| shell.len() == 4));
}

#[test]
fn an_open_shell_or_a_flat_shell_has_no_inside() {
    let points = corner_points(0.0);
    let open = &tetrahedron(0)[..3];
    assert_eq!(closed_shells(&mesh(&points, open)).unwrap(), None);
    let flat = [[1, 2, 3], [1, 3, 2]];
    assert_eq!(closed_shells(&mesh(&points, &flat)).unwrap(), None);
}
