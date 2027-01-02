// SPDX-License-Identifier: GPL-2.0-only
//! New edges beside a selected edge of a cage (#4405).
use super::{super::cage_checks_tests::*, *};

const SIMPLE: EdgeInsertion = EdgeInsertion {
    location: 0.25,
    is_on_both_sides: false,
    keeps_surface: false,
    ..EdgeInsertion::MIDDLE
};

fn solid() -> SubdCage {
    SubdCage::box_cage(2.0, 2.0, 2.0).unwrap()
}

#[test]
fn a_new_edge_goes_around_a_box_near_the_selected_edge() {
    let made = solid().with_inserted_edges(&[[0, 1]], SIMPLE).unwrap();
    assert_closed(&made);
    assert_eq!((made.vertices.len(), made.faces.len()), (12, 10));
    assert!((volume(&made) - 8.0).abs() < 1e-12);
    // Face 0 is at the bottom, and the selected edge is at y = -1.
    assert!(
        made.vertices[8..].iter().all(|at| at[1] == -0.5),
        "{:?}",
        made.vertices
    );
}

#[test]
fn both_sides_get_an_edge() {
    let both = EdgeInsertion {
        is_on_both_sides: true,
        ..SIMPLE
    };
    let made = solid().with_inserted_edges(&[[1, 0]], both).unwrap();
    assert_closed(&made);
    assert_eq!(made.faces.len(), 16);
    let is_new = |at: &&[f64; 3]| at[1] == -0.5 || at[2] == -0.5;
    // Two rings of four, and each ring adds two vertices where it goes through the other one.
    assert_eq!(made.vertices.iter().filter(is_new).count(), 10);
}

#[test]
fn a_new_edge_ends_at_the_border_of_a_sheet() {
    let sheet = SubdCage::plane_grid(3, 2, 3.0, 2.0).unwrap();
    // Vertices 3 and 4 are on the line x = -0.5.
    let made = sheet.with_inserted_edges(&[[3, 4]], SIMPLE).unwrap();
    assert_eq!((made.vertices.len(), made.faces.len()), (15, 8));
    let new = &made.vertices[12..];
    assert!(new.iter().all(|at| (at[0] - new[0][0]).abs() < 1e-12));
}

#[test]
fn a_new_edge_ends_at_a_face_with_three_corners() {
    let mut open = solid();
    open.divide_face(0, [0, 2]).unwrap();
    let made = open.with_inserted_edges(&[[4, 5]], SIMPLE).unwrap();
    assert_closed(&made);
    assert!((volume(&made) - 8.0).abs() < 1e-12);
}

#[test]
fn the_surface_goes_through_the_same_points() {
    let exact = EdgeInsertion {
        keeps_surface: true,
        ..SIMPLE
    };
    let source = solid();
    let made = source.with_inserted_edges(&[[0, 1]], exact).unwrap();
    let simple = source.with_inserted_edges(&[[0, 1]], SIMPLE).unwrap();
    let volume_of =
        |cage: &SubdCage| volume(&super::super::catmull_clark_subdivide(cage, 4).unwrap());
    let (before, exact, simple) = (volume_of(&source), volume_of(&made), volume_of(&simple));
    // Only the points at the vertices are the same, and a box has large faces between them.
    assert!(
        (exact - before).abs() < 0.5 * (simple - before).abs(),
        "{before} {exact} {simple}"
    );
}

#[test]
fn wrong_edges_and_locations_are_refused() {
    let refused = |edges: &[[usize; 2]], location: f64| {
        let made = solid().with_inserted_edges(edges, EdgeInsertion { location, ..SIMPLE });
        made.unwrap_err().to_string()
    };
    for location in [0.0, 1.0, -0.3, f64::NAN] {
        assert!(refused(&[[0, 1]], location).contains("location"));
    }
    assert!(refused(&[[0, 6]], 0.5).contains("no other new edge divides"));
    assert!(refused(&[], 0.5).contains("0 edges"));
    // The edge beside 0-1 divides the edge 1-2.
    assert!(refused(&[[0, 1], [1, 2]], 0.5).contains("no other new edge divides"));
}

#[test]
fn an_edge_across_the_selected_edge_has_a_distance_from_its_end() {
    let across = EdgeInsertion {
        crosses: true,
        distance_cm: Some(0.5),
        ..EdgeInsertion::MIDDLE
    };
    // The edge 0-1 goes along one axis, and the new edges go around the box.
    let made = solid().with_inserted_edges(&[[0, 1]], across).unwrap();
    assert_closed(&made);
    assert_eq!(made.faces.len(), 10);
    let both = EdgeInsertion {
        is_on_both_sides: true,
        ..across
    };
    let made = solid().with_inserted_edges(&[[0, 1]], both).unwrap();
    assert_closed(&made);
    assert_eq!(made.faces.len(), 14);
    let near = |at: &&[f64; 3]| at.iter().any(|x| (x.abs() - 0.5).abs() < 1e-12);
    assert_eq!(made.vertices.iter().filter(near).count(), 8);
}

#[test]
fn an_edge_in_one_face_divides_only_that_face() {
    let one = EdgeInsertion {
        is_in_one_face: true,
        ..SIMPLE
    };
    let made = solid().with_inserted_edges(&[[0, 1]], one).unwrap();
    assert_closed(&made);
    assert_eq!(made.faces.len(), 7);
}

#[test]
fn a_distance_over_the_edge_is_refused() {
    let far = EdgeInsertion {
        distance_cm: Some(2.0),
        ..SIMPLE
    };
    let reason = solid().with_inserted_edges(&[[0, 1]], far).unwrap_err();
    assert!(reason.to_string().contains("less than 2 cm"), "{reason}");
}
