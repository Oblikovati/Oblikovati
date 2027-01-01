// SPDX-License-Identifier: GPL-2.0-only
//! Strips in the place of edges (#4405).
use super::{super::cage_checks_tests::*, *};

const FLAT: EdgeBevel = EdgeBevel {
    width: BevelWidth::DistanceCm(0.2),
    divisions: 1,
    crown: 1.0,
};

fn solid() -> SubdCage {
    SubdCage::box_cage(2.0, 2.0, 2.0).unwrap()
}

#[test]
fn one_edge_of_a_box_becomes_a_strip() {
    let made = solid().beveled(&[[0, 1]], FLAT).unwrap();
    assert_closed(&made);
    assert_eq!((made.faces.len(), made.vertices.len()), (7, 10));
    assert_eq!(euler(&made), 2);
    // The edge loses a prism with a triangle of 0.2 x 0.2 cm.
    assert!((volume(&made) - (8.0 - 0.02 * 2.0)).abs() < 1e-12);
}

#[test]
fn more_divisions_make_an_arc() {
    let round = EdgeBevel {
        divisions: 8,
        ..FLAT
    };
    let made = solid().beveled(&[[0, 1]], round).unwrap();
    assert_closed(&made);
    assert_eq!(made.faces.len(), 6 + 8);
    // The edge is at y = -1 and z = -1, or at another pair of sides: the arc has its center
    // 0.2 cm from both sides.
    let new = &made.vertices[6..];
    let far = |at: &[f64; 3]| {
        let near: Vec<f64> = at
            .iter()
            .map(|x| x.abs())
            .filter(|x| *x < 1.0 - 1e-9)
            .collect();
        (near.len() == 2).then(|| near.iter().map(|x| (x - 0.8).powi(2)).sum::<f64>().sqrt())
    };
    let radii: Vec<f64> = new.iter().filter_map(far).collect();
    assert_eq!(radii.len(), 14);
    assert!(
        radii.iter().all(|radius| (radius - 0.2).abs() < 1e-12),
        "{radii:?}"
    );
}

#[test]
fn all_edges_of_a_box_get_caps_at_the_corners() {
    let solid = solid();
    let all: Vec<usize> = (0..12).collect();
    let edges = solid.edges_numbered(&all).unwrap();
    for (divisions, sides) in [(1, 3), (3, 9)] {
        let made = solid
            .beveled(&edges, EdgeBevel { divisions, ..FLAT })
            .unwrap();
        assert_closed(&made);
        assert_eq!(made.faces.len(), 6 + 12 * divisions + 8);
        assert!(
            made.faces[6 + 12 * divisions..]
                .iter()
                .all(|cap| cap.len() == sides)
        );
    }
}

#[test]
fn a_strip_ends_at_a_vertex_inside_a_sheet() {
    let sheet = SubdCage::plane_grid(4, 4, 4.0, 4.0).unwrap();
    for (edges, divisions, sizes) in [
        (&[[11, 12]][..], 1, vec![6]),
        (&[[11, 12]], 3, vec![4, 4]),
        // From the border to the middle of the sheet.
        (&[[10, 11], [11, 12]], 3, vec![4, 4, 4, 4, 3, 4]),
    ] {
        let made = sheet.beveled(edges, EdgeBevel { divisions, ..FLAT });
        let made = made.unwrap();
        let new: Vec<usize> = made.faces[16..].iter().map(Vec::len).collect();
        assert_eq!(new, sizes);
        assert_eq!(made.pieces().len(), 1);
    }
}

#[test]
fn a_loop_and_a_border_need_no_caps() {
    let sheet = SubdCage::plane_grid(2, 2, 2.0, 2.0).unwrap();
    let made = sheet.beveled(&[[3, 4], [4, 5]], FLAT).unwrap();
    assert_eq!((made.faces.len(), made.vertices.len()), (6, 12));
    let made = sheet.beveled(&[[0, 1], [1, 2]], FLAT).unwrap();
    assert_eq!((made.faces.len(), made.border().len()), (6, 10));
}

#[test]
fn a_relative_width_is_a_part_of_the_face_and_has_a_limit() {
    let half = |width| {
        let made = solid().beveled(&[[0, 1]], EdgeBevel { width, ..FLAT });
        8.0 - volume(&made.unwrap())
    };
    assert!((half(BevelWidth::Relative(0.25)) - 0.25).abs() < 1e-12);
    assert!((half(BevelWidth::DistanceCm(50.0)) - 0.98 * 0.98).abs() < 1e-12);
}

#[test]
fn wrong_values_are_refused() {
    let no = |options| solid().beveled(&[[0, 1]], options).is_err();
    assert!(no(EdgeBevel {
        divisions: 0,
        ..FLAT
    }));
    assert!(no(EdgeBevel { crown: 2.5, ..FLAT }));
    assert!(no(EdgeBevel {
        width: BevelWidth::DistanceCm(0.0),
        ..FLAT
    }));
    assert!(solid().beveled(&[], FLAT).is_err());
    assert!(solid().beveled(&[[0, 6]], FLAT).is_err());
}
