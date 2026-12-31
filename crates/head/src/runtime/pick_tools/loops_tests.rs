// SPDX-License-Identifier: GPL-2.0-only
//! Loops on a cube, on a grid, and on faces with five sides (#4405).
use super::*;

/// Faces from the numbers of their corners. An edge has the name of its two ends.
fn boundary(faces: &[&[usize]]) -> Boundary {
    let mut made = Boundary::default();
    for (index, corners) in faces.iter().enumerate() {
        let sides = (0..corners.len()).map(|i| {
            let [a, b] = [corners[i], corners[(i + 1) % corners.len()]];
            (format!("{}-{}", a.min(b), a.max(b)), [a.min(b), a.max(b)])
        });
        let sides: Vec<_> = sides.collect();
        let names = sides.iter().map(|side| side.0.clone()).collect();
        made.faces.insert(format!("f{index}"), names);
        made.ends.extend(sides);
    }
    made
}

const CUBE: [&[usize]; 6] = [
    &[0, 1, 2, 3],
    &[4, 5, 6, 7],
    &[0, 1, 5, 4],
    &[1, 2, 6, 5],
    &[2, 3, 7, 6],
    &[3, 0, 4, 7],
];

/// Two by two faces: 0 1 2 / 3 4 5 / 6 7 8.
const GRID: [&[usize]; 4] = [&[0, 1, 4, 3], &[1, 2, 5, 4], &[3, 4, 7, 6], &[4, 5, 8, 7]];

fn names(found: &BTreeSet<String>) -> Vec<&str> {
    found.iter().map(String::as_str).collect()
}

#[test]
fn a_face_loop_goes_around_a_cube() {
    let found = boundary(&CUBE).face_loop("f0", "0-1");
    assert_eq!(names(&found), ["f0", "f1", "f2", "f4"]);
}

#[test]
fn a_face_loop_ends_before_a_face_with_five_sides() {
    let faces: [&[usize]; 3] = [&[0, 1, 2, 3], &[1, 4, 5, 2], &[4, 6, 7, 8, 5]];
    let found = boundary(&faces).face_loop("f0", "1-2");
    assert_eq!(names(&found), ["f0", "f1"]);
}

#[test]
fn an_edge_loop_goes_straight_through_a_regular_vertex() {
    let grid = boundary(&GRID);
    assert_eq!(names(&grid.edge_loop("1-4")), ["1-4", "4-7"]);
    assert_eq!(names(&grid.edge_loop("4-5")), ["3-4", "4-5"]);
}

#[test]
fn an_edge_loop_ends_at_a_vertex_with_another_number_of_edges() {
    assert_eq!(names(&boundary(&CUBE).edge_loop("0-1")), ["0-1"]);
    let five: Vec<Vec<usize>> = (0..5)
        .map(|i| vec![0, 1 + i, 6 + i, 1 + (i + 1) % 5])
        .collect();
    let five: Vec<&[usize]> = five.iter().map(Vec::as_slice).collect();
    assert_eq!(names(&boundary(&five).edge_loop("0-1")), ["0-1"]);
}
