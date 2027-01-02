// SPDX-License-Identifier: GPL-2.0-only
//! Faces from the border edges of a cage (#4405).
use super::*;

const UP: CageExtrusion = CageExtrusion {
    distance_cm: 2.0,
    direction: None,
    together: true,
};

/// A sheet of 2 x 2 faces with a side of 2 cm, and its border.
fn sheet() -> (SubdCage, Vec<Edge>) {
    let cage = SubdCage::plane_grid(2, 2, 2.0, 2.0).unwrap();
    let border = cage.border().into_iter().collect();
    (cage, border)
}

fn count_at(cage: &SubdCage, height: f64) -> usize {
    cage.vertices.iter().filter(|at| at[2] == height).count()
}

#[test]
fn a_complete_border_becomes_a_wall_along_the_normal() {
    let (sheet, border) = sheet();
    let made = sheet.extruded_edges(&border, UP, false).unwrap();
    assert_eq!((made.faces.len(), made.vertices.len()), (12, 17));
    assert_eq!((count_at(&made, 2.0), made.border().len()), (8, 8));
}

#[test]
fn a_straight_side_uses_the_normal_of_its_faces_or_a_direction() {
    let (sheet, border) = sheet();
    let side = |[a, b]: &Edge| [*a, *b].iter().all(|at| sheet.vertices[*at][0] == 1.0);
    let side: Vec<Edge> = border.into_iter().filter(side).collect();
    assert_eq!(
        count_at(&sheet.extruded_edges(&side, UP, false).unwrap(), 2.0),
        3
    );
    let level = CageExtrusion {
        direction: Some([1.0, 0.0, 0.0]),
        ..UP
    };
    let made = sheet.extruded_edges(&side, level, false).unwrap();
    assert_eq!(made.vertices.iter().filter(|at| at[0] == 3.0).count(), 3);
    let apart = CageExtrusion {
        together: false,
        ..level
    };
    let made = sheet.extruded_edges(&side, apart, false).unwrap();
    assert_eq!(made.vertices.iter().filter(|at| at[0] == 3.0).count(), 4);
}

#[test]
fn a_new_body_has_only_the_new_faces() {
    let (mut sheet, border) = sheet();
    let sharp = border[0];
    sheet
        .edge_creases
        .insert(canonical_edge(sharp[0], sharp[1]), 0.5);
    let made = sheet.extruded_edges(&border, UP, true).unwrap();
    assert_eq!((made.faces.len(), made.vertices.len()), (8, 16));
    assert_eq!((made.pieces().len(), made.edge_creases.len()), (1, 2));
    let apart = CageExtrusion {
        together: false,
        ..UP
    };
    let made = sheet.extruded_edges(&border, apart, true).unwrap();
    assert_eq!((made.pieces().len(), made.vertices.len()), (8, 32));
}

#[test]
fn an_edge_in_the_inside_and_no_edge_are_refused() {
    let (sheet, _) = sheet();
    let reason = |edges: &[Edge]| {
        sheet
            .extruded_edges(edges, UP, false)
            .unwrap_err()
            .to_string()
    };
    let middle = (0..9).find(|at| sheet.vertices[*at] == [0.0; 3]).unwrap();
    let beside = *sheet.vertices_beside()[middle].first().unwrap();
    assert!(reason(&[[middle, beside]]).contains("between two faces"));
    assert!(reason(&[]).contains("0 edges"));
}
