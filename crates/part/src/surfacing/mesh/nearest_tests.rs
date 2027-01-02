// SPDX-License-Identifier: GPL-2.0-only
//! The distance to a triangle and between meshes (#4405).
use super::{super::test_sheets::sheet, *};

#[test]
fn the_nearest_place_is_in_the_triangle_or_on_its_border() {
    let triangle = [[0.0; 3], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0]];
    let gap = |at| distance_to_triangle(triangle, at);
    assert_eq!(gap([1.0, 1.0, 2.0]), 2.0);
    assert_eq!(gap([1.0, -3.0, 0.0]), 3.0);
    assert_eq!(gap([7.0, 0.0, 4.0]), 5.0);
}

#[test]
fn the_tree_finds_the_same_distance_as_a_search_of_all_triangles() {
    let mesh = sheet(12, |x, y| (x * 0.7).sin() * (y * 0.4).cos());
    let tree = TriangleTree::new(&mesh).unwrap();
    for at in [
        [3.1, 4.2, 5.0],
        [-4.0, 2.0, 0.5],
        [9.9, 9.9, -3.0],
        [5.0, 5.0, 0.0],
    ] {
        let all = mesh.triangles.iter();
        let gaps = all.map(|it| distance_to_triangle(it.map(|at| mesh.vertices[at]), at));
        let expected = gaps.fold(f64::INFINITY, f64::min);
        assert!((tree.distance(at) - expected).abs() < 1e-12, "{at:?}");
    }
}

#[test]
fn the_deviation_is_the_largest_distance_of_the_two_meshes() {
    let flat = sheet(10, |_, _| 0.0);
    assert_eq!(mesh_deviation(&flat, &flat), 0.0);
    let bump = |x: f64, y: f64| if x == 5.0 && y == 5.0 { 0.25 } else { 0.0 };
    let bumped = sheet(10, bump);
    assert!((mesh_deviation(&flat, &bumped) - 0.25).abs() < 1e-12);
    assert!((mesh_deviation(&bumped, &flat) - 0.25).abs() < 1e-12);
}

#[test]
fn the_tree_finds_the_triangle_below_a_place() {
    let mesh = sheet(4, |_, _| 0.0);
    let tree = TriangleTree::new(&mesh).unwrap();
    let below = tree.nearest([1.0, 1.5, 2.0]).unwrap();
    assert_eq!(
        distance_to_triangle(tree.corners(below), [1.0, 1.5, 0.0]),
        0.0
    );
    assert_eq!(vertex_gaps(&sheet(2, |_, _| 0.5), &mesh), [0.5; 9]);
}
