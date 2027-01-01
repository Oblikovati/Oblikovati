// SPDX-License-Identifier: GPL-2.0-only
use super::*;

const FLAT: [Vec3; 3] = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0]];

fn upright(x: f64) -> [Vec3; 3] {
    [[x, 1.0, -1.0], [x, 1.0, 1.0], [x, 9.0, 0.0]]
}

#[test]
fn two_triangles_cross_in_the_line_that_both_have() {
    let [start, end] = crossing_line(FLAT, upright(1.0)).unwrap();
    let mut ys = [start[1], end[1]];
    ys.sort_by(f64::total_cmp);
    assert_eq!((start[0], start[2], ys), (1.0, 0.0, [1.0, 3.0]));
    assert_eq!(crossing_line(FLAT, upright(5.0)), None);
    assert_eq!(crossing_line(FLAT, FLAT), None, "one plane");
}

#[test]
fn only_triangles_without_a_common_vertex_cross() {
    let mut mesh = TriangleMesh {
        vertices: [FLAT, upright(1.0)].concat(),
        triangles: vec![[0, 1, 2], [3, 4, 5]],
    };
    assert_eq!(crossing_places(&mesh).len(), 1);
    mesh.triangles[1] = [3, 4, 0];
    assert_eq!(crossing_places(&mesh).len(), 0);
}
