// SPDX-License-Identifier: GPL-2.0-only
//! A face is trimmed when it does not go to a corner of its surface (#4405).
use super::*;

#[test]
fn a_face_without_a_corner_of_its_surface_is_trimmed() {
    let corners = [
        [0.0; 3],
        [10.0, 0.0, 0.0],
        [0.0, 10.0, 0.0],
        [10.0, 10.0, 0.0],
    ];
    let net = CvNet::new(["b".into(), "f".into()], [2, 2], corners.to_vec()).unwrap();
    assert!(!is_cut(&net, &corners));
    let trimmed = [
        [0.0; 3],
        [8.0, 0.0, 0.0],
        [0.0, 10.0, 0.0],
        [8.0, 10.0, 0.0],
    ];
    assert!(is_cut(&net, &trimmed));
}
