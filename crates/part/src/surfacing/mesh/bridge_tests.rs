// SPDX-License-Identifier: GPL-2.0-only
//! Bands between border runs (#4405).
use super::{
    super::{border_loops, crossing_places, joined_meshes, test_sheets::sheet},
    *,
};

/// Two flat sheets of 10 cm by 10 cm with a gap of 2 cm along X, and their runs along the gap.
fn two_sides(cells: [usize; 2], turns: bool) -> (TriangleMesh, MeshBridge) {
    let [low, mut high] = cells.map(|cells| sheet(cells, |_, _| 0.0));
    high.vertices.iter_mut().for_each(|at| at[1] += 12.0);
    if turns {
        high = reversed_shells(&high, None).unwrap();
    }
    let mesh = joined_meshes(&[low, high]);
    let along = |y: f64| {
        let all = mesh.vertices.iter().enumerate();
        let mut run: Vec<usize> = all.filter(|(_, at)| at[1] == y).map(|it| it.0).collect();
        run.sort_by(|a, b| mesh.vertices[*a][0].total_cmp(&mesh.vertices[*b][0]));
        run
    };
    let (first, second) = (along(10.0), along(12.0));
    let bridge = MeshBridge {
        first,
        second,
        spans: 1,
    };
    (mesh, bridge)
}

/// The number of borders, when each inner side has two triangles that go along it in opposite
/// directions.
fn oriented_borders(mesh: &TriangleMesh) -> usize {
    for ((a, b), at) in sides(&mesh.triangles) {
        let along = at
            .iter()
            .filter(|it| goes_along(mesh.triangles[**it], (a, b)));
        assert!(
            at.len() == 1 || (at.len(), along.count()) == (2, 1),
            "{a}-{b}"
        );
    }
    border_loops(mesh).unwrap().len()
}

fn area(mesh: &TriangleMesh) -> f64 {
    let size = |it: &[usize; 3]| {
        let [a, b, c] = it.map(|at| mesh.vertices[at]);
        vec3::cross(vec3::sub(b, a), vec3::sub(c, a))[2] / 2.0
    };
    mesh.triangles.iter().map(size).sum()
}

#[test]
fn runs_with_6_and_9_vertices_have_13_triangles_between_them() {
    for turns in [false, true] {
        for reverses in [false, true] {
            let (mesh, mut bridge) = two_sides([5, 8], turns);
            if reverses {
                bridge.second.reverse();
            }
            let made = bridged_mesh(&mesh, &bridge).unwrap();
            assert_eq!(made.triangles.len() - mesh.triangles.len(), 13);
            assert_eq!(made.vertices, mesh.vertices);
            assert_eq!(oriented_borders(&made), 1);
            assert!((area(&made).abs() - 220.0).abs() < 1e-9, "{}", area(&made));
        }
    }
}

#[test]
fn three_spans_have_two_new_rows() {
    let (mesh, mut bridge) = two_sides([5, 8], false);
    bridge.spans = 3;
    let made = bridged_mesh(&mesh, &bridge).unwrap();
    // The rows have 6, 7, 8 and 9 vertices.
    assert_eq!(made.vertices.len() - mesh.vertices.len(), 15);
    assert_eq!(made.triangles.len() - mesh.triangles.len(), 11 + 13 + 15);
    assert_eq!(oriented_borders(&made), 1);
    let rows = made.vertices[mesh.vertices.len()..].iter().map(|at| at[1]);
    let expected = |y: &f64| {
        [32.0 / 3.0, 34.0 / 3.0]
            .iter()
            .any(|row| (y - row).abs() < 1e-9)
    };
    assert!(rows.collect::<Vec<_>>().iter().all(expected));
}

/// The holes of two sheets, one over the other, become a tube.
#[test]
fn two_complete_borders_have_a_tube_between_them() {
    let holed = |cells: usize, z: f64| {
        let mut mesh = sheet(cells, |_, _| z);
        let middle = |it: &[usize; 3]| {
            let places = it.map(|at| mesh.vertices[at]);
            places
                .iter()
                .all(|at| (at[0] - 5.0).abs() < 2.6 && (at[1] - 5.0).abs() < 2.6)
        };
        mesh.triangles = mesh
            .triangles
            .iter()
            .filter(|it| !middle(it))
            .copied()
            .collect();
        mesh
    };
    let mesh = joined_meshes(&[holed(8, 0.0), holed(12, 3.0)]);
    let holes = border_loops(&mesh).unwrap().into_iter();
    let mut holes = holes.filter(|run| run.iter().all(|at| mesh.vertices[*at][0] > 0.5));
    let mut closed = || {
        let run = holes.next().unwrap();
        [&run[..], &run[..1]].concat()
    };
    let (first, second) = (closed(), closed());
    let sizes = first.len() + second.len() - 2;
    let bridge = MeshBridge {
        first,
        second,
        spans: 2,
    };
    let made = bridged_mesh(&mesh, &bridge).unwrap();
    let row = made.vertices.len() - mesh.vertices.len();
    assert_eq!(made.triangles.len() - mesh.triangles.len(), sizes + 2 * row);
    assert_eq!(oriented_borders(&made), 2);
    assert_eq!(crossing_places(&made).len(), 0);
}

#[test]
fn runs_that_do_not_fit_are_refused_with_their_cause() {
    let (mesh, good) = two_sides([5, 8], false);
    let refusal = |change: &dyn Fn(&mut MeshBridge)| {
        let mut bridge = good.clone();
        change(&mut bridge);
        bridged_mesh(&mesh, &bridge).unwrap_err().to_string()
    };
    let shared = refusal(&|it| it.second = it.first[2..].to_vec());
    assert!(shared.contains("Runs share a vertex"), "{shared}");
    let inner = refusal(&|it| it.second = vec![0, 7]);
    assert!(inner.contains("a run of border sides"), "{inner}");
    let short = refusal(&|it| it.second.truncate(1));
    assert!(short.contains("two or more vertices"), "{short}");
    // Two sides of one border beside each other would turn the band over.
    let flat = sheet(6, |_, _| 0.0);
    let bridge = MeshBridge {
        first: vec![0, 1],
        second: vec![3, 4],
        spans: 1,
    };
    let twisted = bridged_mesh(&flat, &bridge).unwrap_err().to_string();
    assert!(twisted.contains("twisted"), "{twisted}");
}

#[test]
fn a_vertex_keeps_its_place_in_a_welded_mesh() {
    let flat = sheet(1, |_, _| 0.0);
    let both = joined_meshes(&[flat.clone(), flat.clone()]);
    assert_eq!(vertices_at_places(&both, &[6, 1], &flat).unwrap(), [2, 1]);
    let cause = vertices_at_places(&flat, &[9], &both)
        .unwrap_err()
        .to_string();
    assert!(
        cause.contains("mesh vertex 9: expected a number less than 4"),
        "{cause}"
    );
}
