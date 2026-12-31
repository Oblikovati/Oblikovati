// SPDX-License-Identifier: GPL-2.0-only
//! The image of a cage and the seam between a cage and its image (#4405).
use super::{super::cage_checks_tests::*, *};

const TOLERANCE: f64 = 0.001;

/// The plane that looks along X at `x` cm.
fn plane(x: f64) -> MirrorPlane {
    MirrorPlane::new([x, 5.0, 5.0], [2.0, 0.0, 0.0]).unwrap()
}

/// A box of 2 x 2 x 2 cm about the origin.
fn solid() -> SubdCage {
    SubdCage::box_cage(2.0, 2.0, 2.0).unwrap()
}

#[test]
fn an_image_is_on_the_other_side_and_looks_out() {
    let mut source = solid();
    source.edge_creases.insert((0, 1), 0.5);
    let image = source.mirrored(plane(3.0)).unwrap();
    assert_closed(&image);
    assert!((volume(&image) - 8.0).abs() < 1e-12);
    assert!(image.vertices.iter().all(|at| at[0] == 5.0 || at[0] == 7.0));
    assert_eq!(image.edge_creases, source.edge_creases);
}

#[test]
fn a_box_with_a_face_on_the_plane_becomes_one_long_box() {
    let mut source = solid();
    source.edge_creases.insert((0, 1), 0.5);
    // This edge is on the plane, and it goes away with the face between the boxes only when no
    // other face has it.
    source.edge_creases.insert((1, 2), 0.7);
    let joined = source.joined_with_image(plane(1.0), TOLERANCE);
    let joined = joined.unwrap().expect("they meet");
    assert_closed(&joined);
    assert_eq!((joined.vertices.len(), joined.faces.len()), (12, 10));
    assert!((volume(&joined) - 16.0).abs() < 1e-12);
    assert_eq!(joined.edge_creases.len(), 3);
}

#[test]
fn a_sheet_joins_along_its_border_within_the_tolerance() {
    let sheet = SubdCage::plane_grid(1, 1, 2.0, 2.0).unwrap();
    let joined = |x: f64| sheet.joined_with_image(plane(x), TOLERANCE).unwrap();
    let near = joined(1.0004).expect("0.0008 cm apart");
    assert_eq!((near.vertices.len(), near.faces.len()), (6, 2));
    let seam = near.vertices.iter().filter(|at| at[0] == 1.0004).count();
    assert_eq!(seam, 2, "the seam is on the plane");
    assert!(joined(1.0006).is_none(), "0.0012 cm apart");
}

#[test]
fn a_body_across_the_plane_has_no_border_to_join() {
    let wide = SubdCage::plane_grid(2, 1, 4.0, 2.0).unwrap();
    let plate = wide
        .thickened(1.0, None, super::super::ThickenBorder::Soft)
        .unwrap();
    assert!(
        plate
            .joined_with_image(plane(0.0), TOLERANCE)
            .unwrap()
            .is_none()
    );
}

#[test]
fn a_wrong_tolerance_and_a_normal_without_length_are_refused() {
    assert!(solid().joined_with_image(plane(1.0), -1.0).is_err());
    assert!(solid().joined_with_image(plane(1.0), f64::NAN).is_err());
    assert!(MirrorPlane::new([0.0; 3], [0.0; 3]).is_err());
}
