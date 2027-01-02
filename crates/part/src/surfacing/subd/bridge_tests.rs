// SPDX-License-Identifier: GPL-2.0-only
//! Tunnels, arches, and hinges between two sides of a cage (#4405).
use super::{super::cage_checks_tests::*, *};

fn path(rows: usize) -> BridgePath {
    BridgePath { rows, twists: 0.0 }
}

/// A box of 2 x 2 x 2 cm. Face 0 is the bottom, face 1 the top, and face 5 looks along X.
fn solid() -> SubdCage {
    SubdCage::box_cage(2.0, 2.0, 2.0).unwrap()
}

/// A plate of 3 x 3 x 1 cm with `count` x `count` faces above, and then the same number below.
fn plate(count: usize) -> SubdCage {
    let sheet = SubdCage::plane_grid(count, count, 3.0, 3.0).unwrap();
    let border = super::super::ThickenBorder::Sharp;
    sheet.thickened(1.0, None, border).unwrap()
}

/// Two boxes of 2 cm in one cage. The second one is 6 cm along `axis` from the first.
fn two_boxes(axis: usize) -> SubdCage {
    let mut both = solid();
    for face in &solid().faces {
        both.faces.push(face.iter().map(|at| at + 8).collect());
    }
    for mut at in solid().vertices {
        at[axis] += 6.0;
        both.vertices.push(at);
    }
    both
}

#[test]
fn opposite_sides_of_a_plate_get_a_straight_tunnel() {
    let ring = plate(3)
        .bridged(&[vec![4], vec![13]], path(2), BridgeShape::Blend)
        .unwrap();
    assert_closed(&ring);
    assert_eq!(euler(&ring), 0, "one hole");
    let middle = ring.vertices.iter().filter(|at| at[2] == 0.5);
    assert_eq!(middle.clone().count(), 4);
    assert!(middle.clone().all(|at| (at[0].abs() - 0.5).abs() < 1e-12));
    assert!((volume(&ring) - 8.0).abs() < 1e-9);
}

/// The tunnel and the side faces of the box would be at one place.
#[test]
fn a_tunnel_along_an_edge_of_the_body_is_refused() {
    let made = solid().bridged(&[vec![0], vec![1]], path(2), BridgeShape::Blend);
    assert!(made.unwrap_err().to_string().contains("along the edge"));
}

#[test]
fn sides_that_face_each_other_get_a_straight_bar() {
    let bar = two_boxes(0)
        .bridged(&[vec![5], vec![10]], path(3), BridgeShape::Blend)
        .unwrap();
    assert_closed(&bar);
    assert_eq!(euler(&bar), 2);
    assert!((volume(&bar) - 8.0 * 4.0).abs() < 1e-9);
}

#[test]
fn sides_in_one_plane_get_an_arch_above_it() {
    let arch = two_boxes(0)
        .bridged(&[vec![1], vec![7]], path(4), BridgeShape::Blend)
        .unwrap();
    assert_closed(&arch);
    assert_eq!(euler(&arch), 2);
    let top = arch.vertices.iter().map(|at| at[2]).fold(0.0, f64::max);
    // The longest rail has a chord of 8 cm, and its arch is half as high.
    assert!((top - 5.0).abs() < 1e-9, "{top}");
    assert!(volume(&arch) > 16.0);
}

/// Both sides have one edge. The bridge turns about it, and no face has zero area.
#[test]
fn sides_with_a_common_edge_get_a_hinge() {
    let sheet = SubdCage::plane_grid(2, 1, 4.0, 2.0).unwrap();
    let plate = sheet
        .thickened(1.0, None, super::super::ThickenBorder::Sharp)
        .unwrap();
    let before = volume(&plate);
    for rows in [2, 3] {
        let hinged = plate
            .bridged(&[vec![0], vec![1]], path(rows), BridgeShape::Blend)
            .unwrap();
        assert_closed(&hinged);
        assert_eq!(euler(&hinged), 2);
        assert!(volume(&hinged) > before);
    }
    let flat = plate.bridged(&[vec![0], vec![1]], path(1), BridgeShape::Blend);
    assert!(flat.is_err(), "one row is flat in the plane of both sides");
}

#[test]
fn a_twist_connects_each_vertex_with_a_later_one() {
    let twisted = |twists: f64| {
        let path = BridgePath { rows: 4, twists };
        two_boxes(0).bridged(&[vec![5], vec![10]], path, BridgeShape::Blend)
    };
    let quarter = twisted(0.25).unwrap();
    assert_closed(&quarter);
    assert!(volume(&quarter) < 32.0, "a twisted bar is thinner");
    let full = twisted(1.0).unwrap();
    assert_closed(&full);
    assert_ne!(full.vertices, twisted(0.0).unwrap().vertices);
    assert_ne!(full.vertices, twisted(-1.0).unwrap().vertices);
    assert!(twisted(0.1).is_err() && twisted(f64::NAN).is_err());
}

#[test]
fn a_set_of_faces_is_one_side_and_its_inner_vertices_go_away() {
    let mut source = plate(4);
    let sharp = source.edge_creases.len();
    source.edge_creases.insert((11, 12), 0.5);
    source.edge_creases.insert((6, 7), 0.5);
    let middle = vec![5, 6, 9, 10];
    let below = middle.iter().map(|face| face + 16).collect();
    let ring = source
        .bridged(&[middle, below], path(1), BridgeShape::Blend)
        .unwrap();
    assert_closed(&ring);
    assert_eq!((euler(&ring), ring.vertices.len()), (0, 48));
    assert_eq!(ring.edge_creases.len(), sharp + 1, "the inner edge is gone");
}

#[test]
fn wrong_sides_and_counts_are_refused() {
    let refused = |sides: [Vec<usize>; 2], rows| {
        let made = two_boxes(0).bridged(&sides, path(rows), BridgeShape::Blend);
        made.unwrap_err().to_string()
    };
    assert!(refused([vec![5], vec![10]], 0).contains("0 faces"));
    assert!(refused([vec![5], vec![10]], 65).contains("65 faces"));
    assert!(refused([vec![5], vec![5]], 2).contains("face 5"));
    assert!(refused([vec![5], vec![12]], 2).contains("face 12"));
    assert!(refused([vec![0, 1], vec![10]], 2).contains("one border"));
    assert!(refused([vec![], vec![10]], 2).contains("one border"));
    assert!(refused([vec![5, 2], vec![10]], 2).contains("6 and 4"));
}
