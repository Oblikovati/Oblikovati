// SPDX-License-Identifier: GPL-2.0-only
//! Border runs from picked sides (#4405).
use super::{super::test_sheets::sheet, *};

/// A flat square of 10 cm; the vertices along Y = 0 have the numbers 0 to 5.
fn places(mesh: &TriangleMesh, run: &[usize]) -> Vec<[f64; 2]> {
    let place = |at: &usize| [mesh.vertices[*at][0], mesh.vertices[*at][1]];
    run.iter().map(place).collect()
}

fn number(mesh: &TriangleMesh, at: [f64; 2]) -> usize {
    let is_there = |it: &[f64; 3]| [it[0], it[1]] == at;
    mesh.vertices.iter().position(is_there).unwrap()
}

#[test]
fn a_run_goes_to_the_corners_or_has_the_picked_sides_only() {
    let mesh = sheet(5, |_, _| 0.0);
    let ends = [[4.0, 0.0], [6.0, 0.0]].map(|at| number(&mesh, at));
    let mut run = places(&mesh, &border_run(&mesh, &[ends], true).unwrap());
    run.sort_by(|a, b| a[0].total_cmp(&b[0]));
    assert_eq!(run, [0.0, 2.0, 4.0, 6.0, 8.0, 10.0].map(|x| [x, 0.0]));
    assert_eq!(border_run(&mesh, &[ends], false).unwrap().len(), 2);
    let more = [[6.0, 0.0], [8.0, 0.0]].map(|at| number(&mesh, at));
    assert_eq!(border_run(&mesh, &[more, ends], false).unwrap().len(), 3);
}

#[test]
fn sides_that_do_not_touch_and_inner_sides_are_refused() {
    let mesh = sheet(5, |_, _| 0.0);
    let side = |from, to| [from, to].map(|at| number(&mesh, at));
    let apart = [side([0.0, 0.0], [2.0, 0.0]), side([6.0, 0.0], [8.0, 0.0])];
    let cause = border_run(&mesh, &apart, false).unwrap_err().to_string();
    assert!(cause.contains("in one sequence"), "{cause}");
    let inner = [side([2.0, 2.0], [4.0, 2.0])];
    let cause = border_run(&mesh, &inner, true).unwrap_err().to_string();
    assert!(cause.contains("at one side only"), "{cause}");
}

/// A disk with 24 sides turns 15 degrees at each vertex.
#[test]
fn a_round_border_is_one_closed_run() {
    let rim = (0..24).map(|at| (f64::from(at) * 15.0).to_radians());
    let mut vertices: Vec<[f64; 3]> = rim.map(|turn| [turn.cos(), turn.sin(), 0.0]).collect();
    vertices.push([0.0; 3]);
    let triangles = (0..24).map(|at| [at, (at + 1) % 24, 24]).collect();
    let disk = TriangleMesh {
        vertices,
        triangles,
    };
    let run = border_run(&disk, &[[7, 8]], true).unwrap();
    assert_eq!((run.len(), run.first()), (25, run.last()));
}
