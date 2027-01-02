// SPDX-License-Identifier: GPL-2.0-only
//! Cuts through the faces of a cage (#4405).
use super::{super::cage_checks_tests::*, *};

/// A sheet of `count` x `count` faces from -5 to 5 cm.
fn sheet(count: usize) -> SubdCage {
    SubdCage::plane_grid(count, count, 10.0, 10.0).unwrap()
}

/// The place on the edge of the cage at `at`.
fn on(cage: &SubdCage, at: [f64; 3]) -> EdgePlace {
    let places = cage.faces.iter().flat_map(|face| face_edges(face));
    let places = places.filter_map(|edge| {
        let [a, b] = edge.map(|vertex| cage.vertices[vertex]);
        let length = vec3::dist(a, b);
        let share = vec3::dist(a, at) / length;
        let gap = vec3::dist(vec3::lerp(a, b, share), at);
        (gap < 1e-9 && share < 1.0 + 1e-9).then_some(EdgePlace {
            edge,
            at: share.min(1.0),
        })
    });
    places.last().expect("an edge at the place")
}

fn cut(cage: &SubdCage, way: &[[f64; 3]]) -> Result<SubdCage, SubdError> {
    let path: Vec<EdgePlace> = way.iter().map(|at| on(cage, *at)).collect();
    cage.cut_along(&path)
}

fn reason(made: Result<SubdCage, SubdError>) -> String {
    made.unwrap_err().to_string()
}

#[test]
fn a_cut_between_two_middles_makes_two_faces() {
    let made = cut(&sheet(1), &[[-5.0, 0.0, 0.0], [5.0, 0.0, 0.0]]).unwrap();
    assert_eq!((made.faces.len(), made.vertices.len()), (2, 6));
    assert!(made.faces.iter().all(|face| face.len() == 4));
}

#[test]
fn a_cut_from_a_corner_uses_its_vertex() {
    let made = cut(&sheet(1), &[[-5.0, -5.0, 0.0], [5.0, 0.0, 0.0]]).unwrap();
    assert_eq!((made.faces.len(), made.vertices.len()), (2, 5));
}

/// The straight way from one side to the other goes through the three faces between them.
#[test]
fn a_cut_goes_through_the_faces_between_its_points() {
    let made = cut(&sheet(4), &[[-5.0, -4.0, 0.0], [5.0, 1.0, 0.0]]).unwrap();
    // It crosses three upright lines, and two level lines: y = -2.5 at x = -2 and y = 0 at x = 3.
    assert_eq!(made.vertices.len(), 25 + 2 + 5);
    assert_eq!(made.faces.len(), 16 + 6);
    let on_way = |at: &&[f64; 3]| (at[1] - (0.5 * at[0] - 1.5)).abs() < 1e-9;
    assert_eq!(made.vertices.iter().filter(on_way).count(), 7);
}

#[test]
fn a_cut_over_an_edge_of_a_box_keeps_it_closed() {
    let solid = SubdCage::box_cage(2.0, 2.0, 2.0).unwrap();
    let made = cut(
        &solid,
        &[[-1.0, 0.0, 1.0], [1.0, 0.0, 1.0], [1.0, 0.0, -1.0]],
    )
    .unwrap();
    assert_closed(&made);
    assert_eq!((euler(&made), made.faces.len()), (2, 8));
    assert!((volume(&made) - 8.0).abs() < 1e-12);
    let round = [
        [-1.0, 0.0, 1.0],
        [1.0, 0.0, 1.0],
        [1.0, 0.0, -1.0],
        [-1.0, 0.0, -1.0],
        [-1.0, 0.0, 1.0],
    ];
    assert_eq!(cut(&solid, &round).unwrap().faces.len(), 10);
}

#[test]
fn a_crease_goes_to_both_parts_of_its_edge() {
    let mut source = sheet(2);
    let sharp = on(&source, [0.0, 2.5, 0.0]).edge;
    source
        .edge_creases
        .insert(canonical_edge(sharp[0], sharp[1]), 0.5);
    let made = cut(&source, &[[-5.0, 2.5, 0.0], [5.0, 2.5, 0.0]]).unwrap();
    assert_eq!(made.edge_creases.values().collect::<Vec<_>>(), [&0.5, &0.5]);
    assert_eq!(made.faces.len(), 6);
}

#[test]
fn a_cut_along_edges_changes_nothing() {
    let source = sheet(4);
    let made = cut(&source, &[[-5.0, 0.0, 0.0], [5.0, 0.0, 0.0]]).unwrap();
    assert_eq!(made, source);
}

#[test]
fn wrong_cuts_are_refused() {
    let source = sheet(2);
    let short = reason(cut(&source, &[[-5.0, 2.5, 0.0]]));
    assert!(short.contains("1 cut points"), "{short}");
    let same = reason(cut(&source, &[[-5.0, 2.5, 0.0], [-5.0, 2.5, 0.0]]));
    assert!(same.contains("expected a length"), "{same}");
    let edge = on(&source, [-5.0, 2.5, 0.0]).edge;
    let far = reason(source.cut_along(&[EdgePlace { edge, at: 1.5 }; 2]));
    assert!(far.contains("1.5") && far.contains("0 to 1"), "{far}");
    let crossing = [
        [-5.0, 2.5, 0.0],
        [5.0, 2.5, 0.0],
        [2.5, 5.0, 0.0],
        [2.5, -5.0, 0.0],
    ];
    let crossed = reason(cut(&source, &crossing));
    assert!(crossed.contains("cross itself"), "{crossed}");
}
